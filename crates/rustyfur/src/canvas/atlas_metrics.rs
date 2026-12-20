//! Preferred dimensions using the metrics of a pre-baked font atlas.
//! All distances in the table are in atlas pixels at the sampling size.
use super::{LayoutJob, LineBox};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct CanvasGlyphMetrics2D {
    pub advance: f32,
    pub width: f32,
    pub bearing_x: f32,
}

#[derive(Clone, Debug)]
pub struct CanvasFontMetrics2D {
    pub point_size: f32,
    pub ascent: f32,
    pub descent: f32,
    pub line_height: f32,
    /// Additional advance of a synthetic bold glyph, in em.
    pub bold_spacing: f32,
    /// Tab stop interval at the sampling size.
    pub tab_width: f32,
    /// Additional horizontal advances of the first and second glyph, in atlas pixels.
    pub kerning: BTreeMap<(char, char), [f32; 2]>,
    /// Other registered families to try when a character is absent, in order.
    pub fallbacks: Vec<egui::FontFamily>,
    /// Named opening and closing rich-text fragments.
    pub styles: BTreeMap<String, (String, String)>,
    /// Inline sprite names and their atlas glyph codes in sprite index order.
    pub sprites: Vec<(String, char)>,
    pub glyphs: BTreeMap<char, CanvasGlyphMetrics2D>,
}

impl CanvasFontMetrics2D {
    /// Set preferred-size metrics for one canvas font family. Pass None to
    /// return to egui's live font measurements. No atlas pixels are replaced.
    pub fn set_for_family(
        ctx: &egui::Context,
        family: egui::FontFamily,
        metrics: Option<Self>,
    ) -> anyhow::Result<()> {
        let id = egui::Id::new(("rustyfur.canvas.font_metrics", family));
        if let Some(m) = metrics {
            anyhow::ensure!(
                m.tab_width > 0.
                    && m.tab_width.is_finite()
                    && m.bold_spacing.is_finite()
                    && m.kerning.values().flatten().all(|v| v.is_finite())
                    && m.point_size > 0.
                    && m.line_height > 0.
                    && m.ascent > m.descent
                    && [m.point_size, m.line_height, m.ascent, m.descent]
                        .iter()
                        .all(|n| n.is_finite())
                    && m.glyphs.values().all(|g| g.advance.is_finite()
                        && g.width.is_finite()
                        && g.bearing_x.is_finite()),
                "Invalid canvas font metrics"
            );
            ctx.data_mut(|d| d.insert_temp(id, Arc::new(m)));
        } else {
            ctx.data_mut(|d| d.remove::<Arc<Self>>(id));
        }
        ctx.data_mut(|d| {
            let epoch =
                d.get_temp_mut_or_default::<u64>(egui::Id::new("rustyfur.canvas.metrics_version"));
            *epoch = epoch.wrapping_add(1);
        });
        Ok(())
    }

    /// Resolve named style wrappers and sprite glyphs for preferred sizes.
    /// Only expand source tags once. Style definitions cannot call themselves.
    pub(super) fn expand<'a>(ctx: &egui::Context, source: &'a str) -> std::borrow::Cow<'a, str> {
        use std::borrow::Cow;
        if !source.contains('<') {
            return Cow::Borrowed(source);
        }
        let Some(face) = Self::get(ctx, &egui::FontFamily::Proportional) else {
            return Cow::Borrowed(source);
        };
        if face.styles.is_empty() && face.sprites.is_empty() {
            return Cow::Borrowed(source);
        }
        let mut stack = vec![];
        let mut output = String::with_capacity(source.len());
        let mut rest = source;
        while let Some(open) = rest.find('<') {
            let Some(end) = rest[open..].find('>').map(|v| open + v) else {
                break;
            };
            output.push_str(&rest[..open]);
            let raw = &rest[open + 1..end];
            let literal = &rest[open..=end];
            rest = &rest[end + 1..];
            let (tag, value) = raw.split_once('=').unwrap_or((raw, ""));
            let value = value.trim_matches('"');
            match tag.to_ascii_lowercase().as_str() {
                "noparse" => {
                    output.push_str(literal);
                    let count = rest.find("</noparse>").map_or(rest.len(), |i| i + 10);
                    output.push_str(&rest[..count]);
                    rest = &rest[count..];
                }
                "style" => {
                    if let Some((_, (opening, closing))) = face
                        .styles
                        .iter()
                        .find(|(k, _)| k.eq_ignore_ascii_case(value))
                    {
                        output.push_str(opening);
                        stack.push(closing.as_str());
                    } else {
                        output.push_str(literal);
                        stack.push("");
                    }
                }
                "/style" => output.push_str(stack.pop().unwrap_or(literal)),
                "sprite" | "sprite index" | "sprite name" => {
                    let selected = if tag.eq_ignore_ascii_case("sprite name") {
                        face.sprites
                            .iter()
                            .find(|(name, _)| name.eq_ignore_ascii_case(value))
                    } else {
                        value
                            .parse::<usize>()
                            .ok()
                            .and_then(|i| face.sprites.get(i))
                    };
                    if let Some((_, ch)) = selected.filter(|(_, c)| face.glyphs.contains_key(c)) {
                        output.push(*ch);
                    } else {
                        output.push_str(literal);
                    }
                }
                _ => output.push_str(literal),
            }
        }
        output.push_str(rest);
        Cow::Owned(output)
    }
    pub(super) fn version(ctx: &egui::Context) -> u64 {
        ctx.data(|d| d.get_temp(egui::Id::new("rustyfur.canvas.metrics_version")))
            .unwrap_or_default()
    }

    pub(super) fn get(ctx: &egui::Context, family: &egui::FontFamily) -> Option<Arc<Self>> {
        ctx.data(|d| d.get_temp(egui::Id::new(("rustyfur.canvas.font_metrics", family))))
    }

    pub(super) fn advance(&self, ch: char, size: f32) -> Option<(f32, f32)> {
        let glyph = self.glyphs.get(&ch)?;
        let scale = size / self.point_size;
        Some((
            glyph.advance * scale,
            (glyph.bearing_x + glyph.width * 0.5) * scale,
        ))
    }
}

#[derive(Clone, Copy)]
struct Letter {
    ch: char,
    leading: f32,
    advance: f32,
    hyphen: f32,
    tab: f32,
    top: f32,
    bottom: f32,
    spacing: f32,
    height: f32,
    pitch: f32,
    bounds: LineBox,
}

pub(super) fn preferred(
    ctx: &egui::Context,
    job: &LayoutJob,
    boxes: &[LineBox],
    limit: f32,
    natural: bool,
    base_size: f32,
) -> Option<glam::Vec2> {
    let mut letters: Vec<Letter> = Vec::new();
    let mut previous: Option<(Arc<CanvasFontMetrics2D>, f32)> = None;
    let mut cached = None;
    for (i, s) in job.sections.iter().enumerate() {
        let fmt = &s.format;
        let family = &fmt.font_id.family;
        if cached.as_ref().is_none_or(|(key, _)| key != family) {
            let primary = CanvasFontMetrics2D::get(ctx, family)?;
            let mut candidates = vec![primary.clone()];
            candidates.extend(
                primary
                    .fallbacks
                    .iter()
                    .filter_map(|f| CanvasFontMetrics2D::get(ctx, f)),
            );
            cached = Some((family.clone(), candidates));
        }
        let faces = &cached.as_ref()?.1;
        let size = fmt.font_id.size;
        let bounds = boxes.get(i).copied().unwrap_or_default();
        for (j, ch) in job.text[s.byte_range.clone()].chars().enumerate() {
            let code = if ch == '\u{a0}' { ' ' } else { ch };
            let zero = matches!(
                code,
                '\t' | '\r' | '\n' | '\u{200b}' | '\u{200d}' | '\u{ad}'
            );
            let face = if zero {
                &faces[0]
            } else {
                faces.iter().find(|f| f.glyphs.contains_key(&code))?
            };
            let scale = size.max(bounds.cap_size) / face.point_size;
            let height = match fmt.valign {
                egui::Align::TOP => face.ascent * scale * 2.,
                egui::Align::BOTTOM => (face.ascent - face.descent) * scale * 2.,
                _ => (face.ascent - face.descent) * scale,
            };
            let gap = (face.line_height - face.ascent + face.descent) * base_size / face.point_size;
            let pitch = fmt.line_height.unwrap_or(height + gap);
            let advance = if zero {
                0.
            } else {
                face.advance(code, size)?.0
            };
            let mut spacing = fmt.extra_letter_spacing + bounds.extra_scale * advance;
            if let (Some((other, scale)), Some(prev)) = (&previous, letters.last_mut()) {
                if Arc::ptr_eq(other, face) {
                    if let Some([first, second]) = face.kerning.get(&(prev.ch, ch)) {
                        prev.spacing += first * scale;
                        spacing += second * size / face.point_size;
                    }
                }
            }
            previous = Some((face.clone(), size / face.point_size));
            let bottom = if fmt.valign == egui::Align::TOP {
                0.
            } else {
                height * -face.descent / (face.ascent - face.descent)
            };
            letters.push(Letter {
                top: (height - bottom + bounds.offset).max(height - bottom),
                bottom: (bottom - bounds.offset).max(0.),
                hyphen: if ch == '\u{ad}' {
                    face.advance('-', size).map_or(0., |p| p.0)
                } else {
                    0.
                },
                tab: face.tab_width * size / face.point_size,
                ch,
                advance,
                leading: if j == 0 { s.leading_space } else { 0. },
                spacing,
                height,
                pitch,
                bounds,
            });
        }
    }
    if letters.iter().all(|l| l.ch.is_whitespace()) {
        return Some(glam::Vec2::ZERO);
    }
    let mut width = 0f32;
    let mut widest = 0f32;
    let mut height = 0f32;
    let mut start = 0;
    let mut soft = false;
    while start < letters.len() {
        let mut i = start;
        let mut x = if soft {
            letters[start].bounds.indent
        } else {
            0.
        };
        let mut last_break = None;
        let mut line_width = 0f32;
        let mut pitch = 0f32;
        let mut h = 0f32;
        let (mut top, mut bottom) = (0f32, 0f32);
        soft = false;
        while i < letters.len() {
            let l = letters[i];
            if l.ch == '\n' {
                if i == start {
                    h = l.height;
                    pitch = l.pitch;
                }
                i += 1;
                break;
            }
            if l.ch == '\r' {
                x = l.bounds.indent;
                i += 1;
                continue;
            }
            if l.ch == '\t' {
                x = ((x / l.tab).floor() + 1.) * l.tab;
                i += 1;
                continue;
            }
            let margins = l.bounds.left + l.bounds.right;
            let available = (limit - margins).min(l.bounds.width.unwrap_or(f32::INFINITY));
            let next = x + l.leading + l.advance;
            let space = matches!(l.ch, ' ' | '\u{200b}' | '\u{a0}');
            if !space && next > available + 0.0001 && i > start {
                if let Some((at, w, p, y)) = last_break {
                    i = at;
                    line_width = w;
                    pitch = p;
                    h = y;
                }
                soft = true;
                break;
            }
            pitch = pitch.max(l.pitch);
            top = top.max(l.top);
            bottom = bottom.max(l.bottom);
            h = top + bottom;
            x = next + l.spacing;
            i += 1;
            if space {
                if l.ch != '\u{a0}' {
                    last_break = Some((i, line_width, pitch, h));
                }
            } else if l.ch == '\u{ad}' {
                if next + l.hyphen <= available {
                    last_break = Some((i, line_width.max(next + l.hyphen + margins), pitch, h));
                }
            } else {
                line_width = line_width.max(next + margins);
                if l.ch == '-' {
                    last_break = Some((i, line_width, pitch, h));
                }
            }
        }
        width = width.max(line_width);
        height += if i == letters.len() { h } else { pitch };
        start = i;
    }
    if natural {
        let mut x = 0.;
        for l in letters {
            if l.ch == '\n' {
                x = 0.;
                continue;
            }
            if l.ch == '\r' {
                x = l.bounds.indent;
                continue;
            }
            if l.ch == '\t' {
                x = ((x / l.tab).floor() + 1.) * l.tab;
                continue;
            }
            x += l.leading + l.advance;
            if l.ch != ' ' {
                widest = widest.max(x + l.bounds.left + l.bounds.right);
            }
            x += l.spacing;
        }
        width = widest;
    }
    Some(glam::vec2(width, height))
}
#[test]
fn atlas_dimensions_match_tmp_reference() {
    use super::{CanvasGlyphMetrics2D, CanvasText2D};
    let ctx = egui::Context::default();
    let glyphs = [
        ('*', 33., 31., 1.),
        ('<', 50., 42., 4.),
        ('>', 50., 42., 4.),
        ('s', 43., 38., 2.),
        ('y', 41., 41., 0.),
        ('l', 19., 9., 5.),
        ('=', 50., 42., 4.),
        ('m', 74., 64., 5.),
        ('i', 19., 9., 5.),
        ('g', 48., 40., 3.),
        ('\u{e000}', 77.85352, 64., 0.),
        ('\u{e001}', 77.85352 * 1.5, 64., 0.),
        ('V', 57., 57., 0.),
        ('T', 52., 50., 1.),
        ('R', 62., 52., 7.),
        ('W', 85., 85., 0.),
        ('Y', 56., 54., 1.),
        ('A', 57., 57., 0.),
        ('B', 57., 46., 7.),
        ('C', 62., 55., 4.),
        ('D', 62., 51., 7.),
        ('-', 29., 23., 3.),
        ('a', 48., 45., 3.),
        ('b', 48., 40., 5.),
        ('c', 43., 38., 3.),
        ('d', 48., 40., 3.),
        ('x', 43., 43., 0.),
        ('r', 29., 23., 5.),
        ('e', 48., 42., 3.),
        (' ', 24., 0., 0.),
        ('t', 24., 23., 1.),
        ('o', 48., 42., 3.),
        ('n', 48., 38., 5.),
        ('w', 61., 63., -1.),
    ]
    .into_iter()
    .map(|(ch, advance, width, bearing_x)| {
        (
            ch,
            CanvasGlyphMetrics2D {
                advance,
                width,
                bearing_x,
            },
        )
    })
    .collect();
    let metrics = CanvasFontMetrics2D {
        point_size: 86.,
        bold_spacing: 0.07,
        tab_width: 240.,
        fallbacks: vec![],
        sprites: vec![("ring".into(), '\u{e000}'), ("leaf".into(), '\u{e001}')],
        styles: [
            (
                "H1".into(),
                (
                    "<size=2em><b><#40ff80>*".into(),
                    "*</color></b></size>".into(),
                ),
            ),
            (
                "H2".into(),
                (
                    "<size=1.5em><b><#4080ff>".into(),
                    "</color></b></size>".into(),
                ),
            ),
        ]
        .into_iter()
        .collect(),
        kerning: [
            (('A', 'V'), [-6.390625, 0.]),
            (('V', 'A'), [-6.390625, 0.]),
            (('A', 'T'), [-6.390625, 0.]),
            (('T', 'A'), [-6.390625, 0.]),
            (('T', 'o'), [-9.53125, 0.]),
            (('T', 'a'), [-9.53125, 0.]),
            (('W', 'A'), [-3.1875, 0.]),
            (('Y', 'o'), [-7.890625, 0.]),
            ((' ', 'A'), [-4.75, 0.]),
        ]
        .into_iter()
        .collect(),
        ascent: 77.85352,
        descent: -18.22461,
        line_height: 98.8916,
        glyphs,
    };
    let _ = ctx.run(Default::default(), |ctx| {
        let family = egui::FontFamily::Proportional;
        let mut label = CanvasText2D {
            font_size: 14.,
            ..Default::default()
        };
        let baseline = label.preferred_size(ctx, Some("abcd"), None, 1.);
        CanvasFontMetrics2D::set_for_family(ctx, family.clone(), Some(metrics.clone())).unwrap();
        let mut count = 0;
        for row in include_str!("unity_preferred_values.txt").lines() {
            let (width, rest) = row.split_once(' ').unwrap();
            let mut fields = rest.rsplitn(5, ' ');
            let mut pair = || {
                let (x, y) = fields.next().unwrap().split_once(',').unwrap();
                glam::vec2(x.parse().unwrap(), y.parse().unwrap())
            };
            let proposed = pair();
            let natural = pair();
            let current = pair();
            let container = pair();
            let raw = fields.next().unwrap();
            label.set_text(raw);
            let area = Some(glam::vec2(width.parse().unwrap(), 300.));
            for scale in [1., 2.] {
                for (text, available, expected) in [
                    (None, area, current),
                    (Some(raw), area, proposed),
                    (Some(raw), None, natural),
                    (None, None, container),
                ] {
                    let value = label.preferred_size_in_rect(
                        ctx,
                        text,
                        width.parse().unwrap(),
                        available,
                        scale,
                    );
                    assert!(
                        value.abs_diff_eq(expected, 0.011),
                        "{row} {text:?} {available:?} {value:?} {expected:?}"
                    );
                    count += 1;
                }
            }
        }
        assert_eq!(count, 2008);
        let mut limited = metrics.clone();
        let fallback = egui::FontFamily::Name("Additional".into());
        limited.glyphs.remove(&'d');
        limited.fallbacks.push(fallback.clone());
        CanvasFontMetrics2D::set_for_family(ctx, fallback, Some(metrics.clone())).unwrap();
        CanvasFontMetrics2D::set_for_family(ctx, family.clone(), Some(limited)).unwrap();
        assert_eq!(
            label.preferred_size(ctx, Some("abcd"), None, 1.),
            glam::vec2(30.45, 15.65)
        );
        let mut mesh = super::CanvasTextMesh2D::default();
        label.set_text("<b>abc</b>");
        mesh.force_mesh_update(ctx, &label, 180., 1., true, false, false);
        assert!(
            mesh.galley().unwrap().job.sections[0]
                .format
                .extra_letter_spacing
                > 0.
        );
        CanvasFontMetrics2D::set_for_family(ctx, family, None).unwrap();
        mesh.force_mesh_update(ctx, &label, 180., 1., true, false, false);
        assert_eq!(
            mesh.galley().unwrap().job.sections[0]
                .format
                .extra_letter_spacing,
            0.
        );
        assert_eq!(baseline, label.preferred_size(ctx, Some("abcd"), None, 1.));
    });
}
