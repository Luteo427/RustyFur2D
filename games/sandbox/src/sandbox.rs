use anyhow::Result;
use glam::{Vec2, Vec3};
use rustyfur::{
    app::Game,
    assets::Assets,
    audio::{AudioSystem2D, AudioTransport},
    camera::Camera,
    components::{Animation, Collider2D, Sprite, Transform, Velocity},
    editor::Editor,
    hecs::{Entity, World},
    input::{ButtonState, Input},
    physics::{
        move_shape_in_world, step_bodies, CollisionTracker2D, TriggerTracker2D, WorldObstacles2D,
    },
    scene::Scene,
    KeyCode,
};

struct Player;
struct RuntimeSnapshot {
    transforms: Vec<(Entity, Transform)>,
    sprite: Sprite,
    animation: Animation,
    velocity: Velocity,
    camera: Camera,
    elapsed: f32,
}
pub(crate) struct Sandbox {
    named_input: rustyfur::input::named::NamedInput2D,
    world: World,
    tile_streaming: rustyfur::tiles::TileStreaming2D,
    tile_clock: rustyfur::tiles::TileAnimationClock2D,
    player: Entity,
    camera: Camera,
    elapsed: f32,
    editor: Editor,
    authored_camera: Option<Camera>,
    play_snapshot: Option<RuntimeSnapshot>,
    triggers: TriggerTracker2D,
    collisions: CollisionTracker2D,
    audio: AudioSystem2D,
    network: rustyfur::network::NetworkSession2D,
    event_parameters: rustyfur::native_audio_events::AudioEventParameters,
    video: rustyfur::video::VideoSystem2D,
    scripts: rustyfur::scripting::ScriptSystem,
    player_window: Option<rustyfur::project_data::PlayerSettings>,
}
pub(crate) fn asset_path(name: &str) -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let bundled = dir.join("assets");
            if bundled.join("playground.ron").is_file() {
                return bundled.join(name);
            }
        }
    }
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(name)
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        self.scripts.stop(&self.world);
    }
}
impl Sandbox {
    #[cfg(test)]
    pub(crate) fn new(scene: &Scene, standalone: bool) -> Result<Self> {
        Self::with_scene_path(
            scene,
            standalone,
            asset_path("playground.ron"),
            Assets::default(),
        )
    }
    pub(crate) fn with_scene_path(
        scene: &Scene,
        standalone: bool,
        path: std::path::PathBuf,
        assets: Assets,
    ) -> Result<Self> {
        let mut world = World::new();
        let mut editor = Editor::new(scene.clone(), path).with_texture_assets(assets);
        let player_window = if standalone {
            Some(rustyfur::project_data::PlayerSettings::load(
                editor.project_asset_root(),
            )?)
        } else {
            None
        };
        let scripts = if standalone {
            rustyfur::scripting::ScriptSystem::for_player(editor.project_asset_root())?
        } else {
            Default::default()
        };
        editor.rebuild(&mut world);
        if standalone {
            editor.open = false;
            editor.paused = false;
            editor.workspace.playing = true;
            editor.workspace.view = rustyfur::editor::EditorView::Game;
        }
        // Floor tiles share the same atlas and are submitted in one geometry batch.
        for y in -12..=12 {
            for x in -18..=18 {
                let color = if (x + y) % 2 == 0 {
                    [0.115, 0.16, 0.20, 1.0]
                } else {
                    [0.13, 0.18, 0.22, 1.0]
                };
                world.spawn((
                    Transform::at(Vec3::new(x as f32, y as f32, -3.0)),
                    Sprite::solid(Vec2::splat(0.97), color),
                ));
            }
        }
        let frames: Vec<_> = (0..4)
            .map(|i| [i as f32 / 8.0, 0.0, (i + 1) as f32 / 8.0, 0.5])
            .collect();
        let player = world.spawn((
            Player,
            "Player".to_owned(),
            Transform::at(Vec3::new(0.0, -3.0, 0.5)),
            Sprite {
                uv: frames[0],
                ..Sprite::solid(Vec2::splat(1.35), [1.0; 4])
            },
            Collider2D {
                half_extents: Vec2::new(0.36, 0.43),
            },
            Velocity(Vec2::ZERO),
            Animation::new(frames, 0.12)?,
        ));
        Ok(Self {
            named_input: Default::default(),
            tile_streaming: Default::default(),
            tile_clock:Default::default(),
            world,
            player,
            camera: Camera {
                target: Vec2::new(0.0, -3.0),
                ..Default::default()
            },
            elapsed: 0.0,
            editor,
            authored_camera: None,
            play_snapshot: None,
            triggers: TriggerTracker2D::default(),
            collisions: CollisionTracker2D::default(),
            audio: AudioSystem2D::default(),
            network: Default::default(),
            event_parameters: Default::default(),
            video: Default::default(),
            scripts,
            player_window,
        })
    }
    pub(crate) fn startup_diagnostics(
        &mut self,
        errors: impl IntoIterator<Item = String>,
    ) -> Vec<String> {
        self.editor.report_scene_errors(errors);
        self.editor.scene_errors().map(str::to_owned).collect()
    }

    fn stream_tiles(&mut self) -> Vec<String> {
        let game = self.authored_camera.as_ref().unwrap_or(&self.camera);
        let scene_size = self.editor.workspace.viewport.size();
        let radius = |height: f32, size: rustyfur::egui::Vec2| {
            height * (1.0 + (size.x / size.y.max(1.0)).powi(2)).sqrt() * 0.5 + 2.0
        };
        let mut views = vec![(
            game.target,
            radius(
                game.height,
                self.editor.workspace.preview_size.unwrap_or(scene_size),
            ),
        )];
        if self.editor.open {
            let scene = &self.editor.workspace.camera;
            views.push((scene.target, radius(scene.height, scene_size)));
        }
        if let Ok(transform) = self.world.get::<&Transform>(self.player) {
            views.push((transform.position.truncate(), 2.0));
        }
        if self
            .world
            .query::<&rustyfur::tiles::Tilemap2D>()
            .iter()
            .any(|(_, map)| map.collider && !map.chunks.is_empty())
        {
            views.extend(
                self.world
                    .query::<(
                        &Transform,
                        &rustyfur::components::Rigidbody2D,
                        Option<&Velocity>,
                    )>()
                    .iter()
                    .filter(|(_, (_, body, _))| {
                        body.body_type != rustyfur::components::BodyType2D::Static
                    })
                    .map(|(_, (transform, _, velocity))| {
                        (
                            transform.position.truncate(),
                            2.0 + velocity.map_or(0.0, |v| v.0.length() / 30.0),
                        )
                    }),
            );
        }
        let mut errors=self.tile_streaming.update(&mut self.world, self.editor.project_asset_root(), &views);
        errors.extend(self.editor.sync_tile_instances(&mut self.world));
        errors
    }
    pub(crate) fn prepare_editor(&mut self) {
        if self.editor.open {
            self.editor.prepare_workspace();
        }
    }
    fn sync_play_mode(&mut self) {
        if self.editor.workspace.playing && self.play_snapshot.is_none() {
            self.triggers.reset();
            self.collisions.reset();
            self.play_snapshot = Some(RuntimeSnapshot {
                transforms: self
                    .world
                    .query::<&Transform>()
                    .iter()
                    .map(|(e, t)| (e, *t))
                    .collect(),
                sprite: *self.world.get::<&Sprite>(self.player).unwrap(),
                animation: (*self.world.get::<&Animation>(self.player).unwrap()).clone(),
                velocity: *self.world.get::<&Velocity>(self.player).unwrap(),
                camera: self.camera.clone(),
                elapsed: self.elapsed,
            });
        } else if !self.editor.workspace.playing {
            if let Some(snapshot) = self.play_snapshot.take() {
                self.event_parameters = Default::default();
                self.scripts.stop(&self.world);
                self.triggers.reset();
                self.collisions.reset();
                for (entity, transform) in snapshot.transforms {
                    if let Ok(mut current) = self.world.get::<&mut Transform>(entity) {
                        *current = transform;
                    }
                }
                *self.world.get::<&mut Sprite>(self.player).unwrap() = snapshot.sprite;
                *self.world.get::<&mut Animation>(self.player).unwrap() = snapshot.animation;
                *self.world.get::<&mut Velocity>(self.player).unwrap() = snapshot.velocity;
                self.camera = snapshot.camera;
                self.elapsed = snapshot.elapsed;
                self.editor.rebuild(&mut self.world);
            }
        }
    }
}
impl Game for Sandbox {
    fn tab_at(&self, host: &str, position: [f32; 2]) -> Option<&'static str> {
        self.editor.tab_at(host, position)
    }
    fn transfer_tab(&mut self, tab: &str, host: Option<&str>, position: [f32; 2]) {
        self.editor.transfer_tab(tab, host, position);
    }
    fn active_native_tab(&self, host: &str) -> Option<&'static str> {
        self.editor.active_native_tab(host)
    }
    fn native_panel_geometry(&self, title: &str) -> Option<rustyfur::app::PanelGeometry> {
        self.editor.native_panel_geometry(title)
    }
    fn remember_native_panel_geometry(
        &mut self,
        title: &str,
        geometry: rustyfur::app::PanelGeometry,
    ) {
        self.editor.remember_native_panel_geometry(title, geometry);
    }

    fn native_panel_titles(&self) -> Vec<&'static str> {
        self.editor.native_panel_titles()
    }
    fn native_panel_ui(&mut self, title: &str, ctx: &rustyfur::egui::Context) {
        self.editor.native_panel_ui(title, ctx, &mut self.world);
    }
    fn dock_native_panel(&mut self, title: &str) {
        self.editor.dock_native_panel(title);
    }

    fn render_diagnostics(&self) -> (bool, Option<usize>) {
        self.editor.render_diagnostics()
    }
    fn observe_render(&mut self, trace: rustyfur::renderer::RenderTrace) {
        self.editor.observe_render(trace);
    }
    fn take_frame_capture(&mut self) -> Option<std::path::PathBuf> {
        self.editor.take_frame_capture()
    }
    fn player_window_settings(&self) -> Option<&rustyfur::project_data::PlayerSettings> {
        self.player_window.as_ref()
    }
    fn observe_input(&mut self, input: &Input, blocked: bool) {
        self.editor.observe_input(input, blocked);
    }
    fn dropped_file(&mut self, path: &std::path::Path) {
        if self.player_window.is_none() {
            self.editor.import_dropped_asset(path);
        }
    }
    fn capture_binding(&mut self, key: KeyCode) -> bool {
        self.editor.capture_binding(key)
    }
    fn virtual_keys(&self) -> &[KeyCode] {
        self.editor.virtual_keys()
    }
    fn virtual_mouse(&self) -> Option<rustyfur::canvas::VirtualMouse2D> {
        self.editor.virtual_mouse()
    }
    fn ui(&mut self, ctx: &rustyfur::egui::Context) {
        let errors = self.stream_tiles();
        if !errors.is_empty() {
            if !self.editor.open {
                for error in &errors {
                    eprintln!("Tile chunk: {error}");
                }
            }
            self.editor.report_scene_errors(errors);
        }
        self.editor.show(ctx, &mut self.world, &mut self.camera);
        self.sync_play_mode();
        if !self.editor.workspace.playing {
            self.network.stop(&mut self.world);
        }
        let dt = ctx.input(|input| input.stable_dt);
        self.authored_camera = self
            .editor
            .active_game_camera(&self.world, self.elapsed, dt);
        let transport = if !self.editor.workspace.playing {
            AudioTransport::Stopped
        } else if self.editor.paused {
            AudioTransport::Paused
        } else {
            AudioTransport::Playing
        };
        let listener = self.authored_camera.as_ref().unwrap_or(&self.camera).target;
        let (asset_root, mixer) = self.editor.audio_project_at(transport,dt);
        self.audio
            .update_with_mixer(&self.world, asset_root, listener, transport, mixer);
        if transport == AudioTransport::Stopped {
            self.video.stop(&mut self.world);
        } else if transport == AudioTransport::Playing {
            self.video
                .update_with_audio(&mut self.world, asset_root, dt, &mut self.audio, mixer);
        } else {
            self.video.set_audio_paused(true);
        }
        self.editor
            .update_audio_meters(&self.audio, transport, ctx.input(|input| input.stable_dt));
    }
    fn set_viewport_texture(&mut self, id: rustyfur::egui::TextureId) {
        self.editor.workspace.texture = Some(id);
    }
    fn set_preview_texture(&mut self, id: rustyfur::egui::TextureId) {
        self.editor.workspace.preview_texture = Some(id);
    }
    fn preview(&self) -> Option<(rustyfur::egui::Vec2, Camera)> {
        self.editor.workspace.preview_size.map(|size| {
            (
                size,
                self.authored_camera
                    .as_ref()
                    .unwrap_or(&self.camera)
                    .clone(),
            )
        })
    }
    fn viewport_size(&self) -> Option<rustyfur::egui::Vec2> {
        Some(self.editor.workspace.viewport.size())
    }
    fn accepts_input(&self) -> bool {
        self.editor.accepts_game_input()
    }
    fn show_gizmos(&self) -> bool {
        self.editor.open
            && self.editor.workspace.view == rustyfur::editor::EditorView::Scene
            && self.editor.workspace.gizmos
    }
    fn take_step_request(&mut self) -> bool {
        std::mem::take(&mut self.editor.workspace.step) && self.editor.workspace.playing
    }
    fn paused(&self) -> bool {
        self.editor.paused || self.tile_streaming.waiting_for_colliders()
    }
    fn request_close(&mut self) -> bool {
        self.editor.request_close()
    }
    fn exit_requested(&self) -> bool {
        self.editor.exit_requested()
    }
    fn world(&self) -> &World {
        &self.world
    }
    fn camera(&self) -> &Camera {
        self.editor
            .render_camera(self.authored_camera.as_ref().unwrap_or(&self.camera))
    }
    fn input_changed(&mut self, input: &Input) {
        rustyfur::canvas::sample_player_actions(&mut self.world, self.editor.input_maps(), input);
    }
    fn update(&mut self, input: &Input, dt: f32) {
        rustyfur::physics::draw::advance_debug_draw(&mut self.world,dt);
        self.elapsed += dt;
        if self.editor.workspace.playing {
            self.scripts
                .update(&self.world, self.editor.project_asset_root(), input, dt);
        }
        rustyfur::sprite_library::update_all_sprite_resolvers(&mut self.world);
        self.editor.route_ui_actions(input);
        let maps = self.editor.input_maps();
        rustyfur::canvas::apply_player_input_maps(&mut self.world, maps, input);
        self.named_input.update(input,maps,None,dt);
        let bindings = maps.active_actions();
        rustyfur::logic2d::update_scripts(&self.world, input, bindings, dt);
        self.event_parameters.update(&self.world, input, bindings);
        if self.named_input.button_down("ResetPlayer") {
            self.world
                .get::<&mut Transform>(self.player)
                .unwrap()
                .position = Vec3::new(0.0, -3.0, 0.5);
            self.camera.target = Vec2::new(0.0, -3.0);
        }
        let movement = Vec2::new(
            self.named_input.axis_raw("Horizontal"),
            self.named_input.axis_raw("Vertical"),
        )
        .normalize_or_zero();
        self.world.get::<&mut Velocity>(self.player).unwrap().0 = movement * 5.0;
        for (entity, (sprite, animation)) in self.world.query_mut::<(&mut Sprite, &mut Animation)>()
        {
            if entity != self.player {
                sprite.uv = animation.advance(dt);
                continue;
            }
            if movement != Vec2::ZERO {
                sprite.uv = animation.advance(dt);
            } else {
                sprite.uv = animation.frames[0];
            }
            if movement.x != 0.0 {
                sprite.flip_x = movement.x < 0.0;
            }
        }
        // Exponential smoothing has the same response at different frame rates.
        let target = self
            .world
            .get::<&Transform>(self.player)
            .unwrap()
            .position
            .truncate();
        self.camera.target = self.camera.target.lerp(target, 1.0 - (-7.0 * dt).exp());
        if self.editor.workspace.playing {
            self.scripts.late_update(&self.world,input,dt);
        }
    }
    fn application_focus(&mut self, focused: bool) {
        self.scripts.application_focus(&self.world,focused);
    }
    fn application_pause(&mut self, paused: bool) {
        self.scripts.application_pause(&self.world,paused);
    }
    fn sprite_visibility(&mut self, visible: &std::collections::HashSet<Entity>) {
        if self.editor.workspace.playing {
            self.scripts.sprite_visibility(&self.world,visible);
        }
    }
    fn fixed_update(&mut self, input: &Input, dt: f32) {
        self.triggers.begin_step(&self.world);
        if self.editor.workspace.playing {
            self.scripts.fixed_update(&self.world, input, dt);
        }
        self.editor.step_timeline(&self.world, dt);
        self.tile_clock.advance(&mut self.world,dt,dt);
        step_bodies(&mut self.world, dt);
        rustyfur::spline::update_splines(&mut self.world, dt);
        rustyfur::motion::update_transform_constraints(&mut self.world);
        rustyfur::object_components::update_trails(&mut self.world, dt);
        rustyfur::particles::update_particles(&mut self.world, dt);
        rustyfur::camera_rig::step_camera_impulses(&mut self.world, dt);
        if self.editor.workspace.playing {
            self.network.update(&mut self.world, dt);
        }
        let editor = &mut self.editor;
        rustyfur::animation::update_animators_with_events(
            &mut self.world,
            dt,
            |entity, name, event| {
                editor.record_animation_event(entity, name, event);
            },
        );
        if self.editor.workspace.playing {
            self.scripts.animator_move(&self.world,dt);
        }
        rustyfur::rig2d::update_ik(&mut self.world);
        rustyfur::sprite_events::dispatch_sprite_changes(&self.world);
        let obstacles = WorldObstacles2D::for_entity(&self.world, self.player);
        let velocity = self.world.get::<&Velocity>(self.player).unwrap().0;
        let collider = *self.world.get::<&Collider2D>(self.player).unwrap();
        let mut t = self.world.get::<&mut Transform>(self.player).unwrap();
        let position =
            move_shape_in_world(t.position.truncate(), collider, velocity * dt, &obstacles);
        t.position.x = position.x;
        t.position.y = position.y;
        drop(t);

        let events = self.triggers.update(&self.world);
        self.editor.record_trigger_events(&self.world, events);
        let contacts = self.collisions.update(&self.world);
        self.editor.record_collision_events(&self.world, contacts);
        rustyfur::physics::callbacks::dispatch(&self.world,&self.collisions,&self.triggers);
        if self.editor.workspace.playing { self.scripts.physics_events(&self.world, &self.collisions, &self.triggers,dt); }
    }
}
impl Sandbox {
    pub(crate) fn validate(&mut self, object_count: usize, width: u32, height: u32) -> Result<()> {
        let mut input = Input::default();
        input.key(KeyCode::KeyD, ButtonState::Pressed);
        for _ in 0..600 {
            loop {
                let errors = self.stream_tiles();
                anyhow::ensure!(
                    errors.is_empty(),
                    "Tile streaming failed: {}",
                    errors.join("; ")
                );
                if !self.tile_streaming.waiting_for_colliders() {
                    break;
                }
                std::thread::yield_now();
            }
            self.update(&input, 1.0 / 60.0);
            self.fixed_update(&input, 1.0 / 60.0);
        }
        let t = self.world.get::<&Transform>(self.player)?;
        anyhow::ensure!(t.position.x < 17.0, "Player escaped the arena");
        println!(
            "Scene OK: {} objects, {} entities; atlas {}x{}; 600 simulation steps; player {:?}",
            object_count,
            self.world.len(),
            width,
            height,
            t.position
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sandbox_player_updates_authored_trigger_pairs_after_moving() {
        use rustyfur::components::TriggerZone2D;
        let mut scene = Scene::load(asset_path("playground.ron")).unwrap();
        let zone = &mut scene.objects[0];
        zone.name = "Pickup zone".into();
        zone.trigger_zone = true;
        zone.transform = Transform::at(Vec3::new(1.0, -3.0, 0.0));
        zone.collider = Some(Collider2D {
            half_extents: Vec2::splat(0.4),
        });
        let mut game = Sandbox::new(&scene, true).unwrap();
        let trigger = game
            .world
            .query::<&TriggerZone2D>()
            .iter()
            .next()
            .unwrap()
            .0;
        game.world.get::<&mut Velocity>(game.player).unwrap().0 = Vec2::X;
        game.fixed_update(&Input::default(), 1.0);
        assert!(game.triggers.is_overlapping(trigger, game.player));
        game.fixed_update(&Input::default(), 1.0);
        assert!(!game.triggers.is_overlapping(trigger, game.player));
        assert!(
            (game
                .world
                .get::<&Transform>(game.player)
                .unwrap()
                .position
                .x
                - 2.0)
                .abs()
                < 0.0001
        );
    }

    #[test]
    fn stopping_play_restores_runtime_but_preserves_authored_scene() {
        let scene = Scene::load(asset_path("playground.ron")).unwrap();
        let mut game = Sandbox::new(&scene, false).unwrap();
        let start = *game.world.get::<&Transform>(game.player).unwrap();
        game.editor.workspace.playing = true;
        game.sync_play_mode();
        let mut input = Input::default();
        input.key(KeyCode::KeyD, ButtonState::Pressed);
        for _ in 0..100 {
            game.update(&input, 1.0 / 60.0);
            game.fixed_update(&input, 1.0 / 60.0);
        }
        assert_ne!(*game.world.get::<&Transform>(game.player).unwrap(), start);
        game.editor.workspace.playing = false;
        game.sync_play_mode();
        assert_eq!(*game.world.get::<&Transform>(game.player).unwrap(), start);
        assert_eq!(game.elapsed, 0.0);
        assert_eq!(game.editor.document.scene(), &scene);
    }
    #[test]
    fn playground_round_trips_and_simulates() {
        let scene = Scene::load(asset_path("playground.ron")).unwrap();
        let path = std::env::temp_dir().join(format!("rustyfur-scene-{}.ron", std::process::id()));
        scene.save(&path).unwrap();
        let loaded = Scene::load(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(loaded.objects.len(), scene.objects.len());
        let mut game = Sandbox::new(&loaded, false).unwrap();
        let start = game.world.get::<&Transform>(game.player).unwrap().position;
        let mut input = Input::default();
        input.key(KeyCode::KeyD, ButtonState::Pressed);
        for _ in 0..1200 {
            game.update(&input, 1.0 / 60.0);
            game.fixed_update(&input, 1.0 / 60.0);
        }
        let end = game.world.get::<&Transform>(game.player).unwrap().position;
        assert!(end.x > start.x && end.x < 17.0);
        assert_eq!(end.y, start.y);
        input.clear();
        game.update(&input, 1.0 / 60.0);
        game.fixed_update(&input, 1.0 / 60.0);
        assert_eq!(
            game.world.get::<&Transform>(game.player).unwrap().position,
            end
        );
    }
}
