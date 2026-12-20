use super::Input;
use glam::Vec2;
use winit::window::{CursorGrabMode, Window};

impl Input {
    /// True only after the main window acquired a cursor grab.
    pub fn mouse_captured(&self) -> bool {
        self.captured
    }

    pub(crate) fn sync_capture(&mut self, window: &Window, wanted: bool) {
        if wanted != self.captured {
            let result = if wanted {
                window
                    .set_cursor_grab(CursorGrabMode::Locked)
                    .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
            } else {
                window.set_cursor_grab(CursorGrabMode::None)
            };
            if result.is_ok() || !wanted {
                self.captured = wanted;
                // The first cursor position after changing mode is a new origin.
                self.cursor = None;
                self.mouse_delta = Vec2::ZERO;
                window.set_cursor_visible(!wanted);
            }
        }
        if self.captured {
            window.set_cursor_visible(false);
        }
    }

    pub(crate) fn relative_motion(&mut self, delta: (f64, f64)) {
        let movement = Vec2::new(delta.0 as f32, -(delta.1 as f32));
        if self.captured && self.mouse_access.receives() && movement.is_finite() {
            self.mouse_delta += movement;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{input::named::NamedInput2D, project_data::InputMaps};
    use winit::{
        dpi::PhysicalPosition,
        event::{DeviceId, WindowEvent},
    };

    #[test]
    fn grabbed_motion_has_one_source_and_survives_window_edges() {
        let mut input = Input::default();
        let mut named = NamedInput2D::default();
        let maps = InputMaps::default();
        let cursor = |x| WindowEvent::CursorMoved {
            device_id: DeviceId::dummy(),
            position: PhysicalPosition::new(x, 20.),
        };
        input.relative_motion((11., 7.));
        assert_eq!(input.mouse_delta(), Vec2::ZERO);
        input.captured = true;
        input.pointer_event(&cursor(10.), false);
        input.relative_motion((15., -6.));
        input.pointer_event(&cursor(20.), false);
        input.relative_motion((5., -4.));
        input.relative_motion((f64::NAN, 1.));
        named.update(&input, &maps, None, 0.001);
        assert_eq!(named.axis("Mouse X"), 2.);
        assert_eq!(named.axis_raw("Mouse X"), 2.);
        assert_eq!(named.axis("Mouse Y"), 1.);
        assert_eq!(named.axis_raw("Mouse Y"), 1.);
        input.end_frame();
        named.update(&input, &maps, None, 0.25);
        assert_eq!(named.axis_raw("Mouse X"), 0.);
        assert_eq!(named.axis("Mouse Y"), 0.);
    }
}
