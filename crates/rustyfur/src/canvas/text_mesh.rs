use super::CanvasText2D;
use egui::{text::LayoutJob, Color32, FontId, Galley, Mesh, TextFormat};
use std::sync::Arc;
#[path = "atlas_metrics.rs"]
mod atlas_metrics;
pub use atlas_metrics::{CanvasFontMetrics2D, CanvasGlyphMetrics2D};

/// Layout and geometry for a single label. Vertices use local canvas units.
/// UVs are normalized against the current egui font atlas at mesh extraction.
#[derive(Default)]
pub struct CanvasTextMesh2D {
    input: Option<(CanvasText2D, f32)>,
    parsed: LayoutJob,
    parsed_width: f32,
    metrics_version: u64,
    line_boxes: Vec<LineBox>,
    families: Vec<egui::FontFamily>,
    galley: Option<Arc<Galley>>,
}

fn scale_or_one(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0. {
        scale
    } else {
        1.
    }
}
impl CanvasTextMesh2D {
    /// Returns false when an inactive label keeps its previous geometry.
    /// A forced reparse discards parsed sections even if the source is unchanged.
    pub fn force_mesh_update(
        &mut self,
        ctx: &egui::Context,
        label: &CanvasText2D,
        width: f32,
        scale: f32,
        active: bool,
        ignore_active_state: bool,
        force_text_reparsing: bool,
    ) -> bool {
        if !active && !ignore_active_state {
            return false;
        }
        let scale = scale_or_one(scale);
        let families = available_families(ctx, &label.text);
        let metrics_version = CanvasFontMetrics2D::version(ctx);
        if force_text_reparsing
            || metrics_version != self.metrics_version
            || self.families != families
            || (self.parsed_width != width && label.text.contains('%'))
            || self
                .input
                .as_ref()
                .is_none_or(|(old, s)| old != label || *s != scale)
        {
            (self.parsed, self.line_boxes) =
                parse_layout(label, &label.text, scale, &families, Some(ctx), width);
            self.parsed_width = width;
            self.metrics_version = metrics_version;
            self.families = families;
            self.input = Some((label.clone(), scale));
        }
        self.parsed.wrap.max_width = width.max(0.) * scale;
        self.galley = Some(layout(ctx, self.parsed.clone(), &self.line_boxes));
        true
    }
    pub fn galley(&self) -> Option<&Arc<Galley>> {
        self.galley.as_ref()
    }
    pub fn mesh(&self, ctx: &egui::Context) -> Option<Mesh> {
        let mut mesh = Mesh::default();
        let scale = self.input.as_ref()?.1;
        let [w, h] = ctx.fonts(|fonts| fonts.font_image_size());
        for row in &self.galley.as_ref()?.rows {
            let source = &row.visuals.mesh;
            let base = mesh.vertices.len() as u32;
            mesh.indices.extend(source.indices.iter().map(|i| base + i));
            mesh.vertices
                .extend(source.vertices.iter().copied().map(|mut v| {
                    v.pos = (v.pos.to_vec2() / scale).to_pos2();
                    v.uv.x /= w as f32;
                    v.uv.y /= h as f32;
                    v
                }));
        }
        Some(mesh)
    }
}
pub(super) fn measure(
    label: &CanvasText2D,
    ctx: &egui::Context,
    text: Option<&str>,
    width: f32,
    scale: f32,
) -> glam::Vec2 {
    measure_in_rect(label, ctx, text, width, width, scale)
}

impl CanvasText2D {
    /// Resolve percentages against the label rectangle independently of an
    /// optional width constraint. A proposed string without a constraint
    /// measures its natural size. The current label wraps at the rectangle.
    pub fn preferred_size_in_rect(
        &self,
        ctx: &egui::Context,
        text: Option<&str>,
        rect_width: f32,
        available: Option<glam::Vec2>,
        scale: f32,
    ) -> glam::Vec2 {
        let width = available.map_or(
            if text.is_some() {
                f32::INFINITY
            } else {
                rect_width
            },
            |s| s.x,
        );
        measure_in_rect(self, ctx, text, width, rect_width, scale)
    }
}

fn measure_in_rect(
    label: &CanvasText2D,
    ctx: &egui::Context,
    text: Option<&str>,
    width: f32,
    rect_width: f32,
    scale: f32,
) -> glam::Vec2 {
    let scale = scale_or_one(scale);
    let source = text.unwrap_or(&label.text);
    if source.is_empty() {
        return glam::Vec2::ZERO;
    }
    let expanded = CanvasFontMetrics2D::expand(ctx, source);
    let source = expanded.as_ref();
    let (mut job, line_boxes) = parse_layout(
        label,
        source,
        scale,
        &available_families(ctx, source),
        Some(ctx),
        rect_width,
    );
    // TMP measures the current label's width without wrapping, even when
    // the height uses a finite container. Proposed strings wrap on both axes.
    let unwrapped = text.is_none() || !width.is_finite();
    if let Some(size) = atlas_metrics::preferred(
        ctx,
        &job,
        &line_boxes,
        width.max(0.) * scale,
        unwrapped,
        label.font_size * scale,
    ) {
        return (size / scale * 100. + glam::Vec2::ONE).floor() / 100.;
    }
    let natural = (unwrapped
        && (width.is_finite() || line_boxes.iter().any(|b| b.width.is_some())))
    .then(|| {
        let mut natural_boxes = line_boxes.clone();
        for area in &mut natural_boxes {
            area.width = None;
        }
        layout(ctx, job.clone(), &natural_boxes).size().x
    });
    job.wrap.max_width = width.max(0.) * scale;
    let size = layout(ctx, job, &line_boxes).size();
    let units = glam::Vec2::new(natural.unwrap_or(size.x), size.y) / scale;
    (units * 100. + glam::Vec2::ONE).floor() / 100.
}

#[derive(Clone, Copy, Default)]
enum LetterCase {
    #[default]
    Original,
    Upper,
    Lower,
    SmallCaps,
}
fn append_run(
    job: &mut LayoutJob,
    source: &str,
    style: &TextFormat,
    case: LetterCase,
    pending: &mut f32,
) {
    let leading = std::mem::take(pending);
    match case {
        LetterCase::Original => job.append(source, leading, style.clone()),
        LetterCase::Upper => job.append(&source.to_uppercase(), leading, style.clone()),
        LetterCase::Lower => job.append(&source.to_lowercase(), leading, style.clone()),
        LetterCase::SmallCaps => {
            let mut first = 0;
            let mut space = leading;
            let mut lower = source.chars().next().is_some_and(char::is_lowercase);
            for (end, ch) in source
                .char_indices()
                .chain(std::iter::once((source.len(), '\0')))
            {
                if end != source.len() && lower == ch.is_lowercase() {
                    continue;
                }
                let mut format = style.clone();
                if lower {
                    format.font_id.size *= 0.8;
                }
                job.append(&source[first..end].to_uppercase(), space, format);
                first = end;
                lower = ch.is_lowercase();
                space = 0.;
            }
        }
    }
}

fn distance(value: &str, style: &TextFormat, scale: f32) -> Option<f32> {
    let (number, factor) = if let Some(em) = value.strip_suffix("em") {
        (em, style.font_id.size)
    } else {
        (value.strip_suffix("px").unwrap_or(value), scale)
    };
    let result = number.parse::<f32>().ok()? * factor;
    result.is_finite().then_some(result)
}

fn available_families(ctx: &egui::Context, text: &str) -> Vec<egui::FontFamily> {
    if text.contains('<') {
        ctx.fonts(|f| f.families())
    } else {
        Vec::new()
    }
}

#[derive(Clone, Copy)]
struct Face<'a> {
    name: &'a str,
    weight: u16,
}

impl Face<'_> {
    fn resolve(self, families: &[egui::FontFamily]) -> egui::FontFamily {
        use egui::FontFamily;
        let lookup = |key: &str| {
            families
                .iter()
                .find(|f| matches!(f,FontFamily::Name(name) if name.eq_ignore_ascii_case(key)))
                .cloned()
        };
        if self.weight != 400 {
            if let Some(face) = lookup(&format!("{} {}", self.name, self.weight)) {
                return face;
            }
            if self.weight == 700 {
                if let Some(face) = lookup(&format!("{} Bold", self.name)) {
                    return face;
                }
            }
        }
        if self.name.eq_ignore_ascii_case("monospace") {
            FontFamily::Monospace
        } else if self.name.eq_ignore_ascii_case("default")
            || self.name.eq_ignore_ascii_case("proportional")
        {
            FontFamily::Proportional
        } else {
            lookup(self.name).unwrap_or(FontFamily::Proportional)
        }
    }
}

#[cfg(test)]
fn parse(label: &CanvasText2D, text: &str, scale: f32) -> LayoutJob {
    parse_with_fonts(label, text, scale, &[])
}
/// Horizontal layout directives apply at section boundaries. Resolve them
/// after case conversion, when each glyph and its actual font are known.
#[derive(Clone, Copy)]
enum Flow {
    Offset(f32),
    Scale(f32),
    CapSize(f32),
    Width(Option<f32>),
    Margins(Option<f32>, Option<f32>),
    Position(f32),
    Indent(f32),
    PopIndent,
    LineIndent(f32),
    Cell(f32),
    NoBreak(bool),
}

#[derive(Default, Copy, Clone, PartialEq)]
struct LineBox {
    offset: f32,
    extra_scale: f32,
    cap_size: f32,
    indent: f32,
    left: f32,
    right: f32,
    width: Option<f32>,
}

// egui treats leading_space as a first-line offset. TMP carries <indent>
// across soft wraps, whereas <line-indent> only applies to explicit lines.
// Lay out each stretch of rows at its available width and retain the original
// text and section indices for selection, links and mesh extraction.
fn layout(ctx: &egui::Context, job: LayoutJob, line_boxes: &[LineBox]) -> Arc<Galley> {
    if !line_boxes.iter().any(|&v| v != LineBox::default()) || job.text.is_empty() {
        return ctx.fonts(|fonts| fonts.layout_job(job));
    }
    let mut result = None::<Galley>;
    let mut offset = 0;
    let mut explicit = true;
    loop {
        let first = job.sections.partition_point(|s| s.byte_range.end <= offset);
        if first >= job.sections.len() {
            break;
        }
        let bounds = line_boxes[first];
        let left = bounds.indent;
        let mut piece = LayoutJob::default();
        piece.wrap.max_width = ((job.wrap.max_width - bounds.left - bounds.right)
            .min(bounds.width.unwrap_or(f32::INFINITY))
            - left)
            .max(0.);
        for (i, s) in job.sections.iter().enumerate().skip(first) {
            let start = s.byte_range.start.max(offset);
            let space = if i != first {
                s.leading_space
            } else if explicit {
                s.leading_space - left
            } else {
                0.
            };
            let run = &job.text[start..s.byte_range.end];
            piece.append(run, space, s.format.clone());
            // apply_flow stores each newline in a section of its own.
            // Start the following paragraph afresh to apply its leading space once.
            if run.ends_with('\n') {
                break;
            }
        }
        let part = ctx.fonts(|fonts| fonts.layout_job(piece));
        let out = result.get_or_insert_with(|| Galley {
            job: Arc::new(job.clone()),
            rows: vec![],
            rect: egui::Rect::ZERO,
            mesh_bounds: egui::Rect::NOTHING,
            num_vertices: 0,
            num_indices: 0,
            pixels_per_point: part.pixels_per_point,
            elided: false,
        });
        let top = out.rect.bottom();
        let delta = egui::vec2(left + bounds.left, top);
        let begin = offset;
        for original in &part.rows {
            if offset - begin == part.job.text.len() && offset < job.text.len() {
                break;
            }
            let section = first
                + original
                    .glyphs
                    .first()
                    .map_or(original.section_index_at_start, |g| g.section_index)
                    as usize;
            if offset > begin && !original.glyphs.is_empty() && line_boxes[section] != bounds {
                break;
            }
            let mut row = original.clone();
            row.section_index_at_start = section as u32;
            row.rect = row.rect.translate(delta);
            for g in &mut row.glyphs {
                offset += g.chr.len_utf8();
                g.pos += delta;
                g.section_index += first as u32;
            }
            explicit = row.ends_with_newline;
            offset += usize::from(explicit);
            row.visuals.mesh.translate(delta);
            row.visuals.mesh_bounds = row.visuals.mesh_bounds.translate(delta);
            out.mesh_bounds = out.mesh_bounds.union(row.visuals.mesh_bounds);
            let mut occupied = row.rect;
            occupied.max.x += bounds.right;
            out.rect = out.rect.union(occupied);
            out.num_vertices += row.visuals.mesh.vertices.len();
            out.num_indices += row.visuals.mesh.indices.len();
            out.rows.push(row);
        }
        if offset == begin || offset >= job.text.len() {
            break;
        }
    }
    result
        .map(Arc::new)
        .unwrap_or_else(|| ctx.fonts(|fonts| fonts.layout_job(job)))
}
fn apply_flow(
    job: &mut LayoutJob,
    events: Vec<(usize, Flow)>,
    ctx: &egui::Context,
) -> Vec<LineBox> {
    let mut line_boxes = vec![];
    if events.is_empty() {
        return line_boxes;
    }
    let mut events = events.into_iter().peekable();
    let mut indent = vec![0.];
    let mut bounds = LineBox::default();
    let mut line_indent = 0.;
    let mut cell = 0.;
    let mut no_break = false;
    let mut x = 0.;
    let mut pending = 0.;
    let old = std::mem::take(job);
    for (i, section) in old.sections.into_iter().enumerate() {
        while let Some(&(_, event)) = events.peek().filter(|(index, _)| *index == i) {
            events.next();
            match event {
                Flow::Offset(v) => bounds.offset = v,
                Flow::Scale(v) => bounds.extra_scale = v - 1.,
                Flow::CapSize(px) => bounds.cap_size = px,
                Flow::Width(width) => bounds.width = width,
                Flow::Margins(l, r) => {
                    if let Some(px) = l {
                        bounds.left = px;
                    }
                    if let Some(px) = r {
                        bounds.right = px;
                    }
                }
                Flow::Position(pos) => pending = pos - x,
                Flow::Indent(pos) => {
                    indent.push(pos);
                    pending = pos - x;
                }
                Flow::PopIndent => {
                    if indent.len() > 1 {
                        indent.pop();
                    }
                }
                Flow::LineIndent(delta) => {
                    line_indent = delta;
                    pending += delta;
                }
                Flow::Cell(width) => cell = width,
                Flow::NoBreak(on) => no_break = on,
            }
        }
        let fmt = section.format;
        pending += section.leading_space;
        let text = &old.text[section.byte_range];
        for run in text.split_inclusive('\n') {
            let chars = run.strip_suffix('\n').unwrap_or(run);
            let value = if no_break && chars.contains(' ') {
                std::borrow::Cow::Owned(chars.replace(' ', "\u{a0}"))
            } else {
                std::borrow::Cow::Borrowed(chars)
            };
            if cell > 0. {
                let metrics = CanvasFontMetrics2D::get(ctx, &fmt.font_id.family);
                for ch in value.chars() {
                    let (advance, center) = metrics
                        .as_ref()
                        .and_then(|face| face.advance(ch, fmt.font_id.size))
                        .unwrap_or_else(|| {
                            let width = ctx.fonts(|f| f.glyph_width(&fmt.font_id, ch));
                            (width, width * 0.5)
                        });
                    let pad = cell * 0.5 - center;
                    job.append(ch.encode_utf8(&mut [0; 4]), pending + pad, fmt.clone());
                    x += pending + pad + advance;
                    pending = cell - pad - advance;
                }
            } else if !value.is_empty() {
                job.append(&value, pending, fmt.clone());
                // Measure the styled run once rather than re-laying out the entire prefix.
                if events.peek().is_some() {
                    let mut run_job = LayoutJob::default();
                    run_job.append(&value, 0., fmt.clone());
                    let advance =
                        CanvasFontMetrics2D::get(ctx, &fmt.font_id.family).and_then(|face| {
                            value.chars().try_fold(0f32, |x, ch| {
                                Some(
                                    x + face.advance(ch, fmt.font_id.size)?.0
                                        + fmt.extra_letter_spacing,
                                )
                            })
                        });
                    x += pending
                        + advance.unwrap_or_else(|| ctx.fonts(|f| f.layout_job(run_job).size().x));
                }
                pending = 0.;
            }
            if run.ends_with('\n') {
                job.append("\n", 0., fmt.clone());
                pending = indent.last().copied().unwrap_or_default() + line_indent;
                x = 0.;
            }
        }
        bounds.indent = *indent.last().unwrap();
        line_boxes.resize(job.sections.len(), bounds);
    }
    line_boxes
}

#[cfg(test)]
fn parse_with_fonts(
    label: &CanvasText2D,
    text: &str,
    scale: f32,
    families: &[egui::FontFamily],
) -> LayoutJob {
    parse_layout(label, text, scale, families, None, f32::INFINITY).0
}
fn parse_layout(
    label: &CanvasText2D,
    text: &str,
    scale: f32,
    families: &[egui::FontFamily],
    ctx: Option<&egui::Context>,
    width: f32,
) -> (LayoutJob, Vec<LineBox>) {
    let mut events = vec![];
    let mut job = LayoutJob::default();
    let [r, g, b, a] = label.color.map(|x| (255. * x).round() as u8);
    let mut style = TextFormat {
        color: Color32::from_rgba_unmultiplied(r, g, b, a),
        font_id: FontId::proportional(label.font_size * scale),
        valign: egui::Align::Center,
        ..Default::default()
    };
    let mut face = Face {
        name: "Default",
        weight: 400,
    };
    let mut stack: Vec<(&str, TextFormat, LetterCase, Face)> = Vec::new();
    let mut case = LetterCase::Original;
    let mut pending = 0.;
    let mut rest = text;
    let mut region_width = None::<f32>;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>').map(|i| i + open) else {
            break;
        };
        let raw = &rest[open + 1..close];
        let (tag, value) = raw.split_once('=').unwrap_or((raw, ""));
        let tag = tag.to_ascii_lowercase();
        let value = value.trim_matches('"');
        if open > 0 {
            append_run(&mut job, &rest[..open], &style, case, &mut pending);
        }
        let mut next = style.clone();
        let mut next_case = case;
        let mut next_face = face;
        let mut push = None;
        match tag.as_str() {
            "br" | "br/" => job.append("\n", 0., style.clone()),
            "noparse" => {
                let tail = &rest[close + 1..];
                let end = tail.find("</noparse>").unwrap_or(tail.len());
                job.append(&tail[..end], 0., style.clone());
                rest = tail.get(end + 10..).unwrap_or("");
                continue;
            }
            "uppercase" | "allcaps" | "lowercase" | "smallcaps" => {
                let (key, mode) = match tag.as_str() {
                    "lowercase" => ("lowercase", LetterCase::Lower),
                    "smallcaps" => ("smallcaps", LetterCase::SmallCaps),
                    "allcaps" => ("allcaps", LetterCase::Upper),
                    _ => ("uppercase", LetterCase::Upper),
                };
                push = Some(key);
                next_case = mode;
            }
            "space" | "cspace" => {
                if let Some(px) = distance(value, &style, scale) {
                    if tag == "space" {
                        pending += px;
                    } else {
                        next.extra_letter_spacing = px;
                        push = Some("cspace");
                    }
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "alpha" => {
                if let Some(alpha) = value
                    .strip_prefix('#')
                    .filter(|s| s.len() == 2)
                    .and_then(|s| u8::from_str_radix(s, 16).ok())
                {
                    let [r, g, b, _] = style.color.to_srgba_unmultiplied();
                    next.color = Color32::from_rgba_unmultiplied(r, g, b, alpha);
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "mark" => {
                if let Some(color) = parse_color(value) {
                    next.background = color;
                    push = Some("mark");
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "rotate" if value.parse::<f32>().is_ok_and(f32::is_finite) => {}
            "align" if matches!(value, "center" | "left" | "right" | "justified" | "flush") => {}
            "action" | "a href" if !value.is_empty() => {}
            "/rotate" | "/align" | "/action" | "/a" | "page" => {}
            "voffset" => {
                if let Some(px) = distance(value, &style, scale) {
                    events.push((job.sections.len(), Flow::Offset(px)));
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "/voffset" => events.push((job.sections.len(), Flow::Offset(0.))),
            "scale" => {
                if let Some(v) = value.parse::<f32>().ok().filter(|v| v.is_finite()) {
                    events.push((job.sections.len(), Flow::Scale(v)));
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "/scale" => events.push((job.sections.len(), Flow::Scale(1.))),
            "link" if !value.is_empty() => push = Some("link"),
            "shy" => append_run(&mut job, "\u{ad}", &style, case, &mut pending),
            "zwj" => append_run(&mut job, "\u{200d}", &style, case, &mut pending),
            "cr" => append_run(&mut job, "\r", &style, case, &mut pending),
            "nobr" | "/nobr" => events.push((job.sections.len(), Flow::NoBreak(tag == "nobr"))),
            "width" | "margin" | "margin-left" | "margin-right" | "margin left"
            | "margin right" => {
                let read = |v: &str| {
                    let v = v.trim_matches('"');
                    let pixels = if let Some(percent) = v.strip_suffix('%') {
                        let space = if width.is_finite() { width * scale } else { 0. };
                        let base = if tag == "width" {
                            space
                        } else {
                            space - region_width.unwrap_or(0.)
                        };
                        percent.parse::<f32>().ok()? * base / 100.
                    } else {
                        if tag == "width" && v.ends_with("em") {
                            return None;
                        }
                        distance(v, &style, scale)?
                    };
                    pixels.is_finite().then_some(pixels.max(0.))
                };
                let flow = match tag.as_str() {
                    "width" => read(value).map(|w| Flow::Width(Some(w))),
                    "margin" => read(value).map(|w| Flow::Margins(Some(w), Some(w))),
                    "margin-left" => read(value).map(|w| Flow::Margins(Some(w), None)),
                    "margin-right" => read(value).map(|w| Flow::Margins(None, Some(w))),
                    _ => {
                        let (mut l, mut r) = (None, None);
                        let valid = raw.split_whitespace().skip(1).all(|attr| {
                            let Some((name, v)) = attr.split_once('=') else {
                                return false;
                            };
                            let Some(px) = read(v) else {
                                return false;
                            };
                            if name.eq_ignore_ascii_case("left") {
                                l = Some(px);
                            } else if name.eq_ignore_ascii_case("right") {
                                r = Some(px);
                            } else {
                                return false;
                            }
                            true
                        });
                        valid.then_some(Flow::Margins(l, r))
                    }
                };
                if let Some(event) = flow {
                    if let Flow::Width(w) = event {
                        region_width = w;
                    }
                    events.push((job.sections.len(), event));
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "/margin" => events.push((job.sections.len(), Flow::Margins(Some(0.), Some(0.)))),
            "/width" => {
                region_width = None;
                events.push((job.sections.len(), Flow::Width(None)));
            }
            "pos" | "indent" | "line-indent" | "mspace" => {
                let pixels =
                    if let Some(percent) = value.strip_suffix('%').filter(|_| tag != "mspace") {
                        percent.parse::<f32>().ok().map(|p| {
                            if width.is_finite() {
                                p * width * scale / 100.
                            } else {
                                0.
                            }
                        })
                    } else {
                        distance(value, &style, scale)
                    };
                if let Some(px) = pixels.filter(|x| x.is_finite()) {
                    let effect = match tag.as_str() {
                        "pos" => Flow::Position(px),
                        "indent" => Flow::Indent(px),
                        "line-indent" => Flow::LineIndent(px),
                        _ => Flow::Cell(px),
                    };
                    events.push((job.sections.len(), effect));
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "/pos" => {}
            "/indent" => events.push((job.sections.len(), Flow::PopIndent)),
            "/line-indent" => events.push((job.sections.len(), Flow::LineIndent(0.))),
            "/mspace" => events.push((job.sections.len(), Flow::Cell(0.))),
            "nbsp" => append_run(&mut job, "\u{a0}", &style, case, &mut pending),
            "zwsp" => append_run(&mut job, "\u{200b}", &style, case, &mut pending),
            "font" if !value.is_empty() => {
                next_face.name = value;
                next.font_id.family = next_face.resolve(families);
                push = Some("font");
            }
            "b" | "font-weight" => {
                let weight = if tag == "b" {
                    Some(700)
                } else {
                    value
                        .parse::<u16>()
                        .ok()
                        .filter(|w| (100..=900).contains(w) && w % 100 == 0)
                };
                if let Some(weight) = weight {
                    next_face.weight = weight;
                    next.font_id.family = next_face.resolve(families);
                    if tag == "b" && next.font_id.family == style.font_id.family {
                        if let Some(face) =
                            ctx.and_then(|ctx| CanvasFontMetrics2D::get(ctx, &next.font_id.family))
                        {
                            next.extra_letter_spacing +=
                                label.font_size * scale * face.bold_spacing;
                        }
                    }
                    push = Some(if tag == "b" { "b" } else { "font-weight" });
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "line-height" => {
                let height = if let Some(p) = value.strip_suffix('%') {
                    p.parse::<f32>().ok().map(|n| n * style.font_id.size / 100.)
                } else {
                    distance(value, &style, scale)
                };
                if let Some(h) = height.filter(|h| h.is_finite() && *h > 0.) {
                    next.line_height = Some(h);
                    push = Some("line-height");
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            "sup" | "sub" => {
                next.font_id.size *= 0.5;
                next.valign = if tag == "sup" {
                    egui::Align::TOP
                } else {
                    egui::Align::BOTTOM
                };
                push = Some(if tag == "sup" { "sup" } else { "sub" });
            }
            "i" => {
                next.italics = true;
                push = Some("i");
            }
            "u" => {
                next.underline = egui::Stroke::new(scale, style.color);
                push = Some("u");
            }
            "s" => {
                next.strikethrough = egui::Stroke::new(scale, style.color);
                push = Some("s");
            }
            "size" => {
                let size = if let Some(em) = value.strip_suffix("em") {
                    em.parse::<f32>().ok().map(|n| n * label.font_size)
                } else if let Some(percent) = value.strip_suffix('%') {
                    percent
                        .parse::<f32>()
                        .ok()
                        .map(|p| label.font_size * p / 100.)
                } else {
                    value
                        .strip_suffix("px")
                        .unwrap_or(value)
                        .parse::<f32>()
                        .ok()
                        .map(|v| {
                            if value.starts_with(['+', '-']) {
                                label.font_size + v
                            } else {
                                v
                            }
                        })
                };
                if let Some(size) = size.filter(|v| v.is_finite() && *v > 0.) {
                    next.font_id.size = size * scale;
                    push = Some("size");
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            _ if tag == "color" || tag.starts_with('#') => {
                let code = if tag == "color" { value } else { &tag };
                if let Some(color) = parse_color(code) {
                    next.color = color;
                    push = Some("color");
                } else {
                    job.append(&rest[open..=close], 0., style.clone());
                }
            }
            name if name.starts_with('/')
                && stack
                    .last()
                    .is_some_and(|(key, _, _, _)| *key == &name[1..]) =>
            {
                (_, next, next_case, next_face) = stack.pop().unwrap();
            }
            _ => job.append(&rest[open..=close], 0., style.clone()),
        }
        if matches!(case, LetterCase::SmallCaps) || matches!(next_case, LetterCase::SmallCaps) {
            let px = if matches!(next_case, LetterCase::SmallCaps) {
                next.font_id.size
            } else {
                0.
            };
            events.push((job.sections.len(), Flow::CapSize(px)));
        }
        if let Some(key) = push {
            stack.push((key, style, case, face));
        }
        style = next;
        case = next_case;
        face = next_face;
        rest = &rest[close + 1..];
    }
    if !rest.is_empty() || job.sections.is_empty() {
        append_run(&mut job, rest, &style, case, &mut pending);
    }
    let line_boxes = ctx
        .map(|ctx| apply_flow(&mut job, events, ctx))
        .unwrap_or_default();
    (job, line_boxes)
}

fn parse_color(code: &str) -> Option<Color32> {
    Some(match code.to_ascii_lowercase().as_str() {
        "red" => Color32::RED,
        "blue" => Color32::BLUE,
        "green" => Color32::GREEN,
        "white" => Color32::WHITE,
        "black" => Color32::BLACK,
        "yellow" => Color32::YELLOW,
        "purple" => Color32::from_rgb(128, 0, 128),
        "orange" => Color32::from_rgb(255, 165, 0),
        _ => Color32::from_hex(code).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn named_faces_and_weights_have_identical_draw_and_measure_paths() {
        use egui::FontFamily;
        let ctx = egui::Context::default();
        let mut defs = egui::FontDefinitions::default();
        let bold = FontFamily::Name("Test Bold".into());
        let light = FontFamily::Name("Test 300".into());
        for key in [bold.clone(), light.clone()] {
            defs.families
                .insert(key, defs.families[&FontFamily::Monospace].clone());
        }
        ctx.set_fonts(defs);
        let _=ctx.run(Default::default(),|ctx|{
            let label=CanvasText2D{text:r#"<font="Test"><b>iiii<font-weight=300>б</font-weight>i</b></font><font=Missing>!</font>"#.into(),..Default::default()};
            let mut mesh=CanvasTextMesh2D::default();
            mesh.force_mesh_update(ctx,&label,500.,1.,true,false,false);
            let job=&mesh.parsed;
            assert_eq!(job.text,"iiiiбi!");
            let names=job.sections.iter().map(|s|s.format.font_id.family.clone()).collect::<Vec<_>>();
            assert_eq!(names,[bold.clone(),light.clone(),bold.clone(),FontFamily::Proportional]);
            let size=label.preferred_size(ctx,None,None,1.);
            assert!((size.x-mesh.galley().unwrap().size().x).abs()<0.011);
            assert!(size.x>label.preferred_size(ctx,Some(&job.text),None,1.).x);
        });
    }

    #[test]
    fn line_height_script_and_em_restore_outer_format() {
        let label = CanvasText2D {
            font_size: 20.,
            ..Default::default()
        };
        let job = parse(
            &label,
            "<line-height=150%><size=2em>x<sup>2</sup><sub>i</sub></size></line-height>z",
            2.,
        );
        assert_eq!(job.text, "x2iz");
        assert_eq!(job.sections[0].format.line_height, Some(60.));
        assert_eq!(job.sections[0].format.font_id.size, 80.);
        assert_eq!(job.sections[1].format.valign, egui::Align::TOP);
        assert_eq!(job.sections[2].format.valign, egui::Align::BOTTOM);
        assert_eq!(job.sections[3].format.line_height, None);
        assert_eq!(job.sections[3].format.font_id.size, 40.);
    }
    #[test]
    fn unicode_smallcaps_and_spacing_preserve_layout_runs() {
        let label = CanvasText2D {
            font_size: 20.,
            ..Default::default()
        };
        let job=parse(&label,"<smallcaps>Яб</smallcaps><space=0.5em><cspace=2px><uppercase>ф</uppercase></cspace><lowercase>Э</lowercase><nbsp><zwsp>",2.);
        assert_eq!(job.text, "ЯБФэ\u{a0}\u{200b}");
        assert_eq!(job.sections[0].format.font_id.size, 40.);
        assert_eq!(job.sections[1].format.font_id.size, 32.);
        assert_eq!(job.sections[2].leading_space, 20.);
        assert_eq!(job.sections[2].format.extra_letter_spacing, 4.);
        assert_eq!(job.sections[3].format.extra_letter_spacing, 0.);
        let job = parse(
            &label,
            "<mark=#ff0000><link=\"x\"><alpha=#80>A</link></mark>B<space=10%>",
            1.,
        );
        assert_eq!(job.text, "AB<space=10%>");
        assert_eq!(job.sections[0].format.background, Color32::RED);
        assert_eq!(job.sections[0].format.color.a(), 128);
        assert_eq!(job.sections[1].format.background, Color32::TRANSPARENT);
        assert_eq!(job.sections[1].format.color.a(), 255);
    }

    #[test]
    fn cursor_tabs_and_fixed_cells_affect_both_measurement_and_draw() {
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            let mut label = CanvasText2D {
                font_size: 14.,
                ..Default::default()
            };
            let mut mesh = CanvasTextMesh2D::default();
            label.set_text("a<pos=50%>b</pos>");
            for width in [180., 260.] {
                mesh.force_mesh_update(ctx, &label, width, 1., true, false, false);
                let g = mesh.galley().unwrap();
                assert_eq!(g.text(), "ab");
                assert!((g.rows[0].glyphs[1].pos.x - width * 0.5).abs() <= 1.);
                let size =
                    label.preferred_size(ctx, Some(&label.text), Some(glam::vec2(width, 60.)), 1.);
                assert!((size.x - g.size().x).abs() < 0.011);
            }
            label.set_text("<indent=10><mspace=24>iW</mspace>x<br><nobr>two words</nobr></indent>");
            mesh.force_mesh_update(ctx, &label, 300., 1., true, false, false);
            let g = mesh.galley().unwrap();
            assert_eq!(g.text(), "iWx\ntwo\u{a0}words");
            assert!((g.rows[0].glyphs[2].pos.x - 58.).abs() <= 1.);
            assert!((g.rows[1].glyphs[0].pos.x - 10.).abs() <= 1.);
            assert_eq!(
                parse(&label, "a<shy>b<zwj>c<cr>", 1.).text,
                "a\u{ad}b\u{200d}c\r"
            );
        });
    }

    #[test]
    fn margins_reduce_available_width_and_follow_explicit_width() {
        let ctx = egui::Context::default();
        let _=ctx.run(Default::default(),|ctx|{
            let mut label=CanvasText2D{font_size:14.,..Default::default()};
            let mut mesh=CanvasTextMesh2D::default();
            for text in ["<margin=14>abcd</margin>","<margin-left=1em><margin-right=14px>abcd</margin>","<margin left=10% right=14>abcd</margin>"]{
                label.set_text(text);
                let width=Some(glam::vec2(140.,100.));
                let bare=label.preferred_size(ctx,Some("abcd"),width,1.);
                let size=label.preferred_size(ctx,None,width,1.);
                assert!((size.x-bare.x-28.).abs()<0.02);
                mesh.force_mesh_update(ctx,&label,140.,1.,true,false,false);
                let g=mesh.galley().unwrap();
                assert_eq!(g.text(),"abcd");
                assert_eq!(g.rows[0].glyphs[0].pos.x,14.);
                assert!((g.size().x-size.x).abs()<0.011);
            }
            label.set_text("<width=50%><margin left=25% right=10%>red red red red red red</margin></width><br>next");
            for width in [120.,180.]{
                mesh.force_mesh_update(ctx,&label,width,1.,true,false,false);
                let g=mesh.galley().unwrap();
                let (last,wrapped)=g.rows.split_last().unwrap();
                assert!(wrapped.len()>=2);
                for row in wrapped{assert!((row.glyphs[0].pos.x-width/8.).abs()<0.01);}
                assert_eq!(last.glyphs[0].pos.x,0.);
                let size=label.preferred_size(ctx,Some(&label.text),Some(glam::vec2(width,300.)),1.);
                assert!((size.y-g.size().y).abs()<0.011);
            }
        });
    }

    #[test]
    fn indent_survives_soft_wrap_and_resets_after_closing_tag() {
        let ctx = egui::Context::default();
        let _=ctx.run(Default::default(),|ctx|{
            let mut label=CanvasText2D{font_size:14.,..Default::default()};
            label.set_text("<indent=20%><line-indent=6>два три два три два три два три</line-indent></indent><br>строка");
            let mut mesh=CanvasTextMesh2D::default();
            for (width,scale) in [(85.,1.),(115.,2.)] {
                mesh.force_mesh_update(ctx,&label,width,scale,true,false,false);
                let g=mesh.galley().unwrap();
                assert_eq!(g.text(),"два три два три два три два три\nстрока");
                assert!(g.rows.len()>=3);
                let last=g.rows.len()-1;
                for (i,row) in g.rows.iter().enumerate(){
                    let left=if i==last{0.}else{width*0.2+if i==0{6.}else{0.}};
                    assert!((row.glyphs[0].pos.x-left*scale).abs()<=1.);
                    assert_eq!(row.ends_with_newline,i+1==last);
                    assert!(row.glyphs.iter().all(|c|(c.section_index as usize)<g.job.sections.len()));
                }
                let size=label.preferred_size(ctx,Some(&label.text),Some(glam::vec2(width,300.)),scale);
                assert!((size.x-g.size().x/scale).abs()<0.011);
                assert!((size.y-g.size().y/scale).abs()<0.011);
                assert_eq!(mesh.mesh(ctx).unwrap().vertices.len(),g.num_vertices);
            }
        });
    }

    #[test]
    fn immediate_geometry_respects_activation_reparsing_scale_and_wrapping() {
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            let mut label = CanvasText2D::default();
            let mut mesh = CanvasTextMesh2D::default();
            assert!(!mesh.force_mesh_update(ctx, &label, 100., 2., false, false, false));
            assert!(mesh.mesh(ctx).is_none());
            label.set_text("<size=150%><color=#ff0000>AAA</color></size><br><i>word word</i>");
            assert!(mesh.force_mesh_update(ctx, &label, 66., 2., false, true, true));
            let g = mesh.galley().unwrap();
            assert_eq!(g.text(), "AAA\nword word");
            assert!(g.rows.len() >= 3);
            let size = label.preferred_size(ctx, None, Some(glam::vec2(66., 10.)), 2.);
            let proposed =
                label.preferred_size(ctx, Some(&label.text), Some(glam::vec2(66., 10.)), 2.);
            assert_eq!(size.x, label.preferred_size(ctx, None, None, 2.).x);
            assert!(size.x > proposed.x);
            assert_eq!(size.y, proposed.y);
            assert!(proposed.abs_diff_eq(glam::vec2(g.size().x, g.size().y) * 0.5, 0.0101));
            assert_eq!(
                label.preferred_size(ctx, Some(""), None, 2.),
                glam::Vec2::ZERO
            );
            let geo = mesh.mesh(ctx).unwrap();
            assert!(geo.is_valid() && !geo.indices.is_empty());
            assert!(geo.vertices.iter().any(|v| v.color == Color32::RED));
            assert!(geo
                .vertices
                .iter()
                .all(|v| (0.0..=1.).contains(&v.uv.x) && (0.0..=1.).contains(&v.uv.y)));
            label.set_text("<noparse><i></noparse>new");
            assert!(!mesh.force_mesh_update(ctx, &label, 500., 1., false, false, true));
            assert_eq!(mesh.galley().unwrap().text(), "AAA\nword word");
            assert!(mesh.force_mesh_update(ctx, &label, 500., 1., true, false, false));
            assert_eq!(mesh.galley().unwrap().text(), "<i>new");
            assert_eq!(mesh.galley().unwrap().rows.len(), 1);
        });
    }
}
