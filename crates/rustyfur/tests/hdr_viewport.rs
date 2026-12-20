#![cfg(windows)]

use glam::{IVec2, Vec2, Vec4};
use rustyfur::{
    assets::{
        editable_texture::{EditablePixelFormat, EditableTexture2D},
        SpriteTexture, TextureAsset,
    },
    camera::Camera,
    components::{Sprite, Transform},
    renderer::{GuiFrame, Renderer},
};
use std::{
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
use winit::{event_loop::EventLoop, platform::windows::EventLoopBuilderExtWindows, window::Window};

#[test]
#[ignore = "requires a Windows graphics session"]
#[allow(deprecated)]
fn float_sprite_reaches_linear_scene_and_preview() -> anyhow::Result<()> {
    let event_loop = EventLoop::builder().with_any_thread(true).build()?;
    let window = Arc::new(
        event_loop.create_window(
            Window::default_attributes()
                .with_visible(false)
                .with_inner_size(winit::dpi::PhysicalSize::new(64, 64)),
        )?,
    );
    let atlas = TextureAsset {
        width: 1,
        height: 1,
        rgba: vec![255; 4],
    };
    let mut renderer = pollster::block_on(Renderer::new(window.clone(), &atlas))?;
    let mut world = hecs::World::new();
    let mut pixels = EditableTexture2D::new(1, 1, EditablePixelFormat::RgbaFloat, false)?;
    let color = Vec4::new(8.25, -0.5, 2.125, 1.);
    pixels.set_all_pixels(0, &[color])?;
    let mut texture = SpriteTexture::Missing;
    pixels.apply(&mut texture, false, true)?;
    let entity = world.spawn((
        Transform::default(),
        Sprite::solid(Vec2::splat(10.), [1.; 4]),
        texture,
    ));
    let camera = Camera::default();
    let mut capture = |world: &hecs::World,
                       preview: Option<([u32; 2], Camera)>|
     -> anyhow::Result<Vec4> {
        let expected = preview.as_ref().map_or([47, 33], |p| p.0);
        let (tx, rx) = mpsc::channel();
        renderer.request_viewport_hdr(tx);
        let deadline = Instant::now() + Duration::from_secs(20);
        let frame = loop {
            renderer.render(
                world,
                &camera,
                false,
                GuiFrame {
                    primitives: Vec::new(),
                    textures: Default::default(),
                    pixels_per_point: 1.,
                    preview: preview.clone(),
                    viewport_size: Some([47, 33]),
                },
            )?;
            match rx.try_recv() {
                Ok(frame) => break frame,
                Err(mpsc::TryRecvError::Disconnected) => anyhow::bail!("HDR readback disconnected"),
                Err(_) => anyhow::ensure!(Instant::now() < deadline, "HDR readback timeout"),
            }
        };
        assert_eq!(frame.dimensions(0)?, expected);
        let middle = IVec2::new(expected[0] as i32 / 2, expected[1] as i32 / 2);
        frame.get_pixel(0, middle)
    };
    for preview in [None, Some(([37, 29], camera.clone()))] {
        let actual = capture(&world, preview)?;
        assert!(actual.abs_diff_eq(color, 0.01), "{actual:?} != {color:?}");
    }
    let mut video = EditableTexture2D::new(2, 1, EditablePixelFormat::Yuy2, false)?;
    video.set_yuy2_rows(0, &[81, 90, 81, 240], 4)?;
    video.apply(&mut *world.get::<&mut SpriteTexture>(entity)?, false, true)?;
    let red = capture(&world, None)?;
    assert!(red.abs_diff_eq(Vec4::new(1., 0., 0., 1.), 0.01), "{red:?}");

    // Sample the top-left texel at its center with a constant UV.
    world.get::<&mut Sprite>(entity)?.uv = [0.5 / 32.; 4];
    for (archive, reference) in [
        (
            include_bytes!("crunch/dxt1_32x32.crn").as_slice(),
            include_bytes!("crunch/dxt1_32x32.rgba"),
        ),
        (
            include_bytes!("crunch/etc1_32x32.crn").as_slice(),
            include_bytes!("crunch/etc1_32x32.rgba"),
        ),
    ] {
        let mut t = EditableTexture2D::from_unity_crunch(archive)?;
        t.apply(&mut *world.get::<&mut SpriteTexture>(entity)?, false, true)?;
        let actual = capture(&world, None)?;
        for i in 0..3 {
            let srgb = reference[31 * 32 * 4 + i] as f32 / 255.;
            let linear = if srgb <= 0.04045 {
                srgb / 12.92
            } else {
                ((srgb + 0.055) / 1.055).powf(2.4)
            };
            assert!(
                (actual[i] - linear).abs() < 0.012,
                "channel {i}: {actual:?} vs {linear}"
            );
        }
    }
    Ok(())
}
