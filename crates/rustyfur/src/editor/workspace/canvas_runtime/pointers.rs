use super::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPointer2D {
    Mouse,
    Touch(u64),
}

#[derive(Default)]
pub(in crate::editor::workspace) struct UiPointers2D {
    touches: HashMap<u64, Pos2>,
    mouse: Option<Pos2>,
    hits: HashSet<UiPointer2D>,
}
impl UiPointers2D {
    pub(in crate::editor::workspace) fn clear_hits(&mut self) {
        self.hits.clear();
    }
    pub(in crate::editor::workspace) fn begin(&mut self, ui: &egui::Ui) {
        self.hits.clear();
        ui.input(|input| {
            self.mouse = input.pointer.hover_pos();
            for event in &input.raw.events {
                if let egui::Event::Touch { id, phase, pos, .. } = event {
                    match phase {
                        egui::TouchPhase::Start | egui::TouchPhase::Move => {
                            self.touches.insert(id.0, *pos);
                        }
                        egui::TouchPhase::End | egui::TouchPhase::Cancel => {
                            self.touches.remove(&id.0);
                        }
                    }
                }
            }
            if !input.focused {
                self.touches.clear();
                self.mouse = None;
            }
        });
    }
    pub(in crate::editor::workspace) fn hit_rect(&mut self, rect: Rect) {
        if self.mouse.is_some_and(|p| rect.contains(p)) {
            self.hits.insert(UiPointer2D::Mouse);
        }
        for (&id, &p) in &self.touches {
            if rect.contains(p) {
                self.hits.insert(UiPointer2D::Touch(id));
            }
        }
    }
    pub(in crate::editor::workspace) fn is_over(&self, pointer: UiPointer2D) -> bool {
        self.hits.contains(&pointer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_pointers_inside_the_clipped_widget_are_reported() {
        let mut state = UiPointers2D::default();
        state.mouse = Some(Pos2::new(1., 1.));
        state.touches.insert(7, Pos2::new(8., 8.));
        state.touches.insert(9, Pos2::new(12., 8.));
        state.hit_rect(Rect::from_min_max(Pos2::ZERO, Pos2::new(10., 10.)));
        assert!(state.is_over(UiPointer2D::Mouse));
        assert!(state.is_over(UiPointer2D::Touch(7)));
        assert!(!state.is_over(UiPointer2D::Touch(9)));
        state.clear_hits();
        assert!(!state.is_over(UiPointer2D::Mouse));
    }
}
