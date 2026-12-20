use super::*;
use anyhow::{ensure, Context};
use std::{fs, io::Write};

const UTF8_BOM: &str = "\u{feff}";

struct TextDocument {
    path: PathBuf,
    text: String,
    original: String,
    saved: String,
    crlf: bool,
}

impl TextDocument {
    fn load(path: &Path) -> Result<Self> {
        let original = fs::read_to_string(path)
            .with_context(|| format!("Reading UTF-8 file {}", path.display()))?;
        let body = original.strip_prefix(UTF8_BOM).unwrap_or(&original);
        let normalized = body.replace("\r\n", "\n");
        let crlf = body.contains("\r\n")
            && body.bytes().filter(|&b| b == b'\r').count()
                == body.bytes().filter(|&b| b == b'\n').count();
        Ok(Self {
            path: path.to_owned(),
            text: normalized.clone(),
            original,
            saved: normalized,
            crlf,
        })
    }

    fn dirty(&self) -> bool {
        self.text != self.saved
    }

    fn save(&mut self) -> Result<()> {
        if !self.dirty() {
            return Ok(());
        }
        let current = fs::read_to_string(&self.path)
            .with_context(|| format!("Reading {}", self.path.display()))?;
        ensure!(
            current == self.original,
            "File changed on disk. Copy your edits before reopening it: {}",
            self.path.display()
        );
        let parent = self.path.parent().context("Missing parent directory")?;
        let mut file = tempfile::NamedTempFile::new_in(parent)?;
        let body = if self.crlf {
            self.text.replace("\n", "\r\n")
        } else {
            self.text.clone()
        };
        let mut output = String::new();
        if self.original.starts_with(UTF8_BOM) {
            output.push_str(UTF8_BOM);
        }
        output.push_str(&body);
        file.write_all(output.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(&self.path)?;
        self.original = output;
        self.saved.clone_from(&self.text);
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct ScriptEditor {
    documents: Vec<TextDocument>,
    active: usize,
    close_document: Option<usize>,
    focus: bool,
    target_line: Option<u32>,
}

impl ScriptEditor {
    fn remove(&mut self, index: usize) {
        self.documents.remove(index);
        self.active = self
            .active
            .saturating_sub(usize::from(index < self.active))
            .min(self.documents.len().saturating_sub(1));
    }

    fn editor_id(&self) -> Option<egui::Id> {
        self.documents
            .get(self.active)
            .map(|doc| egui::Id::new(("text_editor", &doc.path)))
    }
}

impl Editor {
    pub(super) fn open_script(&mut self, path: &Path) -> Result<()> {
        let path = path.canonicalize()?;
        let scripts = &mut self.workspace.scripts;
        scripts.active = match scripts.documents.iter().position(|doc| doc.path == path) {
            Some(index) => index,
            None => {
                scripts.documents.push(TextDocument::load(&path)?);
                scripts.documents.len() - 1
            }
        };
        scripts.focus = true;
        scripts.target_line = None;
        self.show_panel(Panel::Scripts);
        Ok(())
    }

    pub(super) fn open_script_at(&mut self, path: &Path, line: u32) -> Result<()> {
        self.open_script(path)?;
        self.workspace.scripts.target_line = Some(line.max(1));
        Ok(())
    }

    pub(super) fn script_prompt_open(&self) -> bool {
        self.workspace.scripts.close_document.is_some()
    }

    pub(super) fn script_has_focus(&self, ctx: &egui::Context) -> bool {
        self.workspace
            .scripts
            .editor_id()
            .is_some_and(|id| ctx.memory(|m| m.has_focus(id)))
    }

    pub(crate) fn has_unsaved_scripts(&self) -> bool {
        self.workspace
            .scripts
            .documents
            .iter()
            .any(TextDocument::dirty)
    }

    pub(crate) fn save_open_scripts(&mut self) -> Result<()> {
        for doc in &mut self.workspace.scripts.documents {
            doc.save()?;
        }
        Ok(())
    }

    pub(super) fn script_panel(&mut self, ui: &mut egui::Ui) {
        let scripts = &mut self.workspace.scripts;
        if scripts.documents.is_empty() {
            ui.label("Open a script or text file from Project.");
            return;
        }
        egui::ScrollArea::horizontal()
            .id_salt("open_text_files")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (index, doc) in scripts.documents.iter().enumerate() {
                        let name = doc.path.file_name().unwrap_or_default().to_string_lossy();
                        let marker = if doc.dirty() { " *" } else { "" };
                        if ui
                            .selectable_label(scripts.active == index, format!("{name}{marker}"))
                            .on_hover_text(doc.path.display().to_string())
                            .clicked()
                        {
                            scripts.active = index;
                            scripts.focus = true;
                        }
                    }
                });
            });
        ui.separator();
        let id = scripts.editor_id().expect("A document is open");
        let doc = &mut scripts.documents[scripts.active];
        let mut save = false;
        let mut close = false;
        ui.horizontal(|ui| {
            save = ui
                .add_enabled(doc.dirty(), egui::Button::new("Save"))
                .on_hover_text("Ctrl+S")
                .clicked();
            close = ui.button("Close file").clicked();
        });
        let rust = crate::scripting::is_script_source(&doc.path);
        let font = egui::FontId::monospace(14.);
        let mut layouter = |ui: &egui::Ui, text: &str, _| {
            let job = syntax_job(text, &font, ui.visuals().text_color(), rust);
            ui.fonts(|fonts| fonts.layout_job(job))
        };
        let numbers = (1..=doc.text.bytes().filter(|&b| b == b'\n').count() + 1)
            .map(|line| line.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        let focus = std::mem::take(&mut scripts.focus);
        let target_line = scripts.target_line.take().map(|line| {
            doc.text
                .split_inclusive('\n')
                .take(line.saturating_sub(1) as usize)
                .map(|text| text.chars().count())
                .sum::<usize>()
        });
        egui::ScrollArea::both()
            .id_salt(("source_scroll", id))
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.horizontal_top(|ui| {
                    ui.add(
                        egui::Label::new(egui::RichText::new(numbers).font(font.clone()).weak())
                            .wrap_mode(egui::TextWrapMode::Extend),
                    );
                    let mut output = egui::TextEdit::multiline(&mut doc.text)
                        .id(id)
                        .code_editor()
                        .font(font.clone())
                        .margin(egui::Margin::ZERO)
                        .desired_width(ui.available_width())
                        .layouter(&mut layouter)
                        .show(ui);
                    let edit = &output.response;
                    if let Some(index) = target_line {
                        let cursor = egui::text::CCursor::new(index);
                        output
                            .state
                            .cursor
                            .set_char_range(Some(egui::text::CCursorRange::one(cursor)));
                        output.state.store(ui.ctx(), id);
                        let target = output
                            .galley
                            .pos_from_ccursor(cursor)
                            .translate(output.galley_pos.to_vec2());
                        ui.scroll_to_rect(target, Some(egui::Align::Center));
                    }
                    if focus {
                        edit.request_focus();
                    }
                    if edit.has_focus()
                        && ui.input_mut(|input| {
                            input.consume_key(egui::Modifiers::CTRL, egui::Key::S)
                        })
                    {
                        save = true;
                    }
                });
            });
        if close {
            if doc.dirty() {
                scripts.close_document = Some(scripts.active);
            } else {
                scripts.remove(scripts.active);
            }
        }
        if save {
            let result = scripts
                .documents
                .get_mut(scripts.active)
                .map(TextDocument::save);
            if let Some(result) = result {
                self.report(result, "Text file saved");
            }
        }
    }

    pub(super) fn script_close_prompt(&mut self, ctx: &egui::Context) {
        let scripts = &mut self.workspace.scripts;
        let Some(index) = scripts.close_document else {
            return;
        };
        let mut result = None;
        egui::Modal::new("unsaved_text_file".into()).show(ctx, |ui| {
            ui.heading("Save changes to this file?");
            ui.label(scripts.documents[index].path.display().to_string());
            ui.horizontal(|ui| {
                if ui.button("Save and close").clicked() {
                    let saved = scripts.documents[index].save();
                    if saved.is_ok() {
                        scripts.remove(index);
                        scripts.close_document = None;
                    }
                    result = Some(saved);
                }
                if ui.button("Discard changes").clicked() {
                    scripts.remove(index);
                    scripts.close_document = None;
                }
                if ui.button("Cancel").clicked() {
                    scripts.close_document = None;
                }
            });
            if self.failed {
                ui.colored_label(Color32::LIGHT_RED, &self.status);
            }
        });
        if let Some(result) = result {
            self.report(result, "Text file saved");
        }
    }
}

fn syntax_job(
    text: &str,
    font: &egui::FontId,
    normal: Color32,
    rust: bool,
) -> egui::text::LayoutJob {
    use rustc_lexer::TokenKind;
    let mut job = egui::text::LayoutJob::default();
    let format = |color| egui::TextFormat {
        font_id: font.clone(),
        color,
        ..Default::default()
    };
    if !rust {
        job.append(text, 0., format(normal));
        return job;
    }
    let mut offset = 0;
    for token in rustc_lexer::tokenize(text) {
        let piece = &text[offset..offset + token.len];
        offset += token.len;
        let color = match token.kind {
            TokenKind::LineComment | TokenKind::BlockComment { .. } => {
                Color32::from_rgb(138, 160, 129)
            }
            TokenKind::Literal { .. } => Color32::from_rgb(228, 175, 125),
            TokenKind::Lifetime { .. } => Color32::from_rgb(138, 192, 231),
            TokenKind::Ident
                if matches!(
                    piece,
                    "as" | "async"
                        | "await"
                        | "break"
                        | "const"
                        | "continue"
                        | "crate"
                        | "dyn"
                        | "else"
                        | "enum"
                        | "extern"
                        | "false"
                        | "fn"
                        | "for"
                        | "if"
                        | "impl"
                        | "in"
                        | "let"
                        | "loop"
                        | "match"
                        | "mod"
                        | "move"
                        | "mut"
                        | "pub"
                        | "ref"
                        | "return"
                        | "self"
                        | "Self"
                        | "static"
                        | "struct"
                        | "super"
                        | "trait"
                        | "true"
                        | "type"
                        | "unsafe"
                        | "use"
                        | "where"
                        | "while"
                ) =>
            {
                Color32::from_rgb(187, 162, 242)
            }
            _ => normal,
        };
        job.append(piece, 0., format(color));
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_preserves_bom_and_crlf_and_detects_external_changes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("test.rs");
        fs::write(&path, format!("{UTF8_BOM}fn main() {{}}\r\n"))?;
        let mut doc = TextDocument::load(&path)?;
        assert!(!doc.dirty());
        doc.text.push_str("// edited\n");
        doc.save()?;
        assert_eq!(
            fs::read_to_string(&path)?,
            format!("{UTF8_BOM}fn main() {{}}\r\n// edited\r\n")
        );
        fs::write(&path, "// external")?;
        doc.text.push_str("// local\n");
        assert!(doc.save().is_err());
        assert!(doc.dirty());
        assert_eq!(fs::read_to_string(&path)?, "// external");
        Ok(())
    }
}
