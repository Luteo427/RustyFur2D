use super::*;
use crate::{input::Input, renderer::RenderTrace};

#[derive(Default)]
pub(super) struct Diagnostics {
    pub(super) capture_render: bool,
    frame_debugger_visible: bool,
    input_visible: bool,
    pub(super) trace: Option<RenderTrace>,
    draw_limit: Option<usize>,
    input_blocked: bool,
    held: Vec<String>,
    events: std::collections::VecDeque<String>,
    gamepads: Vec<String>,
    capture_path: Option<PathBuf>,
}

impl Diagnostics {
    pub(super) fn begin_frame(&mut self) {
        self.capture_render = false;
        self.frame_debugger_visible = false;
        self.input_visible = false;
    }
}

impl Editor {
    pub fn render_diagnostics(&self) -> (bool, Option<usize>) {
        let diagnostics = &self.workspace.diagnostics;
        let limit = diagnostics
            .draw_limit
            .filter(|_| diagnostics.frame_debugger_visible);
        (diagnostics.capture_render, limit)
    }

    pub fn observe_render(&mut self, trace: RenderTrace) {
        self.workspace.diagnostics.trace = Some(trace);
    }

    pub fn take_frame_capture(&mut self) -> Option<PathBuf> {
        self.workspace.diagnostics.capture_path.take()
    }

    pub fn observe_input(&mut self, input: &Input, blocked: bool) {
        let diagnostics = &mut self.workspace.diagnostics;
        if diagnostics.input_visible {
            diagnostics.gamepads = (1..=4)
                .filter_map(|slot| {
                    input.gamepad(slot).map(|state| {
                        format!(
                            "Gamepad {slot}: left stick {:.2}, {:.2} · buttons {:04X}",
                            state.left_stick.x, state.left_stick.y, state.buttons
                        )
                    })
                })
                .collect();
            diagnostics.input_blocked = blocked;
            let mut held: Vec<_> = input.held_keys().map(|key| format!("{key:?}")).collect();
            held.sort_unstable();
            for key in input.pressed_keys() {
                diagnostics.events.push_back(format!("Pressed {key:?}"));
            }
            for released in diagnostics.held.iter().filter(|key| !held.contains(key)) {
                diagnostics.events.push_back(format!("Released {released}"));
            }
            diagnostics.held = held;
            while diagnostics.events.len() > 128 {
                diagnostics.events.pop_front();
            }
        } else {
            diagnostics.held.clear();
        }
    }

    pub(super) fn input_debugger(&mut self, ui: &mut egui::Ui) {
        let diagnostics = &mut self.workspace.diagnostics;
        diagnostics.input_visible = true;
        ui.label(if diagnostics.input_blocked {
            "Gameplay input blocked"
        } else {
            "Gameplay input active"
        });
        ui.label(format!("Held keys: {}", diagnostics.held.join(", ")));
        for gamepad in &diagnostics.gamepads {
            ui.label(gamepad);
        }
        if ui.button("Clear events").clicked() {
            diagnostics.events.clear();
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            for event in diagnostics.events.iter().rev() {
                ui.monospace(event);
            }
        });
    }

    pub(super) fn render_debugger(&mut self, ui: &mut egui::Ui, panel: Panel) {
        let captures = self
            .project_asset_root()
            .parent()
            .unwrap_or_else(|| self.project_asset_root())
            .join("Captures");
        let diagnostics = &mut self.workspace.diagnostics;
        diagnostics.capture_render = true;
        if panel == Panel::FrameDebugger {
            diagnostics.frame_debugger_visible = true;
        }
        let Some(trace) = &diagnostics.trace else {
            ui.label("Waiting for a rendered frame…");
            return;
        };
        egui::ScrollArea::vertical().show(ui, |ui| match panel {
            Panel::FrameDebugger => {
                if ui.button("Save GPU Frame to PNG").clicked() {
                    let timestamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis();
                    diagnostics.capture_path =
                        Some(captures.join(format!("frame-{timestamp}.png")));
                }
                let count = trace.batches.len();
                let mut enabled = diagnostics.draw_limit.is_some();
                if ui
                    .checkbox(&mut enabled, "Limit Scene draw calls")
                    .changed()
                {
                    diagnostics.draw_limit = enabled.then_some(count);
                }
                if let Some(limit) = &mut diagnostics.draw_limit {
                    ui.add(egui::Slider::new(limit, 0..=count).text("Draw calls"));
                }
                ui.label(format!(
                    "Scene submitted {} of {} draw calls",
                    trace.scene_draws, count
                ));
                for (i, batch) in trace.batches.iter().enumerate() {
                    let label = format!(
                        "{} · {} · vertices {}–{}",
                        i + 1,
                        batch.texture,
                        batch.vertices.start,
                        batch.vertices.end
                    );
                    if ui
                        .selectable_label(diagnostics.draw_limit == Some(i + 1), label)
                        .clicked()
                    {
                        diagnostics.draw_limit = Some(i + 1);
                    }
                }
            }
            Panel::RenderingDebugger => {
                ui.label(&trace.adapter);
                ui.monospace(&trace.surface_format);
                ui.label(format!(
                    "Scene target: {} × {}",
                    trace.scene_size[0], trace.scene_size[1]
                ));
                ui.label(format!(
                    "Scene draws: {}  |  Game draws: {}",
                    trace.scene_draws, trace.game_draws
                ));
                ui.label(format!("Frame vertex data: {} bytes", trace.vertex_bytes));
                ui.label(format!(
                    "Sprites and tiles outside the active views: {}",
                    trace.culled_sprites
                ));
            }
            Panel::RenderGraphViewer => {
                ui.label("Render passes submitted by the RustyFur2D renderer");
                if let Some([width, height]) = trace.preview_size {
                    ui.label(format!(
                        "Game geometry → Game color + depth ({width} × {height})"
                    ));
                }
                ui.label("Scene geometry → Scene color + depth");
                if trace.bloom_passes[0] {
                    ui.label("Scene color → Bloom → Scene color");
                }
                if trace.bloom_passes[1] {
                    ui.label("Game color → Bloom → Game color");
                }
                ui.label(if trace.preview_size.is_some() {
                    "Scene color + Game color → Editor UI → Swapchain"
                } else {
                    "Scene color → Editor UI → Swapchain"
                });
            }
            Panel::LightBatchingDebugger => {
                ui.label(format!(
                    "Point lights uploaded: {} / {}",
                    trace.point_lights,
                    crate::components::Light2D::MAX_POINTS
                ));
                ui.label(format!(
                    "Point lights over budget: {}",
                    trace.ignored_lights
                ));
                ui.label(format!(
                    "Ambient RGB: {:.2}, {:.2}, {:.2}",
                    trace.ambient[0], trace.ambient[1], trace.ambient[2]
                ));
                ui.label(format!(
                    "Shared lighting buffer used by {} Scene draws and {} Game draws",
                    trace.scene_draws, trace.game_draws
                ));
                if ui.button("Open Lighting 2D").clicked() {
                    self.workspace.pending_panels.push(Panel::Lighting2D);
                }
            }
            _ => unreachable!(),
        });
    }

    pub(super) fn test_runner(&mut self, ui: &mut egui::Ui) {
        let busy = self.workspace.commands.validation.is_some();
        let manifest = self
            .project_asset_root()
            .parent()
            .map(|dir| dir.join("Cargo.toml"))
            .filter(|file| file.is_file());
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!busy, egui::Button::new("Run Project Checks"))
                .clicked()
            {
                self.validate_project();
            }
            if let Some(manifest) = manifest {
                if ui
                    .add_enabled(!busy, egui::Button::new("Run Cargo Tests"))
                    .clicked()
                {
                    self.workspace.commands.test_report = None;
                    self.workspace.commands.validation = Some(std::thread::spawn(move || {
                        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
                        let output = std::process::Command::new(cargo)
                            .current_dir(manifest.parent().expect("Cargo project directory"))
                            .args(["test", "--offline"])
                            .output()?;
                        let stdout = String::from_utf8_lossy(&output.stdout);
                        let stderr = String::from_utf8_lossy(&output.stderr);
                        let result = format!("{stdout}{stderr}");
                        anyhow::ensure!(output.status.success(), "{result}");
                        Ok(result)
                    }));
                }
            }
        });
        if busy {
            ui.spinner();
        } else if let Some((passed, report)) = &self.workspace.commands.test_report {
            ui.strong(if *passed { "Passed" } else { "Failed" });
            egui::ScrollArea::both().show(ui, |ui| {
                ui.monospace(report);
            });
        }
    }
}
