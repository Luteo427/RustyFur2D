use super::*;
use crate::canvas::{calculate_relative_rect_transform_bounds, RectBoundsNode2D, RectTransform2D};
use crate::object_components::ObjectComponent;
use crate::rect::Rect2D;

impl Editor {
    /// Bounds in root-local canvas units with positive Y down. An omitted
    /// child selects the root. Use force_update_rect_transforms to resolve
    /// stretched anchors and layout groups before the first frame.
    pub fn canvas_relative_rect_bounds(&self, root: usize, child: Option<usize>) -> Option<Rect2D> {
        let scene = self
            .localized_scene
            .as_ref()
            .unwrap_or(&self.document.scene);
        let rects = &self.workspace.ui_tools.canvas.resolved_rects;
        let config = |index: usize| {
            scene.objects[index]
                .components
                .iter()
                .find_map(|c| match c {
                    ObjectComponent::RectTransform(r) => Some(*r),
                    _ => None,
                })
        };
        let layout = |i: usize| {
            let (area, scale) = *rects.get(&i)?;
            let pivot = config(i).unwrap_or_default().pivot;
            let point = area.lerp_inside(egui::vec2(pivot.x, pivot.y));
            Some((
                Vec2::new(point.x, point.y),
                Vec2::new(area.width(), area.height()) / scale,
                scale,
            ))
        };
        let mut nodes = Vec::with_capacity(scene.objects.len());
        for (i, object) in scene.objects.iter().enumerate() {
            let current = object.transform;
            let parent = object
                .parent
                .map(|j| scene.objects[j].transform)
                .unwrap_or_default();
            // Scene objects store world rotations/scales. Compose their local
            // differences around layout pivots so nested nonuniform scales
            // act on the child's corners before the final bounding box.
            let relative = parent.rotation.inverse() * current.rotation;
            let mut scale = (current.scale / parent.scale).truncate();
            let mut position = parent
                .matrix()
                .inverse()
                .transform_point3(current.position)
                .truncate();
            position.y = -position.y;
            let mut rect = None;
            let parent_layout = object.parent.and_then(layout);
            if let Some((pivot, size, units)) = layout(i) {
                if let Some((base, _, base_units)) = parent_layout {
                    position = (pivot - base) / base_units;
                    scale *= units / base_units;
                } else {
                    position = pivot;
                    scale *= units;
                }
                rect = Some(
                    RectTransform2D {
                        size,
                        ..config(i).unwrap_or_default()
                    }
                    .local_rect(),
                );
            } else if let Some(mut r) = config(i) {
                let parent_size = parent_layout
                    .map(|(_, size, _)| size)
                    .or_else(|| object.parent.and_then(config).map(|r| r.size))
                    .unwrap_or_default();
                let parent_pivot = object.parent.and_then(config).unwrap_or_default().pivot;
                position = r.offset + (r.pivot_anchor() - parent_pivot) * parent_size;
                r.size = r.resolved_size(parent_size);
                rect = Some(r.local_rect());
            }
            nodes.push(RectBoundsNode2D {
                parent: object.parent,
                active: object.active,
                position,
                scale,
                rect,
                rotation: -2. * relative.z.atan2(relative.w),
            });
        }
        calculate_relative_rect_transform_bounds(&nodes, root, child)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_rotate_mirrored_children_around_the_layout_pivot() {
        let mut editor = Editor::new(
            Scene {
                objects: Vec::new(),
            },
            "bounds.ron",
        );
        let mut canvas = editor.new_scene_object(crate::scene::ObjectKind::Empty, "canvas");
        canvas
            .components
            .push(ObjectComponent::Canvas(Default::default()));
        let mut child = editor.new_scene_object(crate::scene::ObjectKind::Empty, "child");
        child.parent = Some(0);
        child.transform.rotation = glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        child.transform.scale.x = -2.;
        child
            .components
            .push(ObjectComponent::RectTransform(RectTransform2D {
                size: Vec2::new(40., 10.),
                offset: Vec2::new(20., 30.),
                ..Default::default()
            }));
        editor.document.scene.objects = vec![canvas, child];
        let world = hecs::World::new();
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            editor.force_update_rect_transforms(
                ctx,
                Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(200., 180.)),
                &world,
            );
            let b = editor.canvas_relative_rect_bounds(0, Some(1)).unwrap();
            assert!(b.position.abs_diff_eq(Vec2::new(20., 30.), 0.0001), "{b:?}");
            assert!(b.size.abs_diff_eq(Vec2::new(10., 80.), 0.0001), "{b:?}");
            let local = editor.canvas_relative_rect_bounds(1, None).unwrap();
            assert!(local.position.abs_diff_eq(Vec2::ZERO, 0.0001));
            assert!(local.size.abs_diff_eq(Vec2::new(40., 10.), 0.0001));
        });
    }
}
