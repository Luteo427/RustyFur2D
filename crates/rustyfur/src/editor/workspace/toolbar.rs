use super::*;

impl Editor {
    pub(super) fn transport_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("main_transport")
            .exact_height(34.0)
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let width = ui.available_width();
                    ui.strong("RustyFur2D");
                    ui.add_space((width * 0.5 - 150.0).max(0.0));
                    if ui
                        .selectable_label(
                            self.workspace.playing,
                            if self.workspace.playing {
                                "■ Stop"
                            } else {
                                "▶ Play"
                            },
                        )
                        .clicked()
                    {
                        self.toggle_play();
                    }
                    if ui
                        .add_enabled(
                            self.workspace.playing,
                            egui::Button::new("Ⅱ Pause")
                                .selected(self.paused && self.workspace.playing),
                        )
                        .clicked()
                    {
                        self.paused = !self.paused;
                    }
                    if ui
                        .add_enabled(
                            self.workspace.playing && self.paused,
                            egui::Button::new("Step ›"),
                        )
                        .clicked()
                    {
                        self.workspace.step = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            self.document
                                .path()
                                .file_stem()
                                .unwrap_or_default()
                                .to_string_lossy(),
                        );
                    });
                });
            });
    }
}
