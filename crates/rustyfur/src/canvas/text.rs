//! TextMeshPro-style assignment for the 2D canvas label.
use super::CanvasText2D;
use anyhow::{ensure, Result};
use std::fmt::Write;

impl CanvasText2D {
    /// Lay out current or proposed content with the same glyphs and font as the canvas.
    /// Current text keeps its natural width. Proposed text also wraps for width.
    /// Height is the available space for display; the
    /// preferred result includes all lines, including overflow.
    pub fn preferred_size(
        &self,
        ctx: &egui::Context,
        text: Option<&str>,
        available: Option<glam::Vec2>,
        scale: f32,
    ) -> glam::Vec2 {
        super::text_mesh::measure(self, ctx, text,
            available.map_or(f32::INFINITY, |s| s.x), scale)
    }
    pub fn set_text(&mut self, text: &str) {
        self.text.clear();
        self.text.push_str(text);
    }
    pub fn set_utf16(&mut self, text: &[u16]) {
        self.set_utf16_range(text, 0, isize::MAX);
    }
    pub fn set_utf16_range(&mut self, text: &[u16], start: isize, length: isize) {
        let start = (start.max(0) as usize).min(text.len());
        let end = start.saturating_add(length.max(0) as usize).min(text.len());
        self.text.clear();
        self.text.extend(
            char::decode_utf16(text[start..end].iter().copied())
                .map(|r| r.unwrap_or(char::REPLACEMENT_CHARACTER)),
        );
    }
    /// Up to eight positional values. Omitted arguments are zero.
    pub fn set_formatted(&mut self, pattern: &str, values: &[f32]) -> Result<()> {
        ensure!(
            values.len() <= 8,
            "At most eight text arguments are supported"
        );
        let mut result = String::with_capacity(pattern.len());
        let (mut stage, mut index, mut width, mut precision) = (0, 0, 0, 0);
        for c in pattern.chars() {
            match (stage, c) {
                (_, '{') => stage = 1,
                (_, '}') => {
                    if index < 8 {
                        write_value(
                            &mut result,
                            values.get(index).copied().unwrap_or_default(),
                            width,
                            precision,
                        )?;
                    }
                    (stage, index, width, precision) = (0, 0, 0, 0);
                }
                (1, '0'..='8') => {
                    index = (c as u8 - b'0') as usize;
                    stage = 2;
                }
                (2, ':' | ',' | '#') => {}
                (2, '.') => stage = 3,
                (2, '0') => width += 1,
                (2, '1'..='9') => precision = (c as u8 - b'0') as usize,
                (3, '0') => precision += 1,
                _ => result.push(c),
            }
        }
        self.text = result;
        Ok(())
    }
}

fn write_value(out: &mut String, value: f32, width: usize, precision: usize) -> Result<()> {
    ensure!(
        value.is_finite() && f64::from(value.abs()) <= i64::MAX as f64,
        "Text argument outside decimal formatter range"
    );
    if value < 0. {
        out.push('-');
    }
    // A single-precision value converts to seven significant decimal digits before formatting.
    let decimal = format!("{:.6e}", value.abs());
    let (mantissa, exponent) = decimal.split_once('e').unwrap();
    let digits: u128 = mantissa.replace('.', "").parse()?;
    // The reference decimal representation supports at most 28 fractional digits.
    let scale = (6 - exponent.parse::<i32>()?).clamp(0, 28) as u32;
    let numeric_exponent = exponent.parse::<i32>()? - 6;
    let mut numerator = if numeric_exponent >= 0 {
        digits * 10u128.pow(numeric_exponent as u32)
    } else if numeric_exponent < -28 {
        // Round the original value once at Decimal's scale limit.
        (f64::from(value.abs()) * 1e28).round_ties_even() as u128
    } else {
        digits
    };
    let default = width == 0 && precision == 0;
    let precision = if default { 9 } else { precision };
    let mut scale_out = if default {
        scale
    } else {
        scale.max(1 + precision.min(9) as u32)
    };
    numerator *= 10u128.pow(scale_out - scale);
    if !default {
        numerator += 5 * 10u128.pow(scale_out - 1 - precision.min(9) as u32);
    }
    // Decimal arithmetic reduces the scale until the coefficient fits 96 bits.
    let mut divisor = 1u128;
    while numerator / divisor > (1u128 << 96) - 1 {
        divisor *= 10;
        scale_out -= 1;
    }
    if divisor > 1 {
        let quotient = numerator / divisor;
        let remainder = numerator % divisor;
        numerator = quotient
            + u128::from(
                remainder * 2 > divisor || (remainder * 2 == divisor && quotient % 2 == 1),
            );
    }
    let denominator = 10u128.pow(scale_out);
    write!(out, "{:0width$}", numerator / denominator)?;
    let mut remainder = numerator % denominator;
    if precision > 0 && remainder != 0 {
        out.push('.');
        for _ in 0..precision {
            remainder *= 10;
            out.push(char::from(b'0' + (remainder / denominator) as u8));
            remainder %= denominator;
            if remainder == 0 {
                break;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferred_size_uses_glyph_advances_and_wraps_before_drawing() {
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            let text = CanvasText2D::default();
            let measure = |s, width| text.preferred_size(ctx, Some(s), width, 1.);
            assert!(measure("WWW", None).x > measure("iii", None).x);
            assert!(
                measure("word word", Some(glam::Vec2::new(45., 10.))).y
                    > measure("word word", None).y
            );
        });
    }
    #[test]
    fn text_supports_utf16_ranges_and_positional_numeric_fields() -> Result<()> {
        let mut label = CanvasText2D::default();
        let data = "A🐾Б".encode_utf16().collect::<Vec<_>>();
        label.set_utf16_range(&data, 1, 2);
        assert_eq!(label.text, "🐾");
        label.set_formatted("{0:000.00} / {1:2} / {2} / {7}", &[-1.235, 0.5, 1.2345678])?;
        assert_eq!(label.text, "-001.24 / 0.50 / 1.234568 / 0");
        Ok(())
    }

    #[test]
    fn decimal_limits_preserve_large_integers_and_subnormal_formatting() -> Result<()> {
        let mut label = CanvasText2D::default();
        label.set_formatted("{0:000.00000000}", &[f32::from_bits(0x5f000000)])?;
        assert_eq!(label.text, "9223372000000000000.00000000");
        label.set_formatted("{0:0.0000000000000}", &[f32::from_bits(1592206795)])?;
        assert_eq!(label.text, "8327971000000000000");
        label.set_formatted(
            "{0:000.0000000000000000000000000000}",
            &[f32::from_bits(452053240)],
        )?;
        assert_eq!(label.text, "000.0000000005000000000000999999");
        assert!(label.set_formatted("{0}", &[f32::NAN]).is_err());
        Ok(())
    }
}
