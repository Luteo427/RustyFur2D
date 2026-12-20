use super::*;
use crate::audio::{
    AudioClip2D, AudioCompressor2D, AudioEqualizer2D, AudioFilters2D, AudioGroup2D, AudioGroupId,
    AudioLimiter2D, AudioMixer2D, AudioMixerPeaks, AudioSource2D, AudioSystem2D, AudioTransport,
    play_audio_source, stop_audio_source,
};
use std::collections::HashMap;

pub(super) struct AudioClipDrag(pub PathBuf);

#[derive(Default)]
pub(super) struct MixerEditor {
    root: Option<PathBuf>,
    current: AudioMixer2D,
    saved: AudioMixer2D,
    snapshot_name: String,
    fade_seconds: f32,
    preview: Option<(AudioMixer2D, crate::audio::MixerTransition2D)>,
    selected: Option<AudioGroupId>,
    name: String,
    confirm_remove: bool,
    peaks: AudioMixerPeaks,
    meters: HashMap<AudioGroup2D, MeterDisplay>,
}

#[derive(Default)]
struct MeterDisplay {
    peak: f32,
    clip_hold: f32,
}

impl MeterDisplay {
    fn update(&mut self, peak: f32, elapsed: f32) {
        self.peak = (self.peak * 10.0_f32.powf(-1.5 * elapsed)).max(peak);
        self.clip_hold = if peak >= 1.0 {
            1.0
        } else {
            (self.clip_hold - elapsed).max(0.0)
        };
    }

    fn show(&self, ui: &mut egui::Ui) {
        let db = 20.0 * self.peak.log10();
        let (color, text) = if self.clip_hold > 0.0 {
            (Color32::from_rgb(171, 51, 61), "CLIP".to_owned())
        } else if db >= -60.0 {
            (Color32::from_rgb(38, 102, 75), format!("{db:.1} dBFS"))
        } else {
            (Color32::from_rgb(38, 102, 75), "−∞ dBFS".to_owned())
        };
        ui.add(
            egui::ProgressBar::new(((db + 60.0) / 60.0).clamp(0.0, 1.0))
                .desired_width(112.0)
                .fill(color)
                .text(text),
        )
        .on_hover_text(
            "Peak sample level after mixer gain and effects. CLIP indicates 0 dBFS or higher.",
        );
    }
}

fn filter_control(
    ui: &mut egui::Ui,
    name: &str,
    description: &str,
    cutoff: &mut Option<f32>,
    default_cutoff: f32,
) {
    let mut enabled = cutoff.is_some();
    if ui
        .checkbox(&mut enabled, name)
        .on_hover_text(description)
        .changed()
    {
        *cutoff = enabled.then_some(default_cutoff);
    }
    if let Some(frequency) = cutoff {
        ui.add(
            egui::Slider::new(frequency, AudioFilters2D::MIN_HZ..=AudioFilters2D::MAX_HZ)
                .logarithmic(true)
                .fixed_decimals(0)
                .suffix(" Hz"),
        );
    }
}

fn equalizer_controls(ui: &mut egui::Ui, equalizer: &mut AudioEqualizer2D) {
    ui.checkbox(&mut equalizer.enabled, "Equalizer");
    if equalizer.enabled {
        for (label, gain) in [
            ("Low (200 Hz)", &mut equalizer.low_db),
            ("Mid (1 kHz)", &mut equalizer.mid_db),
            ("High (4 kHz)", &mut equalizer.high_db),
        ] {
            ui.add(
                egui::Slider::new(gain, AudioEqualizer2D::GAIN_DB)
                    .suffix(" dB")
                    .text(label),
            );
        }
    }
}

fn compressor_controls(ui: &mut egui::Ui, compressor: &mut AudioCompressor2D) {
    ui.checkbox(&mut compressor.enabled, "Compressor");
    if !compressor.enabled {
        return;
    }
    ui.add(
        egui::Slider::new(
            &mut compressor.threshold_db,
            AudioCompressor2D::THRESHOLD_DB,
        )
        .suffix(" dBFS")
        .text("Threshold"),
    );
    ui.add(
        egui::Slider::new(&mut compressor.ratio, AudioCompressor2D::RATIO)
            .suffix(":1")
            .text("Ratio"),
    );
    ui.add(
        egui::Slider::new(&mut compressor.attack_ms, AudioCompressor2D::ATTACK_MS)
            .logarithmic(true)
            .suffix(" ms")
            .text("Attack"),
    );
    ui.add(
        egui::Slider::new(&mut compressor.release_ms, AudioCompressor2D::RELEASE_MS)
            .logarithmic(true)
            .suffix(" ms")
            .text("Release"),
    );
    ui.add(
        egui::Slider::new(&mut compressor.makeup_db, AudioCompressor2D::MAKEUP_DB)
            .suffix(" dB")
            .text("Makeup"),
    );
}

fn limiter_controls(ui: &mut egui::Ui, limiter: &mut AudioLimiter2D) {
    ui.checkbox(&mut limiter.enabled, "Limiter");
    if !limiter.enabled {
        return;
    }
    ui.add(
        egui::Slider::new(&mut limiter.ceiling_db, AudioLimiter2D::CEILING_DB)
            .suffix(" dBFS")
            .text("Ceiling"),
    );
    ui.add(
        egui::Slider::new(&mut limiter.release_ms, AudioLimiter2D::RELEASE_MS)
            .logarithmic(true)
            .suffix(" ms")
            .text("Release"),
    );
}

impl MixerEditor {
    fn clear_selection(&mut self) {
        self.selected = None;
        self.name.clear();
        self.confirm_remove = false;
    }

    fn group_controls(&mut self, ui: &mut egui::Ui) -> Result<()> {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.name).hint_text("Group name"));
            if let Some(id) = self.selected {
                if ui.button("Rename Group").clicked() {
                    self.current.rename_group(id, &self.name)?;
                }
                if ui.button("New Group").clicked() {
                    self.clear_selection();
                }
                if ui.button("Remove Group…").clicked() {
                    self.confirm_remove = true;
                }
            } else if ui.button("Add Group").clicked() {
                let id = self.current.add_group(&self.name)?;
                self.selected = Some(id);
                self.name = self.current.group_name(AudioGroup2D::Custom(id)).to_owned();
            }
            Ok::<(), anyhow::Error>(())
        })
        .inner?;
        if let Some(id) = self.selected {
            let mut parent = self.current.parent_group(AudioGroup2D::Custom(id));
            let original = parent;
            egui::ComboBox::from_label("Output bus")
                .selected_text(self.current.group_name(parent))
                .show_ui(ui, |ui| {
                    for output in self
                        .current
                        .groups()
                        .filter(|output| *output != AudioGroup2D::Custom(id))
                    {
                        ui.selectable_value(&mut parent, output, self.current.group_name(output));
                    }
                });
            if parent != original {
                self.current.set_group_parent(id, parent)?;
            }
        }
        if self.confirm_remove {
            if let Some(id) = self.selected {
                ui.horizontal_wrapped(|ui| {
                    ui.label("Sources assigned to this group will use Master.");
                    if ui.button("Remove").clicked() {
                        self.current.remove_group(id);
                        self.clear_selection();
                    }
                    if ui.button("Cancel").clicked() {
                        self.confirm_remove = false;
                    }
                });
            }
        }
        Ok(())
    }
}

impl Editor {
    fn ensure_audio_mixer(&mut self) {
        let root = self.project_asset_root();
        if self.workspace.mixer.root.as_deref() != Some(root) {
            let root = root.to_owned();
            let mixer = AudioMixer2D::load(&root).unwrap_or_else(|error| {
                self.workspace.log(true, format!("{error:#}"));
                AudioMixer2D::default()
            });
            self.workspace.mixer = MixerEditor {
                root: Some(root),
                saved: mixer.clone(),
                current: mixer,
                ..Default::default()
            };
        }
    }

    pub fn audio_project(&mut self) -> (&Path, &AudioMixer2D) {
        self.ensure_audio_mixer();
        (self.project_asset_root(), &self.workspace.mixer.current)
    }

    pub fn audio_project_at(
        &mut self,
        transport: AudioTransport,
        dt: f32,
    ) -> (&Path, &AudioMixer2D) {
        self.ensure_audio_mixer();
        let state = &mut self.workspace.mixer;
        if transport == AudioTransport::Stopped {
            state.preview = None;
        } else if transport == AudioTransport::Playing {
            if let Some((channels, fade)) = &mut state.preview {
                fade.advance(channels, dt);
            }
        }
        let state = &self.workspace.mixer;
        (
            self.project_asset_root(),
            state
                .preview
                .as_ref()
                .map_or(&state.current, |(channels, _)| channels),
        )
    }

    pub fn update_audio_meters(
        &mut self,
        audio: &AudioSystem2D,
        transport: AudioTransport,
        elapsed: f32,
    ) {
        let mixer = &mut self.workspace.mixer;
        audio.read_mixer_peaks(&mut mixer.peaks);
        if transport != AudioTransport::Playing || !self.open {
            mixer.meters.clear();
            return;
        }
        let elapsed = elapsed.clamp(0.0, 0.25);
        mixer.meters.retain(|&group, meter| {
            if mixer.current.channel(group).is_none() {
                return false;
            }
            meter.update(mixer.peaks.remove(&group).unwrap_or(0.0), elapsed);
            meter.peak >= 0.001 || meter.clip_hold > 0.0
        });
        for (&group, &peak) in &mixer.peaks {
            if peak >= 0.001 && mixer.current.channel(group).is_some() {
                mixer.meters.entry(group).or_default().update(peak, elapsed);
            }
        }
    }

    pub(super) fn audio_mixer_panel(&mut self, ui: &mut egui::Ui) {
        self.ensure_audio_mixer();
        egui::ScrollArea::vertical().show(ui, |ui| {
            let mixer = &mut self.workspace.mixer;
            egui::Grid::new("audio_mixer_channels").show(ui, |ui| {
                let groups: Vec<_> = mixer.current.groups().collect();
                for group in groups {
                    let name = mixer.current.group_name(group);
                    if let AudioGroup2D::Custom(id) = group {
                        if ui
                            .selectable_label(mixer.selected == Some(id), name)
                            .clicked()
                        {
                            mixer.selected = Some(id);
                            mixer.name = name.to_owned();
                            mixer.confirm_remove = false;
                        }
                    } else {
                        ui.strong(name);
                    }
                    let channel = mixer
                        .current
                        .channel_mut(group)
                        .expect("Listed mixer group");
                    let mut gain_db = (20. * channel.volume.log10()).max(-80.);
                    if ui
                        .add(egui::Slider::new(&mut gain_db, -80.0..=20.0).suffix(" dB"))
                        .changed()
                    {
                        channel.volume = 10_f32.powf(gain_db / 20.);
                    }
                    ui.checkbox(&mut channel.mute, "Mute");
                    if group != AudioGroup2D::Master {
                        ui.checkbox(&mut channel.solo, "Solo")
                            .on_hover_text("Silence outputs outside the soloed groups");
                    } else {
                        ui.label("");
                    }
                    mixer
                        .meters
                        .get(&group)
                        .unwrap_or(&MeterDisplay::default())
                        .show(ui);
                    let filters = &mut channel.filters;
                    let count = usize::from(filters.high_pass_hz.is_some())
                        + usize::from(filters.low_pass_hz.is_some())
                        + usize::from(channel.equalizer.enabled)
                        + usize::from(channel.compressor.enabled)
                        + usize::from(channel.limiter.enabled);
                    let label = if count == 0 {
                        "Effects".to_owned()
                    } else {
                        format!("Effects ({count})")
                    };
                    ui.push_id(group, |ui| {
                        ui.menu_button(label, |ui| {
                            filter_control(
                                ui,
                                "High Pass",
                                "Attenuate frequencies below the cutoff",
                                &mut filters.high_pass_hz,
                                120.0,
                            );
                            filter_control(
                                ui,
                                "Low Pass",
                                "Attenuate frequencies above the cutoff",
                                &mut filters.low_pass_hz,
                                5_000.0,
                            );
                            ui.separator();
                            equalizer_controls(ui, &mut channel.equalizer);
                            ui.separator();
                            compressor_controls(ui, &mut channel.compressor);
                            ui.separator();
                            limiter_controls(ui, &mut channel.limiter);
                        });
                    });
                    ui.push_id((group, "exposed"), |ui| {
                        ui.menu_button("Parameters", |ui| {
                            for &(label, control) in
                                crate::audio::controls::MixerControl2D::PARAMETERS
                            {
                                if let Some(name) = mixer
                                    .current
                                    .exposed_name(group, control)
                                    .map(str::to_owned)
                                {
                                    if ui.button(format!("Remove {name}")).clicked() {
                                        mixer.current.unexpose_control(&name);
                                    }
                                } else if ui.button(format!("Expose {label}")).clicked() {
                                    let name =
                                        format!("{}.{}", mixer.current.group_name(group), label);
                                    if let Err(err) =
                                        mixer.current.expose_control(name, group, control)
                                    {
                                        log::warn!("Mixer parameter: {err}");
                                    }
                                }
                            }
                        })
                    });
                    ui.end_row();
                }
            });
            ui.separator();
            let mut preview_result = Ok(());
            ui.collapsing("Snapshots", |ui| {
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_salt("mixer_snapshots")
                        .selected_text("Select snapshot")
                        .show_ui(ui, |ui| {
                            for name in mixer.current.snapshot_names() {
                                ui.selectable_value(
                                    &mut mixer.snapshot_name,
                                    name.to_owned(),
                                    name,
                                );
                            }
                        });
                    ui.text_edit_singleline(&mut mixer.snapshot_name);
                    if ui
                        .add_enabled(
                            !mixer.snapshot_name.trim().is_empty(),
                            egui::Button::new("Capture snapshot"),
                        )
                        .clicked()
                    {
                        mixer.current.save_snapshot(mixer.snapshot_name.trim());
                        mixer.snapshot_name = mixer.snapshot_name.trim().to_owned();
                    }
                });
                let groups: Vec<_> = mixer
                    .current
                    .groups()
                    .map(|g| (g, mixer.current.group_name(g).to_owned()))
                    .collect();
                if let Some(snapshot) = mixer.current.find_snapshot_mut(&mixer.snapshot_name) {
                    for (group, name) in groups {
                        ui.collapsing(name, |ui| {
                            use crate::audio::MixerTransitionCurve2D::*;
                            for &(label, param) in
                                crate::audio::controls::MixerControl2D::PARAMETERS
                            {
                                let mut curve = snapshot
                                    .curves
                                    .get(&group)
                                    .and_then(|curves| curves.get(&param))
                                    .copied()
                                    .unwrap_or_default();
                                let old = curve;
                                egui::ComboBox::from_label(label)
                                    .selected_text(format!("{curve:?}"))
                                    .show_ui(ui, |ui| {
                                        for mode in [
                                            Linear,
                                            Smoothstep,
                                            Squared,
                                            SquareRoot,
                                            BrickwallStart,
                                            BrickwallEnd,
                                            Attenuation,
                                        ] {
                                            ui.selectable_value(
                                                &mut curve,
                                                mode,
                                                format!("{mode:?}"),
                                            );
                                        }
                                    });
                                if old != curve {
                                    snapshot
                                        .curves
                                        .entry(group)
                                        .or_default()
                                        .insert(param, curve);
                                }
                            }
                        });
                    }
                    ui.add(
                        egui::DragValue::new(&mut mixer.fade_seconds)
                            .range(0.0..=f32::MAX)
                            .speed(0.1)
                            .suffix(" s"),
                    );
                    if ui
                        .add_enabled(self.workspace.playing, egui::Button::new("Play transition"))
                        .clicked()
                    {
                        let target = snapshot.clone();
                        let mut channels = mixer
                            .preview
                            .as_ref()
                            .map_or(&mixer.current, |(c, _)| c)
                            .clone();
                        preview_result = crate::audio::MixerTransition2D::start_snapshot(
                            &mut channels,
                            &target,
                            mixer.fade_seconds,
                        )
                        .map(|fade| mixer.preview = Some((channels, fade)));
                    }
                    if mixer.preview.is_some() && ui.button("Return to authored mix").clicked() {
                        mixer.preview = None;
                    }
                }
            });
            let group_result = preview_result.and_then(|()| mixer.group_controls(ui));
            ui.separator();
            let dirty = mixer.current != mixer.saved;
            let (save, reload) = ui
                .horizontal_wrapped(|ui| {
                    let save = ui.button("Save Mixer").clicked();
                    let reload = ui.button("Reload Mixer").clicked();
                    if dirty {
                        ui.weak("Unsaved mix");
                    }
                    (save, reload)
                })
                .inner;
            if let Err(error) = group_result {
                self.report(Err(error), "");
            }
            if save {
                let root = self.project_asset_root().to_owned();
                let state = &mut self.workspace.mixer;
                let result = state
                    .current
                    .save(&root)
                    .map(|()| state.saved = state.current.clone());
                self.report(result, "Saved Audio Mixer");
                if let Some(directory) = self.workspace.asset_dir.clone() {
                    if let Err(error) = self.workspace.refresh_assets(&directory) {
                        self.report(Err(error), "");
                    }
                }
            }
            if reload {
                let result = AudioMixer2D::load(self.project_asset_root()).map(|mixer| {
                    self.workspace.mixer.saved = mixer.clone();
                    self.workspace.mixer.current = mixer;
                    self.workspace.mixer.preview = None;
                    self.workspace.mixer.clear_selection();
                });
                self.report(result, "Reloaded Audio Mixer");
            }
        });
    }

    pub(super) fn audio_fields(&mut self, ui: &mut egui::Ui, object: &mut SceneObject) {
        if let Some(source) = &mut object.audio_source {
            egui::CollapsingHeader::new("Audio Source")
                .default_open(true)
                .show(ui, |ui| {
                    self.audio_clip_field(ui, source);
                    self.ensure_audio_mixer();
                    let mixer = &self.workspace.mixer.current;
                    egui::ComboBox::from_label("Output group")
                        .selected_text(mixer.group_name(source.group))
                        .show_ui(ui, |ui| {
                            for group in mixer.groups() {
                                ui.selectable_value(
                                    &mut source.group,
                                    group,
                                    mixer.group_name(group),
                                );
                            }
                        });
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut source.play_on_awake, "Play On Awake");
                        ui.checkbox(&mut source.looped, "Loop");
                        ui.checkbox(&mut source.spatial, "Spatial Audio");
                    });
                    ui.add(egui::Slider::new(&mut source.volume, 0.0..=1.0).text("Volume"));
                    ui.add(egui::Slider::new(&mut source.pitch, 0.25..=4.0).text("Pitch"));
                    if source.spatial {
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add(
                                    egui::DragValue::new(&mut source.min_distance)
                                        .range(0.01..=9_999.0)
                                        .speed(0.03)
                                        .prefix("Min distance "),
                                )
                                .changed()
                            {
                                source.max_distance =
                                    source.max_distance.max(source.min_distance + 0.01);
                            }
                            ui.add(
                                egui::DragValue::new(&mut source.max_distance)
                                    .range(
                                        source.min_distance + 0.01
                                            ..=10_000.0_f32.max(source.min_distance + 0.01),
                                    )
                                    .clamp_existing_to_range(false)
                                    .speed(0.08)
                                    .prefix("Max distance "),
                            );
                        });
                    }
                });
        }
        if let Some(listener) = &mut object.audio_listener {
            egui::CollapsingHeader::new("Audio Listener")
                .default_open(true)
                .show(ui, |ui| {
                    ui.add(egui::Slider::new(&mut listener.volume, 0.0..=1.0).text("Volume"));
                    ui.add(egui::DragValue::new(&mut listener.priority).prefix("Priority "));
                });
        }
    }

    fn audio_clip_field(&mut self, ui: &mut egui::Ui, source: &mut AudioSource2D) {
        let root = self.project_asset_root();
        let mut choice = None;
        let combo = egui::ComboBox::from_id_salt("audio_clip")
            .selected_text(
                source
                    .clip
                    .as_ref()
                    .map_or("No audio clip", AudioClip2D::as_str),
            )
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(source.clip.is_none(), "No audio clip")
                    .clicked()
                {
                    choice = Some(None);
                }
                for entry in self
                    .workspace
                    .tree
                    .values()
                    .flatten()
                    .filter(|e| !e.directory && AudioClip2D::is_audio_file(&e.path))
                {
                    if let Ok(clip) = AudioClip2D::from_asset_path(root, &entry.path) {
                        if ui
                            .selectable_label(source.clip.as_ref() == Some(&clip), clip.as_str())
                            .clicked()
                        {
                            choice = Some(Some(clip));
                        }
                    }
                }
            });
        let response = combo
            .response
            .on_hover_text("Choose a clip or drop WAV, OGG or MP3 from Project");
        if !self.workspace.playing {
            if let Some(drag) = response.dnd_release_payload::<AudioClipDrag>() {
                match AudioClip2D::from_asset_path(root, &drag.0) {
                    Ok(clip) => choice = Some(Some(clip)),
                    Err(error) => {
                        self.report(Err(error), "");
                        return;
                    }
                }
            }
            if let Some(choice) = choice {
                if source.clip != choice {
                    if let Some(clip) = &choice {
                        if let Err(error) = clip.check(self.project_asset_root()) {
                            self.report(Err(error), "");
                            return;
                        }
                    }
                    source.clip = choice;
                }
            }
        }
    }

    pub(super) fn audio_runtime_controls(
        &mut self,
        ui: &mut egui::Ui,
        world: &hecs::World,
        index: usize,
    ) {
        let Some(&entity) = self.preview_entities.get(index) else {
            return;
        };
        let Ok(source) = world.get::<&AudioSource2D>(entity) else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label("Audio Source");
            let Some(clip) = &source.clip else {
                ui.weak("No audio clip");
                return;
            };
            let play = ui
                .button("Play / Restart")
                .on_hover_text(clip.as_str())
                .clicked();
            let stop = ui.button("Stop sound").clicked();
            if play {
                self.report(play_audio_source(world, entity), "Audio playback requested");
            } else if stop {
                self.report(stop_audio_source(world, entity), "Audio stopped");
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_mixer_panel_creates_renames_saves_and_removes_a_group() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.path().join("test.ron"));
        editor.ensure_audio_mixer();
        editor.workspace.mixer.name = "Dialogue".into();
        let ctx = egui::Context::default();
        let frame = |editor: &mut Editor, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(760., 480.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| editor.audio_mixer_panel(ui));
                },
            )
        };
        let click = |editor: &mut Editor, label: &str| {
            frame(editor, vec![]);
            let pos = frame(editor, vec![])
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::epaint::Shape::Text(text) if text.galley.job.text == label => {
                        Some(text.visual_bounding_rect().center())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Mixer button {label} missing"));
            let button = |pressed| egui::Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: egui::Modifiers::NONE,
            };
            frame(editor, vec![egui::Event::PointerMoved(pos), button(true)]);
            frame(editor, vec![button(false)]);
        };

        click(&mut editor, "Add Group");
        let id = editor.workspace.mixer.selected.unwrap();
        let route = AudioGroup2D::Custom(id);
        editor.workspace.mixer.name = "Voice".into();
        click(&mut editor, "Rename Group");
        click(&mut editor, "Effects");
        click(&mut editor, "High Pass");
        click(&mut editor, "Equalizer");
        click(&mut editor, "Compressor");
        click(&mut editor, "Limiter");
        click(&mut editor, "Effects (4)");
        click(&mut editor, "Save Mixer");
        let saved = AudioMixer2D::load(root.path())?;
        assert_eq!(saved.group_name(route), "Voice");
        assert_eq!(saved.master.filters.high_pass_hz, Some(120.0));
        assert!(saved.master.equalizer.enabled);
        assert!(saved.master.compressor.enabled);
        assert!(saved.master.limiter.enabled);
        assert_eq!(saved.master.limiter.ceiling_db, -1.0);
        click(&mut editor, "Remove Group…");
        click(&mut editor, "Remove");
        assert!(editor.workspace.mixer.current.channel(route).is_none());
        click(&mut editor, "Reload Mixer");
        assert_eq!(editor.workspace.mixer.current.group_name(route), "Voice");
        assert!(!editor.document.dirty());
        Ok(())
    }
}
