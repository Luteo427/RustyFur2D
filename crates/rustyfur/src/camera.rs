use glam::{Mat4, Vec2, Vec3};

/// Pixel grid shared by orthographic gameplay views and virtual cameras.
#[derive(Clone, Copy, Debug)]
pub struct PixelGrid2D {
    pub assets_ppu: u16,
    pub zoom: u32,
    pub ortho_size: f32,
    pub upscale_target: bool,
    pub snap_sprites: bool,
    pub units_per_pixel: f32,
}
impl PixelGrid2D {
    pub fn round_to_pixel(&self, position: Vec3) -> Vec3 {
        let step = self.units_per_pixel;
        if !(step > 0. && step.is_finite()) {
            return position;
        }
        (position / step)
            .to_array()
            .map(|v| v.round_ties_even() * step)
            .into()
    }
    pub fn correct_virtual_ortho_size(&mut self, requested: f32) -> f32 {
        if self.assets_ppu == 0
            || self.zoom == 0
            || !(requested > 0.
                && requested.is_finite()
                && self.ortho_size > 0.
                && self.ortho_size.is_finite())
        {
            return requested;
        }
        let base = if self.upscale_target {
            self.ortho_size
        } else {
            self.zoom as f32 * self.ortho_size
        };
        let ratio = (base / requested).round_ties_even().max(1.);
        if !self.upscale_target && !self.snap_sprites {
            self.units_per_pixel = 1. / (ratio * f32::from(self.assets_ppu));
        }
        base / ratio
    }
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub target: Vec2,
    pub height: f32,
    pub pixels_per_unit: Option<u16>,
    pub virtual_pixel_grid: bool,
    pub render: crate::render_components::CameraRenderSettings2D,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            target: Vec2::ZERO,
            height: 18.0,
            pixels_per_unit: None,
            virtual_pixel_grid: false,
            render: Default::default(),
        }
    }
}
impl Camera {
    const NEAR: f32 = 0.1;
    const FAR: f32 = 200.0;
    /// UV is relative to the viewport, with its origin at the upper-left corner.
    pub fn ray(&self, uv: Vec2, aspect: f32) -> (Vec3, Vec3) {
        let inverse = self.view_projection(aspect).inverse();
        let xy = Vec2::new(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
        let near = inverse.project_point3(xy.extend(0.0));
        let far = inverse.project_point3(xy.extend(1.0));
        (near, (far - near).normalize())
    }
    pub fn point_on_plane(&self, uv: Vec2, aspect: f32, z: f32) -> Vec3 {
        let (origin, direction) = self.ray(uv, aspect);
        origin + direction * ((z - origin.z) / direction.z)
    }
    pub fn project(&self, world: Vec3, aspect: f32) -> Vec2 {
        let ndc = self.view_projection(aspect).project_point3(world);
        Vec2::new((ndc.x + 1.0) * 0.5, (1.0 - ndc.y) * 0.5)
    }
    /// Converts window-relative physical pixels to viewport UV (upper-left origin).
    pub fn screen_to_viewport(pixel: Vec2, size: [u32; 2]) -> Option<Vec2> {
        if size.contains(&0) || !pixel.is_finite() {
            return None;
        }
        Some(pixel / Vec2::new(size[0] as f32, size[1] as f32))
    }
    pub fn viewport_to_screen(uv: Vec2, size: [u32; 2]) -> Option<Vec2> {
        if size.contains(&0) {
            return None;
        }
        let pixel = uv * Vec2::new(size[0] as f32, size[1] as f32);
        pixel.is_finite().then_some(pixel)
    }

    /// Pixel coordinates in the render target, measured from its upper-left corner.
    pub fn world_to_screen(&self, world: Vec2, size: [u32; 2]) -> Option<Vec2> {
        if size.contains(&0) {
            return None;
        }
        let ndc = self
            .view_projection_for_target(size)
            .project_point3(world.extend(0.0));
        let pixel =
            Vec2::new(1.0 + ndc.x, 1.0 - ndc.y) * Vec2::new(size[0] as f32, size[1] as f32) * 0.5;
        pixel.is_finite().then_some(pixel)
    }

    pub fn screen_to_world(&self, pixel: Vec2, size: [u32; 2]) -> Option<Vec2> {
        if size.contains(&0) {
            return None;
        }
        let uv = Self::screen_to_viewport(pixel, size)?;
        let ndc = Vec3::new(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y, 0.0);
        let world = self
            .view_projection_for_target(size)
            .inverse()
            .project_point3(ndc)
            .truncate();
        world.is_finite().then_some(world)
    }

    /// Lower-left-origin viewport XY and signed distance from the camera along its view axis.
    pub fn world_to_viewport_point(&self, point: Vec3, size: [u32; 2]) -> Option<Vec3> {
        if size.contains(&0) {
            return None;
        }
        let ndc = self.view_projection_for_target(size).project_point3(point);
        let result = Vec3::new(
            (ndc.x + 1.0) * 0.5,
            (ndc.y + 1.0) * 0.5,
            Self::NEAR + ndc.z * (Self::FAR - Self::NEAR),
        );
        result.is_finite().then_some(result)
    }
    pub fn viewport_to_world_point(&self, point: Vec3, size: [u32; 2]) -> Option<Vec3> {
        if size.contains(&0) {
            return None;
        }
        let ndc = Vec3::new(
            2.0 * point.x - 1.0,
            2.0 * point.y - 1.0,
            (point.z - Self::NEAR) / (Self::FAR - Self::NEAR),
        );
        let result = self
            .view_projection_for_target(size)
            .inverse()
            .project_point3(ndc);
        result.is_finite().then_some(result)
    }
    pub fn viewport_to_screen_point(point: Vec3, size: [u32; 2]) -> Option<Vec3> {
        Some(Self::viewport_to_screen(point.truncate(), size)?.extend(point.z))
            .filter(|p| p.is_finite())
    }
    pub fn screen_to_viewport_point(point: Vec3, size: [u32; 2]) -> Option<Vec3> {
        Some(Self::screen_to_viewport(point.truncate(), size)?.extend(point.z))
            .filter(|p| p.is_finite())
    }
    pub fn world_to_screen_point(&self, point: Vec3, size: [u32; 2]) -> Option<Vec3> {
        Self::viewport_to_screen_point(self.world_to_viewport_point(point, size)?, size)
    }
    pub fn screen_to_world_point(&self, point: Vec3, size: [u32; 2]) -> Option<Vec3> {
        self.viewport_to_world_point(Self::screen_to_viewport_point(point, size)?, size)
    }
    pub fn view_projection_for_target(&self, [width, height]: [u32; 2]) -> Mat4 {
        let width = width.max(1) as f32;
        let height = height.max(1) as f32;
        let aspect = width / height;
        let Some(ppu) = self.pixels_per_unit.filter(|&ppu| ppu != 0) else {
            return self.view_projection(aspect);
        };
        let ppu = f32::from(ppu);
        let zoom = (height / (self.height.max(0.1) * ppu)).floor().max(1.0);
        let screen_pixels_per_unit = if self.virtual_pixel_grid {
            let mut grid = PixelGrid2D {
                assets_ppu: ppu as u16,
                zoom: 1,
                ortho_size: height / (2. * ppu),
                upscale_target: false,
                snap_sprites: false,
                units_per_pixel: 1. / ppu,
            };
            grid.correct_virtual_ortho_size(self.height.max(0.1) * 0.5);
            grid.units_per_pixel.recip()
        } else {
            ppu * zoom
        };
        let center = Vec2::new(width, height) * 0.5;
        let target = ((self.target * screen_pixels_per_unit - center).round() + center)
            / screen_pixels_per_unit;
        let snapped = Self {
            target,
            height: height / screen_pixels_per_unit,
            ..self.clone()
        };
        snapped.view_projection(aspect)
    }

    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        let distance = self.height * 0.5 / (45_f32.to_radians() * 0.5).tan();
        let target = self.target.extend(0.0);
        let view = Mat4::look_at_rh(target + Vec3::Z * distance, target, Vec3::Y);
        let h = self.height * 0.5;
        Mat4::orthographic_rh(-h * aspect, h * aspect, -h, h, Self::NEAR, Self::FAR) * view
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn virtual_camera_corrects_zoom_and_rounds_all_axes_at_half_steps() {
        let mut grid = PixelGrid2D {
            assets_ppu: 16,
            zoom: 3,
            ortho_size: 5.,
            upscale_target: false,
            snap_sprites: false,
            units_per_pixel: 1. / 16.,
        };
        assert_eq!(grid.correct_virtual_ortho_size(6.), 7.5);
        assert_eq!(grid.units_per_pixel, 1. / 32.);
        assert_eq!(
            grid.round_to_pixel(Vec3::new(0.5, 1.5, -2.5) / 32.),
            Vec3::new(0., 2., -2.) / 32.
        );
        grid.upscale_target = true;
        assert_eq!(grid.correct_virtual_ortho_size(2.), 2.5);
        assert_eq!(grid.units_per_pixel, 1. / 32.);
    }
    #[test]
    fn screen_round_trip_matches_pixel_perfect_render_target() {
        for ppu in [None, Some(16)] {
            let c = Camera {
                target: Vec2::new(0.37, -1.23),
                pixels_per_unit: ppu,
                ..Default::default()
            };
            let size = [901, 599];
            let point = Vec2::new(-2.0, 3.0);
            let projected = c.world_to_screen(point, size).unwrap();
            assert!(c.screen_to_world(projected, size).unwrap().distance(point) < 0.0001);
            assert!(c.world_to_screen(point, [0, 100]).is_none());
        }
    }

    #[test]
    fn pixel_perfect_projects_world_texels_to_integer_screen_pixels() {
        let camera = Camera {
            target: Vec2::new(1.019, -0.731),
            height: 12.5,
            pixels_per_unit: Some(16),
            ..Default::default()
        };
        for size in [[900, 600], [899, 599], [128, 97]] {
            let matrix = camera.view_projection_for_target(size);
            let pixel_size = Vec2::new(size[0] as f32, size[1] as f32);
            let screen = |point: Vec3| {
                let ndc = matrix.project_point3(point);
                Vec2::new(ndc.x + 1., 1. - ndc.y) * pixel_size * 0.5
            };
            let origin = screen(Vec3::ZERO);
            let texel = screen(Vec3::X / 16.) - origin;
            assert!((origin - origin.round()).abs().max_element() < 0.001);
            assert!((texel.x - texel.x.round()).abs() < 0.001);
            assert!(texel.x >= 0.999);
        }
    }
}

#[cfg(test)]
mod depth_tests {
    use super::*;
    #[test]
    fn screen_roundtrip_keeps_signed_depth_and_lower_left_convention() {
        for ppu in [None, Some(16)] {
            let camera = Camera {
                pixels_per_unit: ppu,
                ..Default::default()
            };
            let size = [901, 599];
            for z in [-2.5, 0.0, 100.] {
                let point = Vec3::new(-8., 2., z);
                let pixel = camera.world_to_screen_point(point, size).unwrap();
                assert!(pixel.y > size[1] as f32 / 2.);
                assert_eq!(pixel.z < 0., z == 100.);
                assert!(camera
                    .screen_to_world_point(pixel, size)
                    .unwrap()
                    .abs_diff_eq(point, 0.00005));
                let flat = camera.world_to_screen(point.truncate(), size).unwrap();
                assert!((flat.y + pixel.y - size[1] as f32).abs() < 0.0001);
            }
        }
    }
}
