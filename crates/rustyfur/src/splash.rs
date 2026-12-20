use ab_glyph::{point, Font, FontArc, PxScale, ScaleFont};
use anyhow::{anyhow, Result};
use std::{num::NonZeroU32, sync::Arc, time::Instant};
use winit::{dpi::LogicalSize, event_loop::ActiveEventLoop, window::Window};

const WIDTH: u32 = 560;
const HEIGHT: u32 = 320;

pub(super) struct Splash {
    pub window: Arc<Window>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    font: FontArc,
    background: Vec<u32>,
    pub shown_at: Option<Instant>,
}

impl Splash {
    pub fn new(event_loop: &ActiveEventLoop) -> Result<Self> {
        let window = Arc::new(
            event_loop.create_window(
                Window::default_attributes()
                    .with_title("Starting RustyFur2D")
                    .with_inner_size(LogicalSize::new(WIDTH, HEIGHT))
                    .with_resizable(false),
            )?,
        );
        let context = softbuffer::Context::new(window.clone()).map_err(|e| anyhow!("{e}"))?;
        let surface =
            softbuffer::Surface::new(&context, window.clone()).map_err(|e| anyhow!("{e}"))?;
        let fonts = egui::FontDefinitions::default();
        let name = &fonts.families[&egui::FontFamily::Proportional][0];
        let font = FontArc::try_from_vec(fonts.font_data[name].font.to_vec())?;
        let mut background = vec![0; (WIDTH * HEIGHT) as usize];
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let glow = x * (HEIGHT - y) / (WIDTH * 9);
                background[(y * WIDTH + x) as usize] =
                    ((20 + glow / 3) << 16) | ((25 + glow * 2 / 3) << 8) | (34 + glow);
            }
        }
        // A sparse tile grid echoes the engine's 2D scene view.
        for row in 0..5 {
            for col in 0..7 {
                let x = 336 + col * 25 + (row % 2) * 12;
                let y = 26 + row * 24;
                let color = match (col + row * 3) % 8 {
                    0 => 0xDF9359,
                    1 | 5 => 0x498E8C,
                    _ => 0x2C4A55,
                };
                for dy in 0..16 {
                    for dx in 0..16 {
                        if color != 0x2C4A55 || dx == 0 || dy == 0 || dx == 15 || dy == 15 {
                            background[((y + dy) * WIDTH + x + dx) as usize] = color;
                        }
                    }
                }
            }
        }
        Ok(Self {
            window,
            surface,
            font,
            background,
            shown_at: None,
        })
    }

    pub fn draw(&mut self, progress: u32, status: &str) -> Result<()> {
        let size = self.window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(());
        };
        let mut pixels = self.background.clone();
        draw_text(
            &mut pixels,
            &self.font,
            (35., 153.),
            46.,
            "RustyFur2D",
            0xF4FAFF,
        );
        draw_text(&mut pixels, &self.font, (37., 194.), 17., status, 0xBDD0D9);
        draw_text(
            &mut pixels,
            &self.font,
            (37., 257.),
            16.,
            &format!("{progress}%"),
            0xDF9359,
        );
        for y in 278..283 {
            for x in 37..523 {
                pixels[(y * WIDTH + x) as usize] = if (x - 37) * 100 < 486 * progress {
                    0xDF9359
                } else {
                    0x384854
                };
            }
        }

        self.surface
            .resize(width, height)
            .map_err(|e| anyhow!("{e}"))?;
        let mut buffer = self.surface.buffer_mut().map_err(|e| anyhow!("{e}"))?;
        for y in 0..height.get() as usize {
            let source = y * HEIGHT as usize / height.get() as usize * WIDTH as usize;
            let width = width.get() as usize;
            for (x, pixel) in buffer[y * width..(y + 1) * width].iter_mut().enumerate() {
                *pixel = pixels[source + x * WIDTH as usize / width];
            }
        }
        self.window.pre_present_notify();
        buffer.present().map_err(|e| anyhow!("{e}"))?;
        self.shown_at.get_or_insert_with(Instant::now);
        Ok(())
    }
}

fn draw_text(
    pixels: &mut [u32],
    font: &FontArc,
    origin: (f32, f32),
    size: f32,
    text: &str,
    color: u32,
) {
    let scaled = font.as_scaled(PxScale::from(size));
    let mut x = origin.0;
    let mut previous = None;
    for character in text.chars() {
        let id = scaled.glyph_id(character);
        if let Some(previous) = previous {
            x += scaled.kern(previous, id);
        }
        let glyph = id.with_scale_and_position(size, point(x, origin.1));
        x += scaled.h_advance(id);
        previous = Some(id);
        if let Some(glyph) = font.outline_glyph(glyph) {
            let bounds = glyph.px_bounds();
            glyph.draw(|x, y, alpha| {
                let x = x as i32 + bounds.min.x as i32;
                let y = y as i32 + bounds.min.y as i32;
                if (0..WIDTH as i32).contains(&x) && (0..HEIGHT as i32).contains(&y) {
                    let pixel = &mut pixels[y as usize * WIDTH as usize + x as usize];
                    let channel = |shift: u32| {
                        let bg = ((*pixel >> shift) & 255) as f32;
                        let fg = ((color >> shift) & 255) as f32;
                        ((bg + (fg - bg) * alpha).round() as u32) << shift
                    };
                    *pixel = channel(16) | channel(8) | channel(0);
                }
            });
        }
    }
}
