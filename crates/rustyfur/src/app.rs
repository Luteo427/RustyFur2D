use crate::{
    assets::TextureAsset,
    camera::Camera,
    input::Input,
    renderer::{GuiFrame, RenderTrace, Renderer},
    splash::Splash,
    time::FixedClock,
};
use anyhow::Result;
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

mod native_panels;
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct PanelGeometry {
    pub position: [i32; 2],
    pub size: [u32; 2],
}
use crate::physics::world::{PhysicsWorld2D, transform_events::SimulationType2D};

pub trait Game {
    /// Visit each automatically simulated world and the scene holding its targets.
    fn visit_physics_worlds(&mut self, _visit: &mut dyn FnMut(&mut PhysicsWorld2D, &mut hecs::World) -> Result<()>) -> Result<()> {
        Ok(())
    }
    fn application_focus(&mut self, _focused: bool) {}
    fn application_pause(&mut self, _paused: bool) {}
    fn sprite_visibility(&mut self, _visible: &std::collections::HashSet<hecs::Entity>) {}
    fn tab_at(&self, _host: &str, _position: [f32; 2]) -> Option<&'static str> {
        None
    }
    fn transfer_tab(&mut self, _tab: &str, _host: Option<&str>, _position: [f32; 2]) {}
    fn active_native_tab(&self, _host: &str) -> Option<&'static str> {
        None
    }
    fn native_panel_geometry(&self, _title: &str) -> Option<PanelGeometry> {
        None
    }
    fn remember_native_panel_geometry(&mut self, _title: &str, _geometry: PanelGeometry) {}

    fn native_panel_titles(&self) -> Vec<&'static str> {
        vec![]
    }
    fn native_panel_ui(&mut self, _title: &str, _ctx: &egui::Context) {}
    fn dock_native_panel(&mut self, _title: &str) {}

    fn world(&self) -> &hecs::World;
    fn camera(&self) -> &Camera;
    fn update(&mut self, input: &Input, dt: f32);
    /// Delivered after a window input event updates the game input state.
    fn input_changed(&mut self, _input: &Input) {}
    fn fixed_update(&mut self, input: &Input, dt: f32);
    fn ui(&mut self, _ctx: &egui::Context) {}
    fn set_viewport_texture(&mut self, _id: egui::TextureId) {}
    fn set_preview_texture(&mut self, _id: egui::TextureId) {}
    fn render_diagnostics(&self) -> (bool, Option<usize>) {
        (false, None)
    }
    fn observe_render(&mut self, _trace: RenderTrace) {}
    fn take_viewport_readback(&mut self) -> Option<mpsc::Sender<TextureAsset>> {
        None
    }
    fn take_frame_capture(&mut self) -> Option<std::path::PathBuf> {
        None
    }
    fn player_window_settings(&self) -> Option<&crate::project_data::PlayerSettings> {
        None
    }
    fn observe_input(&mut self, _input: &Input, _blocked: bool) {}
    fn dropped_file(&mut self, _path: &std::path::Path) {}
    fn capture_binding(&mut self, _key: KeyCode) -> bool {
        false
    }
    fn virtual_keys(&self) -> &[KeyCode] {
        &[]
    }
    fn virtual_mouse(&self) -> Option<crate::canvas::VirtualMouse2D> {
        None
    }
    fn preview(&self) -> Option<(egui::Vec2, Camera)> {
        None
    }
    fn viewport_size(&self) -> Option<egui::Vec2> {
        None
    }
    /// Request relative mouse motion while the main game window has focus.
    fn capture_mouse(&self) -> bool { false }
    fn accepts_input(&self) -> bool {
        true
    }
    fn take_step_request(&mut self) -> bool {
        false
    }
    fn show_gizmos(&self) -> bool {
        false
    }
    fn paused(&self) -> bool {
        false
    }
    fn request_close(&mut self) -> bool {
        true
    }
    fn exit_requested(&self) -> bool {
        false
    }
}

const MIN_SPLASH_TIME: Duration = Duration::from_millis(500);
type FinishStartup<G> = Box<dyn FnOnce() -> Result<(G, TextureAsset)> + Send>;
type StartupLoader<G> = Box<dyn FnOnce(mpsc::Sender<StartupEvent<G>>) + Send>;

enum StartupEvent<G> {
    Progress(u32, &'static str),
    Finished(Result<FinishStartup<G>>),
}

struct Startup<G> {
    splash: Splash,
    loader: Option<StartupLoader<G>>,
    messages: mpsc::Receiver<StartupEvent<G>>,
    sender: Option<mpsc::Sender<StartupEvent<G>>>,
    finish: Option<FinishStartup<G>>,
    progress: u32,
    status: &'static str,
    needs_redraw: bool,
}

pub struct App<G: Game> {
    game: Option<G>,
    initial: Option<(G, TextureAsset)>,
    loader: Option<StartupLoader<G>>,
    startup: Option<Startup<G>>,
    window: Option<Arc<Window>>,
    renderer: Option<Renderer>,
    input: Input,
    virtual_pointer: VirtualPointer,
    clock: FixedClock,
    last_frame: Instant,
    title_timer: f32,
    frames: u32,
    debug: bool,
    error: Option<anyhow::Error>,
    frame_limit: Option<u32>,
    total_frames: u32,
    minimized: bool,
    gui_context: egui::Context,
    gui_state: Option<egui_winit::State>,
    panels: native_panels::NativePanels,
}

#[derive(Default)]
struct VirtualPointer {
    position: Option<egui::Pos2>,
    down: bool,
}

impl VirtualPointer {
    fn events(
        &mut self,
        settings: Option<crate::canvas::VirtualMouse2D>,
        input: &Input,
        dt: f32,
        bounds: egui::Rect,
        events: &mut Vec<egui::Event>,
    ) {
        let position = self.position.unwrap_or(bounds.center());
        let (position, down) = if let Some(settings) = settings {
            let axis = |negative, positive| {
                i32::from(input.physical_down(positive)) as f32
                    - i32::from(input.physical_down(negative)) as f32
            };
            let move_by = egui::vec2(
                axis(KeyCode::ArrowLeft, KeyCode::ArrowRight),
                axis(KeyCode::ArrowUp, KeyCode::ArrowDown),
            );
            let position = (position + move_by.normalized() * dt * settings.speed)
                .clamp(bounds.min, bounds.max);
            if move_by != egui::Vec2::ZERO
                || self.position.is_none()
                || self.down != input.physical_down(settings.click)
            {
                events.push(egui::Event::PointerMoved(position));
            }
            self.position = Some(position);
            (position, input.physical_down(settings.click))
        } else {
            self.position = None;
            (position, false)
        };
        if down != self.down {
            events.push(egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: down,
                modifiers: egui::Modifiers::NONE,
            });
            self.down = down;
        }
    }
}
impl<G: Game + 'static> App<G> {
    pub fn run(game: G, atlas: TextureAsset) -> Result<()> {
        Self::launch(Some((game, atlas)), None)
    }

    /// Load disk assets off the event-loop thread. Finish constructs the game on the main thread.
    pub fn run_loading<T: Send + 'static>(
        load: impl FnOnce(&mut dyn FnMut(u32, &'static str)) -> Result<T> + Send + 'static,
        finish: impl FnOnce(T) -> Result<(G, TextureAsset)> + Send + 'static,
    ) -> Result<()> {
        let loader = move |sender: mpsc::Sender<StartupEvent<G>>| {
            let data = load(&mut |progress, status| {
                let _ = sender.send(StartupEvent::Progress(progress.min(75), status));
            });
            let ready = data.map(|data| Box::new(move || finish(data)) as FinishStartup<G>);
            let _ = sender.send(StartupEvent::Finished(ready));
        };
        Self::launch(None, Some(Box::new(loader)))
    }

    fn launch(initial: Option<(G, TextureAsset)>, loader: Option<StartupLoader<G>>) -> Result<()> {
        let _ = env_logger::Builder::from_env(
            env_logger::Env::default().default_filter_or("info,wgpu_core=warn,wgpu_hal=warn"),
        )
        .format(|buffer, record| {
            use std::io::Write;
            if crate::console::is_expected_gpu_warning(record) {
                return Ok(());
            }
            crate::console::capture(record);
            writeln!(
                buffer,
                "[{}] {}: {}",
                record.level(),
                record.target(),
                record.args()
            )
        })
        .try_init();
        let event_loop = EventLoop::new()?;
        event_loop.set_control_flow(ControlFlow::Wait);
        let mut app = Self {
            game: None,
            initial,
            loader,
            startup: None,
            window: None,
            renderer: None,
            input: Input::default(),
            virtual_pointer: VirtualPointer::default(),
            clock: FixedClock::default(),
            last_frame: Instant::now(),
            title_timer: 0.0,
            frames: 0,
            debug: false,
            error: None,
            frame_limit: std::env::var("RUSTYFUR_SMOKE_FRAMES")
                .ok()
                .and_then(|s| s.parse().ok()),
            total_frames: 0,
            minimized: false,
            gui_context: egui::Context::default(),
            gui_state: None,
            panels: Default::default(),
        };
        app.gui_context.set_embed_viewports(false);
        crate::editor::apply_theme(&app.gui_context);
        event_loop.run_app(&mut app)?;
        if let Some(e) = app.error {
            return Err(e);
        }
        Ok(())
    }
    fn init_game(
        &mut self,
        event_loop: &ActiveEventLoop,
        mut game: G,
        atlas: TextureAsset,
        visible: bool,
    ) -> Result<()> {
        let attributes = if let Some(settings) = game.player_window_settings() {
            Window::default_attributes()
                .with_title(&settings.title)
                .with_inner_size(winit::dpi::LogicalSize::new(
                    settings.width,
                    settings.height,
                ))
                .with_resizable(settings.resizable)
                .with_fullscreen(
                    settings
                        .fullscreen
                        .then_some(winit::window::Fullscreen::Borderless(None)),
                )
        } else {
            Window::default_attributes()
                .with_title("RustyFur2D")
                .with_inner_size(winit::dpi::LogicalSize::new(1280, 800))
        };
        let window = Arc::new(event_loop.create_window(attributes.with_visible(visible))?);
        let mut renderer = pollster::block_on(Renderer::new(window.clone(), &atlas))?;
        renderer.prepare_sprite_textures(game.world());
        log::info!("Renderer ready: {}", renderer.adapter_name);
        game.set_viewport_texture(renderer.viewport_texture());
        game.set_preview_texture(renderer.preview_texture());
        self.gui_state = Some(egui_winit::State::new(
            self.gui_context.clone(),
            egui::ViewportId::ROOT,
            window.as_ref(),
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        ));
        self.game = Some(game);
        self.renderer = Some(renderer);
        self.window = Some(window);
        self.last_frame = Instant::now();
        Ok(())
    }

    fn draw_startup(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let startup = self.startup.as_mut().expect("Startup initialized");
        startup.splash.draw(startup.progress, startup.status)?;
        startup.needs_redraw = false;
        let Some(shown_at) = startup.splash.shown_at else {
            return Ok(());
        };
        if let Some(loader) = startup.loader.take() {
            let sender = startup.sender.take().expect("Startup sender initialized");
            std::thread::Builder::new()
                .name("rustyfur-assets".into())
                .spawn(move || loader(sender))?;
        }
        if let Some(finish) = startup.finish.take() {
            let (game, atlas) = finish()?;
            self.init_game(event_loop, game, atlas, false)?;
            let startup = self.startup.as_mut().expect("Startup initialized");
            startup.progress = 100;
            startup.status = "Ready";
            startup.needs_redraw = true;
        } else if startup.progress == 100 && shown_at.elapsed() >= MIN_SPLASH_TIME {
            let window = self.window.as_ref().expect("Game initialized");
            window.set_visible(true);
            window.request_redraw();
            log::debug!(
                "Startup screen shown for {} ms",
                shown_at.elapsed().as_millis()
            );
            self.startup = None;
            self.last_frame = Instant::now();
            event_loop.set_control_flow(ControlFlow::Wait);
        }
        Ok(())
    }

    fn draw(&mut self, event_loop: &ActiveEventLoop) -> Result<()> {
        let game = self.game.as_mut().expect("Game initialized");
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().min(0.25);
        self.last_frame = now;
        let window = self.window.as_ref().expect("Window initialized");
        let gui_state = self.gui_state.as_mut().expect("UI initialized");
        let mut raw_input = gui_state.take_egui_input(window);
        let points = window.scale_factor() as f32;
        let physical = window.inner_size();
        let bounds = egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(
                physical.width as f32 / points,
                physical.height as f32 / points,
            ),
        );
        self.virtual_pointer.events(
            game.virtual_mouse()
                .filter(|_| !self.gui_context.wants_keyboard_input()),
            &self.input,
            dt,
            bounds,
            &mut raw_input.events,
        );
        let output = self.gui_context.run(raw_input, |ctx| {
            game.ui(ctx);
            for title in game.native_panel_titles() {
                ctx.show_viewport_deferred(
                    egui::ViewportId::from_hash_of(title),
                    egui::ViewportBuilder::default().with_title(title),
                    |_, _| {},
                );
            }
        });
        let ui_ms = now.elapsed().as_secs_f32() * 1000.0;
        gui_state.handle_platform_output(window, output.platform_output);
        let input_blocked = self.gui_context.wants_keyboard_input()
            || !game.accepts_input()
            || (!window.has_focus() && !self.panels.game_focused(game));
        self.input.sync_capture(window, !input_blocked && window.has_focus() && !game.paused() && game.capture_mouse());
        if input_blocked {
            self.input.clear_physical();
        } else {
            self.input.poll_gamepads();
        }
        self.input.set_virtual(game.virtual_keys());
        if self.input.pressed(KeyCode::F1) {
            self.debug = !self.debug;
        }
        let step_requested = game.take_step_request();
        let paused = game.paused();
        let mut update_time = Duration::ZERO;
        let mut fixed_time = Duration::ZERO;
        if paused {
            self.clock = FixedClock::default();
            self.input.clear();
            if step_requested {
                let begin = Instant::now();
                game.update(&self.input, 1.0 / 60.0);
                update_time = begin.elapsed();
                let begin = Instant::now();
                game.fixed_update(&self.input, 1.0 / 60.0);
                game.visit_physics_worlds(&mut |world,scene| {
                    if world.simulation_type() != SimulationType2D::Script {
                        world.step_scene(scene,1. / 60.)?;
                        world.tween_scene(scene,1.,0.)?;
                    }
                    Ok(())
                })?;
                fixed_time = begin.elapsed();
            }
        } else {
            let begin = Instant::now();
            game.update(&self.input, dt);
            game.visit_physics_worlds(&mut |world,scene| {
                if world.simulation_type() == SimulationType2D::Update && dt > 0. {
                    world.step_scene(scene,dt)?;
                    world.tween_scene(scene,1.,0.)?;
                }
                Ok(())
            })?;
            update_time = begin.elapsed();
            self.clock.push(dt as f64);
            let begin = Instant::now();
            while let Some(step) = self.clock.take_step() {
                game.fixed_update(&self.input, step);
                game.visit_physics_worlds(&mut |world,scene| {
                    if world.simulation_type() == SimulationType2D::FixedUpdate {
                        world.step_scene(scene,step)?;
                    }
                    Ok(())
                })?;
            }
            let (fraction, seconds) = self.clock.tween_times();
            game.visit_physics_worlds(&mut |world,scene| {
                if world.simulation_type() == SimulationType2D::FixedUpdate {
                    world.tween_scene(scene,fraction,seconds)?;
                }
                Ok(())
            })?;
            fixed_time = begin.elapsed();
        }
        game.observe_input(&self.input, input_blocked || paused);
        self.input.end_frame();
        let renderer = self.renderer.as_mut().expect("Renderer initialized");
        let gui = GuiFrame {
            primitives: self
                .gui_context
                .tessellate(output.shapes, output.pixels_per_point),
            textures: output.textures_delta,
            pixels_per_point: output.pixels_per_point,
            preview: game.preview().map(|(size, camera)| {
                (
                    [
                        (size.x * output.pixels_per_point).round() as u32,
                        (size.y * output.pixels_per_point).round() as u32,
                    ],
                    camera,
                )
            }),
            viewport_size: game.viewport_size().map(|size| {
                [
                    (size.x * output.pixels_per_point).round().max(1.0) as u32,
                    (size.y * output.pixels_per_point).round().max(1.0) as u32,
                ]
            }),
        };
        let (capture, draw_limit) = game.render_diagnostics();
        renderer.trace(capture, draw_limit);
        if let Some(output) = game.take_viewport_readback() {
            renderer.request_viewport_pixels(output);
        }
        if let Some(path) = game.take_frame_capture() {
            renderer.request_capture(path);
        }
        let begin = Instant::now();
        renderer.render(
            game.world(),
            game.camera(),
            self.debug || game.show_gizmos(),
            gui,
        )?;
        game.sprite_visibility(renderer.visible_sprite_owners());
        if let Some(mut trace) = renderer.take_trace() {
            trace.cpu = crate::renderer::CpuFrameTimes {
                ui_ms,
                update_ms: update_time.as_secs_f32() * 1000.0,
                fixed_ms: fixed_time.as_secs_f32() * 1000.0,
                render_ms: begin.elapsed().as_secs_f32() * 1000.0,
            };
            game.observe_render(trace);
        }
        self.panels
            .draw(event_loop, game, renderer, &self.gui_context)?;
        if game.exit_requested() {
            event_loop.exit();
        }
        self.frames += 1;
        self.total_frames += 1;
        self.title_timer += dt;
        if self.title_timer >= 0.5 {
            if game.player_window_settings().is_none() {
                self.window.as_ref().unwrap().set_title(&format!(
                "RustyFur2D | {:.0} FPS | {} entities | {} | WASD: move | F1: colliders | F3: editor",
                self.frames as f32 / self.title_timer, game.world().len(), renderer.adapter_name));
            }
            self.frames = 0;
            self.title_timer = 0.0;
        }
        if self.frame_limit.is_some_and(|n| self.total_frames >= n) {
            println!("Smoke run completed: {} frames", self.total_frames);
            event_loop.exit();
        }
        Ok(())
    }
}
impl<G: Game + 'static> ApplicationHandler for App<G> {
    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(game) = &mut self.game { game.application_pause(true); }
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(game) = &mut self.game { game.application_pause(false); }
        let result = if let Some((game, atlas)) = self.initial.take() {
            self.init_game(event_loop, game, atlas, true)
        } else if let Some(loader) = self.loader.take() {
            Splash::new(event_loop).map(|splash| {
                let (sender, messages) = mpsc::channel();
                self.startup = Some(Startup {
                    splash,
                    loader: Some(loader),
                    messages,
                    sender: Some(sender),
                    finish: None,
                    progress: 0,
                    status: "Starting engine",
                    needs_redraw: true,
                });
            })
        } else {
            Ok(())
        };
        if let Err(error) = result {
            self.error = Some(error);
            event_loop.exit();
        }
    }
    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: winit::event::DeviceId, event:winit::event::DeviceEvent) {
        if let winit::event::DeviceEvent::MouseMotion { delta } = event {
            if self.input.mouse_captured() && self.window.as_ref().is_some_and(|w|w.has_focus()) {
                if let Some(game)=self.game.as_mut().filter(|g|g.accepts_input() && !g.paused()) {
                    self.input.relative_motion(delta);
                    game.input_changed(&self.input);
                }
            }
        }
    }
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(startup) = &mut self.startup {
            if startup.splash.window.id() == id {
                match event {
                    WindowEvent::CloseRequested => event_loop.exit(),
                    WindowEvent::RedrawRequested => {
                        if let Err(error) = self.draw_startup(event_loop) {
                            self.error = Some(error);
                            event_loop.exit();
                        }
                    }
                    WindowEvent::Resized(_) => startup.needs_redraw = true,
                    _ => {}
                }
            }
            return;
        }
        let Some(game) = self.game.as_mut() else {
            return;
        };
        if let Some(window) = &self.window {
            self.panels
                .track_drag(window, id, &event, game, self.gui_context.zoom_factor());
        }
        if self.panels.event(id, &event, game, &mut self.input) {
            if self.minimized && matches!(event, WindowEvent::RedrawRequested) {
                if let Err(error) = self.draw(event_loop) {
                    self.error = Some(error);
                    event_loop.exit();
                }
            }
            return;
        }
        if !self.window.as_ref().is_some_and(|window| window.id() == id) {
            return;
        }
        if let WindowEvent::KeyboardInput { event, .. } = &event {
            if let PhysicalKey::Code(code) = event.physical_key {
                if event.state == ElementState::Pressed
                    && !event.repeat
                    && game.capture_binding(code)
                {
                    return;
                }
            }
        }
        let consumed = if let (Some(gui), Some(window)) = (&mut self.gui_state, &self.window) {
            gui.on_window_event(window, &event).consumed
        } else {
            false
        };
        self.input.pointer_event(&event, consumed);
        if Input::is_pointer_event(&event) && !game.paused() { game.input_changed(&self.input); }
        match event {
            WindowEvent::CloseRequested => {
                if game.request_close() {
                    event_loop.exit();
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    if code == KeyCode::Escape
                        && event.state == ElementState::Pressed
                        && !consumed
                        && !self.gui_context.wants_keyboard_input()
                        && game.request_close()
                    {
                        event_loop.exit();
                    }
                    if !consumed || event.state == ElementState::Released {
                        self.input.key_with_text(code, event.state, event.logical_key.to_text());
                        if !game.paused() { game.input_changed(&self.input); }
                    }
                }
            }
            WindowEvent::Focused(focused) => {
                if !focused {
                    if let Some(window)=&self.window {self.input.sync_capture(window,false);}
                    self.input.clear(); if !game.paused() { game.input_changed(&self.input); } }
                game.application_focus(focused);
            }
            WindowEvent::DroppedFile(path) => game.dropped_file(&path),
            WindowEvent::Resized(size) => {
                self.minimized = size.width == 0 || size.height == 0;
                if let Some(renderer) = &mut self.renderer {
                    renderer.resize(size);
                }
                self.last_frame = Instant::now();
            }
            WindowEvent::RedrawRequested if !self.minimized => {
                if let Err(e) = self.draw(event_loop) {
                    self.error = Some(e);
                    event_loop.exit();
                }
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.error.is_some() {
            return;
        }
        if let Some(startup) = &mut self.startup {
            loop {
                match startup.messages.try_recv() {
                    Ok(StartupEvent::Progress(progress, status)) => {
                        startup.progress = progress;
                        startup.status = status;
                        startup.needs_redraw = true;
                    }
                    Ok(StartupEvent::Finished(Ok(finish))) => {
                        startup.finish = Some(finish);
                        startup.progress = 80;
                        startup.status = "Initializing world and graphics";
                        startup.needs_redraw = true;
                        break;
                    }
                    Ok(StartupEvent::Finished(Err(error))) => {
                        self.error = Some(error);
                        event_loop.exit();
                        return;
                    }
                    Err(mpsc::TryRecvError::Disconnected) if startup.progress < 80 => {
                        self.error = Some(anyhow::anyhow!("Asset loading stopped unexpectedly"));
                        event_loop.exit();
                        return;
                    }
                    Err(_) => break,
                }
            }
            let ready = startup.progress == 100
                && startup
                    .splash
                    .shown_at
                    .is_some_and(|time| time.elapsed() >= MIN_SPLASH_TIME);
            if startup.needs_redraw || ready {
                startup.splash.window.request_redraw();
            }
            event_loop.set_control_flow(ControlFlow::WaitUntil(
                Instant::now() + Duration::from_millis(16),
            ));
        } else if self.minimized {
            self.panels.request_redraw();
        } else {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
        }
    }
}
