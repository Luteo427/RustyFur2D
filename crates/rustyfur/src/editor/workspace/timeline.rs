use super::*;
use crate::{
    animation::{play_clip, sample_curve, Animator2D, CurveKey2D as PropertyKey},
    assets::{relative_asset_path, valid_asset_path},
    object_components::{ObjectComponent, PlayableDirector2D},
    project_data::{self, ProjectAsset},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Default, Serialize, Deserialize)]
struct Track {
    autoplay: bool,
    cues: Vec<Cue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    properties: Vec<PropertyTrack>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Cue {
    seconds: f32,
    object: String,
    clip: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    signal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    action: Option<TimelineAction>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
enum TimelineAction {
    PlayAudio,
    StopAudio,
    CameraCut,
    ReleaseCamera,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Property {
    PositionX,
    PositionY,
    #[serde(alias = "PositionZ")]
    LayerDepth,
    RotationZ,
    ScaleX,
    ScaleY,
    Opacity,
}

impl Property {
    const ALL: [Self; 7] = [
        Self::PositionX,
        Self::PositionY,
        Self::LayerDepth,
        Self::RotationZ,
        Self::ScaleX,
        Self::ScaleY,
        Self::Opacity,
    ];

    fn read(self, object: &SceneObject) -> f32 {
        match self {
            Self::PositionX => object.transform.position.x,
            Self::PositionY => object.transform.position.y,
            Self::LayerDepth => object.transform.position.z,
            Self::RotationZ => object
                .transform
                .rotation
                .to_euler(glam::EulerRot::XYZ)
                .2
                .to_degrees(),
            Self::ScaleX => object.transform.scale.x,
            Self::ScaleY => object.transform.scale.y,
            Self::Opacity => object.sprite.tint[3],
        }
    }

    fn apply(self, world: &hecs::World, entity: hecs::Entity, value: f32) {
        if self == Self::Opacity {
            if let Ok(mut sprite) = world.get::<&mut Sprite>(entity) {
                sprite.tint[3] = value.clamp(0.0, 1.0);
            }
            return;
        }
        let Ok(mut transform) = world.get::<&mut Transform>(entity) else {
            return;
        };
        match self {
            Self::PositionX => transform.position.x = value,
            Self::PositionY => transform.position.y = value,
            Self::LayerDepth => transform.position.z = value,
            Self::RotationZ => transform.rotation = Quat::from_rotation_z(value.to_radians()),
            Self::ScaleX => transform.scale.x = value.max(0.001),
            Self::ScaleY => transform.scale.y = value.max(0.001),
            Self::Opacity => {}
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct PropertyTrack {
    object: String,
    property: Property,
    keys: Vec<PropertyKey>,
}

impl PropertyTrack {
    fn sample(&self, seconds: f32) -> Option<f32> {
        sample_curve(&self.keys, seconds)
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Timelines(BTreeMap<String, Track>);

impl ProjectAsset for Timelines {
    const FILE_NAME: &'static str = "timeline.rftime";

    fn validate(&self) -> Result<()> {
        for (scene, track) in &self.0 {
            anyhow::ensure!(valid_asset_path(scene), "Invalid scene path in Timeline");
            for cue in &track.cues {
                anyhow::ensure!(
                    (0.0..=3600.0).contains(&cue.seconds),
                    "Invalid time in Timeline"
                );
                anyhow::ensure!(
                    !cue.object.is_empty()
                        && (cue.action.is_some()
                            || cue
                                .signal
                                .as_ref()
                                .map_or(!cue.clip.is_empty(), |signal| !signal.is_empty())),
                    "Timeline cue is incomplete"
                );
            }
            for property in &track.properties {
                anyhow::ensure!(
                    !property.object.is_empty()
                        && property
                            .keys
                            .iter()
                            .all(|key| (0.0..=3600.0).contains(&key.seconds) && key.valid_values()),
                    "Invalid Timeline property track"
                );
            }
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct TimelineEditor {
    root: Option<PathBuf>,
    data: Timelines,
    was_playing: bool,
    playback: Option<Playback>,
    signals: std::collections::VecDeque<(String, String)>,
    pub(super) camera: Option<usize>,
}

struct Playback {
    scene: PathBuf,
    cues: Vec<Cue>,
    properties: Vec<PropertyTrack>,
    next: usize,
    seconds: f32,
    settings: PlayableDirector2D,
}

impl Editor {
    pub(crate) fn timeline_camera(&self) -> Option<usize> {
        self.workspace.timeline.camera
    }
    fn director_configuration(&self) -> Option<PlayableDirector2D> {
        let scene = self.runtime_scene();
        scene
            .objects
            .iter()
            .enumerate()
            .filter(|(index, _)| scene.active_in_hierarchy(*index))
            .find_map(|(_, object)| {
                object.components.iter().find_map(|component| {
                    if let ObjectComponent::PlayableDirector(config) = component {
                        Some(*config)
                    } else {
                        None
                    }
                })
            })
    }

    pub fn take_timeline_signals(&mut self) -> impl Iterator<Item = (String, String)> + '_ {
        self.workspace.timeline.signals.drain(..)
    }
    pub(super) fn begin_timeline_frame(&mut self) {
        let root = self.project_asset_root();
        if self.workspace.timeline.root.as_deref() != Some(root) {
            let root = root.to_owned();
            let data = project_data::load(&root).unwrap_or_else(|error| {
                self.workspace.log(true, format!("{error:#}"));
                Timelines::default()
            });
            self.workspace.timeline = TimelineEditor {
                root: Some(root),
                data,
                ..Default::default()
            };
        }
        if self.workspace.playing != self.workspace.timeline.was_playing {
            self.workspace.timeline.was_playing = self.workspace.playing;
            self.workspace.timeline.playback = None;
            self.workspace.timeline.camera = None;
            self.workspace.timeline.signals.clear();
            if self.workspace.playing {
                if let Ok(key) =
                    relative_asset_path(self.project_asset_root(), self.document.path())
                {
                    if self
                        .workspace
                        .timeline
                        .data
                        .0
                        .get(&key)
                        .is_some_and(|track| {
                            self.director_configuration()
                                .map_or(track.autoplay, |director| director.autoplay)
                        })
                    {
                        self.start_timeline(&key);
                    }
                }
            }
        }
    }

    fn start_timeline(&mut self, key: &str) {
        if let Some(track) = self.workspace.timeline.data.0.get(key) {
            let mut cues = track.cues.clone();
            cues.sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
            let mut settings = self.director_configuration().unwrap_or_default();
            let mut properties = track.properties.clone();
            for property in &mut properties {
                property
                    .keys
                    .sort_by(|left, right| left.seconds.total_cmp(&right.seconds));
                if let Some(last) = property.keys.last() {
                    settings.duration = settings.duration.max(last.seconds);
                }
            }
            if let Some(last) = cues.last() {
                settings.duration = settings.duration.max(last.seconds);
            }
            self.workspace.timeline.playback = Some(Playback {
                scene: self.document.path().to_owned(),
                cues,
                properties,
                next: 0,
                seconds: 0.0,
                settings,
            });
            self.workspace.timeline.camera = None;
        }
    }

    pub fn step_timeline(&mut self, world: &hecs::World, dt: f32) {
        let Some(playback) = self.workspace.timeline.playback.as_mut() else {
            return;
        };
        if !self.workspace.playing || playback.scene != self.document.path() {
            self.workspace.timeline.playback = None;
            self.workspace.timeline.camera = None;
            return;
        }
        if !playback.settings.looping && playback.seconds >= playback.settings.duration {
            return;
        }
        playback.seconds =
            (playback.seconds + dt * playback.settings.speed).min(playback.settings.duration);
        let mut errors = Vec::new();
        let mut signals = Vec::new();
        while let Some(cue) = playback
            .cues
            .get(playback.next)
            .filter(|cue| cue.seconds <= playback.seconds)
        {
            playback.next += 1;
            let result = (|| -> Result<()> {
                let mut matches = self
                    .document
                    .scene
                    .objects
                    .iter()
                    .enumerate()
                    .filter(|(_, object)| object.name == cue.object);
                let (index, object) = matches.next().ok_or_else(|| {
                    anyhow::anyhow!("Timeline object '{}' is missing", cue.object)
                })?;
                anyhow::ensure!(
                    matches.next().is_none(),
                    "Timeline object name '{}' is ambiguous",
                    cue.object
                );
                let entity = *self.preview_entities.get(index).ok_or_else(|| {
                    anyhow::anyhow!("Timeline object '{}' is unavailable", cue.object)
                })?;
                if let Some(action) = cue.action {
                    match action {
                        TimelineAction::PlayAudio => {
                            crate::audio::play_audio_source(world, entity)?
                        }
                        TimelineAction::StopAudio => {
                            crate::audio::stop_audio_source(world, entity)?
                        }
                        TimelineAction::CameraCut => self.workspace.timeline.camera = Some(index),
                        TimelineAction::ReleaseCamera => self.workspace.timeline.camera = None,
                    }
                } else if let Some(signal) = &cue.signal {
                    for receiver in object
                        .components
                        .iter()
                        .filter_map(|component| {
                            if let ObjectComponent::SignalReceiver(receiver) = component {
                                Some(receiver)
                            } else {
                                None
                            }
                        })
                        .filter(|receiver| receiver.signal == *signal)
                    {
                        if !receiver.trigger.is_empty() {
                            crate::animation::fire_animator_trigger(
                                world,
                                entity,
                                &receiver.trigger,
                            )?;
                        }
                        signals.push((object.name.clone(), signal.clone()));
                    }
                } else {
                    play_clip(world, entity, &cue.clip, true)?;
                }
                Ok(())
            })();
            if let Err(error) = result {
                errors.push(format!("Timeline: {error:#}"));
            }
        }
        for track in &playback.properties {
            let mut targets = self
                .document
                .scene
                .objects
                .iter()
                .enumerate()
                .filter(|(_, object)| object.name == track.object);
            if let Some((index, _)) = targets.next() {
                if targets.next().is_none() {
                    if let (Some(&entity), Some(value)) = (
                        self.preview_entities.get(index),
                        track.sample(playback.seconds),
                    ) {
                        track.property.apply(world, entity, value);
                    }
                }
            }
        }
        if playback.settings.looping && playback.seconds >= playback.settings.duration {
            playback.seconds -= playback.settings.duration;
            playback.next = 0;
        }
        for signal in signals {
            if self.workspace.timeline.signals.len() >= 128 {
                self.workspace.timeline.signals.pop_front();
            }
            self.workspace.timeline.signals.push_back(signal);
        }
        for error in errors {
            self.workspace.log(true, error);
        }
    }

    pub(super) fn copy_built_timeline(&self, source: &Path, destination: &Path) -> Result<()> {
        const ENTRY_SCENE: &str = "playground.ron";
        if !source.join(Timelines::FILE_NAME).is_file() {
            return Ok(());
        }
        let key = relative_asset_path(source, self.document.path()).ok();
        if key.as_deref() != Some(ENTRY_SCENE) {
            let mut timelines: Timelines = project_data::load(source)?;
            let active = key.as_ref().and_then(|key| timelines.0.get(key)).cloned();
            timelines.0.remove(ENTRY_SCENE);
            if let Some(track) = active {
                timelines.0.insert(ENTRY_SCENE.into(), track);
            }
            project_data::save(destination, &timelines)?;
        }
        Ok(())
    }

    pub(super) fn timeline_panel(&mut self, ui: &mut egui::Ui) {
        let Ok(key) = relative_asset_path(self.project_asset_root(), self.document.path()) else {
            ui.label("Save the scene inside Assets to edit its Timeline.");
            return;
        };
        let mut play = false;
        let mut save = false;
        let selected = self
            .selected
            .and_then(|index| self.document.scene.objects.get(index));
        let state = &mut self.workspace.timeline;
        let track = state.data.0.entry(key.clone()).or_default();
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut track.autoplay, "Autoplay");
            save = ui.button("Save Timeline").clicked();
            play = ui
                .add_enabled(
                    self.workspace.playing
                        && (!track.cues.is_empty() || !track.properties.is_empty()),
                    egui::Button::new("Play from Start"),
                )
                .clicked();
            if ui.button("Stop Sequencing").clicked() {
                state.playback = None;
                state.camera = None;
            }
        });
        if let Some(current) = &state.playback {
            ui.label(format!(
                "{:.2} s · {}/{} cues fired",
                current.seconds,
                current.next,
                current.cues.len()
            ));
        }
        if let Some((object, animator)) =
            selected.and_then(|object| object.animator.as_ref().map(|animator| (object, animator)))
        {
            ui.menu_button("Add Clip Cue for Selection", |ui| {
                for clip in &animator.clips {
                    if ui.button(&clip.name).clicked() {
                        track.cues.push(Cue {
                            seconds: track
                                .cues
                                .last()
                                .map_or(0.0, |cue| (cue.seconds + 1.0).min(3600.0)),
                            object: object.name.clone(),
                            clip: clip.name.clone(),
                            signal: None,
                            action: None,
                        });
                        ui.close_menu();
                    }
                }
            });
        } else {
            ui.label("Select a scene object with an Animator to add a clip cue.");
        }
        if let Some((object, signal)) = selected
            .and_then(|object| {
                object.components.iter().find_map(|component| {
                    if let ObjectComponent::SignalReceiver(receiver) = component {
                        Some((object, receiver.signal.as_str()))
                    } else {
                        None
                    }
                })
            })
            .filter(|(_, signal)| !signal.is_empty())
        {
            if ui.button(format!("Add Signal: {signal}")).clicked() {
                track.cues.push(Cue {
                    seconds: track
                        .cues
                        .last()
                        .map_or(0.0, |cue| (cue.seconds + 1.0).min(3600.0)),
                    object: object.name.clone(),
                    clip: String::new(),
                    signal: Some(signal.to_owned()),
                    action: None,
                });
            }
        }
        if let Some(object) = selected {
            ui.horizontal_wrapped(|ui| {
                let mut add = |action| {
                    track.cues.push(Cue {
                        seconds: track
                            .cues
                            .last()
                            .map_or(0.0, |cue| (cue.seconds + 1.0).min(3600.0)),
                        object: object.name.clone(),
                        clip: String::new(),
                        signal: None,
                        action: Some(action),
                    })
                };
                if object.audio_source.is_some() {
                    if ui.button("Play Audio Cue").clicked() {
                        add(TimelineAction::PlayAudio);
                    }
                    if ui.button("Stop Audio Cue").clicked() {
                        add(TimelineAction::StopAudio);
                    }
                }
                if object.camera_height().is_some()
                    || object
                        .components
                        .iter()
                        .any(|component| matches!(component, ObjectComponent::CinemachineCamera(_)))
                {
                    if ui.button("Camera Cut").clicked() {
                        add(TimelineAction::CameraCut);
                    }
                    if ui.button("Release Camera").clicked() {
                        add(TimelineAction::ReleaseCamera);
                    }
                }
                ui.menu_button("Add Property Track", |ui| {
                    for property in Property::ALL {
                        if ui.button(format!("{property:?}")).clicked() {
                            track.properties.push(PropertyTrack {
                                object: object.name.clone(),
                                property,
                                keys: vec![PropertyKey {
                                    seconds: 0.0,
                                    value: property.read(object),
                                    ..Default::default()
                                }],
                            });
                            ui.close_menu();
                        }
                    }
                });
            });
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            track.cues.retain_mut(|cue| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut cue.seconds)
                            .range(0.0..=3600.0)
                            .speed(0.05)
                            .suffix(" s"),
                    );
                    ui.label(&cue.object);
                    ui.label(if let Some(action) = cue.action {
                        format!("{action:?}")
                    } else {
                        cue.signal
                            .as_ref()
                            .map_or_else(|| cue.clip.clone(), |signal| format!("Signal: {signal}"))
                    });
                    !ui.small_button("Remove").clicked()
                })
                .inner
            });
            track.properties.retain_mut(|property| {
                let keep = ui
                    .horizontal(|ui| {
                        ui.strong(format!("{} · {:?}", property.object, property.property));
                        if ui.button("Add Key").clicked() {
                            let last = property.keys.last().copied().unwrap_or(PropertyKey {
                                seconds: 0.0,
                                value: 0.0,
                                ..Default::default()
                            });
                            property.keys.push(PropertyKey {
                                seconds: (last.seconds + 1.0).min(3600.0),
                                ..last
                            });
                        }
                        !ui.small_button("Remove Track").clicked()
                    })
                    .inner;
                property.keys.retain_mut(|key| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut key.seconds)
                                .range(0.0..=3600.0)
                                .suffix(" s")
                                .speed(0.05),
                        );
                        ui.add(egui::DragValue::new(&mut key.value).speed(0.1));
                        super::curve_editor::fields(ui, key);
                        !ui.small_button("Remove Key").clicked()
                    })
                    .inner
                });
                property
                    .keys
                    .sort_by(|a, b| a.seconds.total_cmp(&b.seconds));
                super::curve_editor::preview(ui, &property.keys);
                keep
            });
        });
        if save {
            self.report(
                project_data::save(self.project_asset_root(), &self.workspace.timeline.data),
                "Saved Timeline",
            );
        }
        if play {
            self.start_timeline(&key);
        }
    }

    pub(super) fn animation_asset_upgrader(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        let objects = &self.document.scene.objects;
        let legacy_count = objects
            .iter()
            .filter(|object| object.animation.is_some() && object.animator.is_none())
            .count();
        ui.label(format!(
            "{legacy_count} legacy sprite animations in the active scene."
        ));
        if ui
            .add_enabled(
                !self.workspace.playing && legacy_count > 0,
                egui::Button::new("Upgrade Active Scene"),
            )
            .clicked()
        {
            let mut scene = self.document.scene.clone();
            for object in &mut scene.objects {
                if object.animator.is_none() {
                    object.animator = object.animation.take().map(Animator2D::from_clip);
                }
            }
            *changed |= self.apply_edit(scene);
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for object in &self.document.scene.objects {
                if object.animation.is_some() && object.animator.is_none() {
                    ui.label(&object.name);
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::CurveInterpolation2D;
    use crate::{animation::AnimationClip2D, components::Animation, scene::ObjectKind};

    #[test]
    fn timeline_curves_apply_the_outgoing_key_and_keep_legacy_tracks_linear() -> Result<()> {
        let mut track: PropertyTrack = ron::from_str(
            r#"(object: "Actor", property: PositionX, keys: [(seconds: 0.0, value: 0.0), (seconds: 1.0, value: 8.0)])"#,
        )?;
        assert_eq!(track.sample(0.25), Some(2.0));
        track.keys[0].interpolation = CurveInterpolation2D::Smooth;
        assert_eq!(track.sample(0.25), Some(1.25));
        track.keys[0].interpolation = CurveInterpolation2D::Step;
        assert_eq!(track.sample(0.99), Some(0.0));
        assert_eq!(track.sample(1.0), Some(8.0));
        Ok(())
    }

    #[test]
    fn saved_timeline_starts_clip_at_its_cue_in_the_running_world() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut editor = Editor::new(
            Scene { objects: vec![] },
            root.path().join("playground.ron"),
        );
        let mut actor = editor.new_scene_object(ObjectKind::Sprite, "Actor");
        let target = actor.name.clone();
        let mut animator = Animator2D::from_clip(Animation::new(vec![[0.0; 4]], 0.125)?);
        animator.clips.push(AnimationClip2D {
            sprite_curve_cleared: false,
            properties: vec![],
            name: "Jump".into(),
            animation: Animation::new(vec![[0.5; 4]], 0.125)?,
            playback: Default::default(),
            on_complete: None,
            events: vec![],
            bones: vec![],
            blend: None,
        });
        actor.animator = Some(animator);
        editor.document.scene.objects.push(actor);
        let mut data = Timelines(BTreeMap::from([(
            "playground.ron".into(),
            Track {
                autoplay: true,
                properties: vec![],
                cues: vec![Cue {
                    seconds: 0.5,
                    object: target,
                    clip: "Jump".into(),
                    signal: None,
                    action: None,
                }],
            },
        )]));
        project_data::save(root.path(), &data)?;
        editor.document.path = root.path().join("different.ron");
        let built = tempfile::tempdir()?;
        editor.copy_built_timeline(root.path(), built.path())?;
        let published: Timelines = project_data::load(built.path())?;
        assert!(!published.0.contains_key("playground.ron"));
        let mut alternate = data.0["playground.ron"].clone();
        alternate.cues[0].seconds = 1.0;
        data.0.insert("different.ron".into(), alternate);
        project_data::save(root.path(), &data)?;
        editor.copy_built_timeline(root.path(), built.path())?;
        let published: Timelines = project_data::load(built.path())?;
        assert_eq!(published.0["playground.ron"].cues[0].seconds, 1.0);
        editor.document.path = root.path().join("playground.ron");
        let mut world = hecs::World::new();
        editor.rebuild(&mut world);
        editor.workspace.playing = true;
        editor.begin_timeline_frame();
        let actor = editor.preview_entities[0];
        editor.step_timeline(&world, 0.25);
        assert_eq!(world.get::<&Sprite>(actor)?.uv, [0.0; 4]);
        editor.step_timeline(&world, 0.25);
        assert_eq!(world.get::<&Sprite>(actor)?.uv, [0.5; 4]);
        Ok(())
    }
}
