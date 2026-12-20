use super::*;

impl Editor {
    pub(super) fn viewport_panel(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        let ctx = ui.ctx().clone();
        if self.open {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut self.workspace.grid, "Grid");
                ui.checkbox(&mut self.workspace.gizmos, "Gizmos");
            });
        }
        if self.open && self.workspace.view == EditorView::Scene {
            ui.horizontal_wrapped(|ui| {
                for (tool, name) in [
                    (Tool::Hand, Shortcut::Hand),
                    (Tool::Move, Shortcut::Move),
                    (Tool::Rotate, Shortcut::Rotate),
                    (Tool::Scale, Shortcut::Scale),
                ] {
                    if ui
                        .selectable_label(
                            self.workspace.tool == tool,
                            self.shortcut_label(&ctx, name),
                        )
                        .clicked()
                    {
                        self.workspace.tool = tool;
                    }
                }
                ui.separator();
                ui.checkbox(&mut self.workspace.snap, "Snap");
                egui::ComboBox::from_id_salt("scene-pivot")
                    .selected_text(if self.workspace.center_pivot {
                        "Selection Center"
                    } else {
                        "Active Pivot"
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.workspace.center_pivot,
                            false,
                            "Active Pivot",
                        );
                        ui.selectable_value(
                            &mut self.workspace.center_pivot,
                            true,
                            "Selection Center",
                        );
                    });
                if self
                    .selected
                    .and_then(|index| self.document.scene.objects.get(index))
                    .and_then(spline_component)
                    .is_some()
                {
                    ui.checkbox(&mut self.workspace.edit_spline, "Edit spline");
                }
            });
        }
        let size = ui.available_size().max(egui::vec2(1.0, 1.0));
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        self.workspace.viewport = rect;
        if let Some(texture) = self.workspace.texture {
            ui.painter().image(
                texture,
                rect,
                Rect::from_min_max(Pos2::ZERO, egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_rgb(35, 37, 40));
        }
        if self.workspace.view == EditorView::Game || !self.open {
            if response.clicked() {
                self.workspace.game_focused = true;
            }
            if ctx.input(|i| {
                i.pointer.any_pressed()
                    && !rect.contains(i.pointer.interact_pos().unwrap_or(Pos2::ZERO))
            }) {
                self.workspace.game_focused = false;
            }
            return;
        }
        if self.workspace.grid {
            draw_grid(
                &ui.painter().with_clip_rect(rect),
                rect,
                &self.workspace.camera,
            );
        }
        let hovered = response.hovered();
        if hovered && !ctx.wants_keyboard_input() && !self.modal_open() {
            for (key, tool) in [
                (Shortcut::Hand, Tool::Hand),
                (Shortcut::Move, Tool::Move),
                (Shortcut::Rotate, Tool::Rotate),
                (Shortcut::Scale, Tool::Scale),
            ] {
                if self.shortcut_pressed(&ctx, key) {
                    self.workspace.tool = tool;
                }
            }
            if self.shortcut_pressed(&ctx, Shortcut::Frame) {
                self.focus_selection();
            }
        }
        let aspect = rect.width() / rect.height();
        if self.drop_scene_asset(ui, rect, &response, changed) {
            return;
        }
        if hovered {
            let scroll = ctx.input(|i| i.smooth_scroll_delta.y);
            self.workspace.camera.height =
                (self.workspace.camera.height * (-scroll * 0.0015).exp()).clamp(1.0, 150.0);
        }
        if response.dragged_by(egui::PointerButton::Middle)
            || (self.workspace.tool == Tool::Hand
                && response.dragged_by(egui::PointerButton::Primary))
        {
            let delta = ctx.input(|i| i.pointer.delta());
            self.workspace.camera.target +=
                Vec2::new(-delta.x, delta.y) * self.workspace.camera.height / rect.height();
        }
        if self.edit_tiles_in_scene(ui, rect, &response, changed) {
            return;
        }
        if self.edit_spline_in_scene(ui, rect, &response, changed) {
            return;
        }
        let pointer = response.interact_pointer_pos();
        let editable = !self.workspace.playing && !self.close_prompt;
        if editable
            && response.clicked_by(egui::PointerButton::Primary)
            && self.workspace.tool != Tool::Hand
        {
            if let Some(point) = pointer {
                if let Some(index) =
                    pick_scene(&self.document.scene, &self.workspace.camera, rect, point)
                {
                    self.select_object(index, ctx.input(|input| input.modifiers.shift));
                } else {
                    self.select_only(None);
                    self.workspace.selected_asset = None;
                }
            }
        }
        if editable
            && response.drag_started_by(egui::PointerButton::Primary)
            && self.workspace.tool != Tool::Hand
        {
            let start = ctx
                .input(|i| i.pointer.press_origin())
                .or(pointer)
                .unwrap_or(rect.center());
            let mut axis = None;
            let handle = self.workspace.gizmos
                && self.gizmo_pivot().is_some_and(|pivot| {
                    let center = screen_point(&self.workspace.camera, rect, pivot.position);
                    match self.workspace.tool {
                        Tool::Move => {
                            if distance_to_segment(start, center, center + egui::vec2(65.0, 0.0))
                                < 8.0
                            {
                                axis = Some(0);
                                true
                            } else if distance_to_segment(
                                start,
                                center,
                                center + egui::vec2(0.0, -65.0),
                            ) < 8.0
                            {
                                axis = Some(1);
                                true
                            } else {
                                false
                            }
                        }
                        Tool::Rotate => (start.distance(center) - 45.0).abs() < 10.0,
                        Tool::Scale => {
                            let directions = scale_directions(&self.workspace.camera, rect, pivot);
                            if let Some(hit) = directions.iter().position(|&direction| {
                                start.distance(center + direction * 55.0) < 9.0
                            }) {
                                axis = Some(hit);
                                true
                            } else {
                                start.distance(center + (directions[0] + directions[1]) * 36.0)
                                    < 10.0
                            }
                        }
                        Tool::Hand => false,
                    }
                });
            if !handle {
                let hit = pick_scene(&self.document.scene, &self.workspace.camera, rect, start);
                if hit.is_none() {
                    self.workspace.marquee = Some((start, ctx.input(|i| i.modifiers.shift)));
                } else if !hit.is_some_and(|index| self.is_selected(index)) {
                    self.select_only(hit);
                }
            }
            self.workspace.selected_asset = None;
            if let (Some(index), Some(pivot)) = (
                self.selected.filter(|_| self.workspace.marquee.is_none()),
                self.gizmo_pivot(),
            ) {
                self.workspace.drag = Some(DragEdit {
                    before: self.document.scene.clone(),
                    index,
                    start,
                    axis,
                    pivot: pivot.position,
                    tool: self.workspace.tool,
                });
            }
        }
        if let Some((start, additive)) = self.workspace.marquee {
            if !editable || self.workspace.tool == Tool::Hand {
                self.workspace.marquee = None;
            } else {
                let point = pointer
                    .or_else(|| ctx.pointer_latest_pos())
                    .unwrap_or(start);
                let bounds = Rect::from_two_pos(start, point.clamp(rect.min, rect.max));
                let painter = ui.painter().with_clip_rect(rect);
                painter.rect_filled(
                    bounds,
                    0.0,
                    Color32::from_rgba_unmultiplied(68, 153, 242, 44),
                );
                painter.rect_stroke(
                    bounds,
                    0.0,
                    Stroke::new(1_f32, Color32::LIGHT_BLUE),
                    egui::StrokeKind::Inside,
                );
                if !ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary)) {
                    self.workspace.marquee = None;
                    if !additive {
                        self.select_only(None);
                    }
                    for (index, object) in self.document.scene.objects.iter().enumerate() {
                        if self.document.scene.active_in_hierarchy(index)
                            && bounds.contains(screen_point(
                                &self.workspace.camera,
                                rect,
                                object.transform.position,
                            ))
                            && !self.is_selected(index)
                        {
                            self.secondary_selection
                                .extend(self.selected.replace(index));
                        }
                    }
                }
            }
        }
        if let (Some(drag), Some(point)) = (&self.workspace.drag, pointer) {
            let mut next = drag.before.clone();
            let original = Transform {
                position: drag.pivot,
                ..next.objects[drag.index].transform
            };
            let mut target = original;
            let snap = self.workspace.snap || ctx.input(|i| i.modifiers.ctrl);
            match drag.tool {
                Tool::Move => {
                    let a = self.workspace.camera.point_on_plane(
                        viewport_uv(rect, drag.start),
                        aspect,
                        original.position.z,
                    );
                    let b = self.workspace.camera.point_on_plane(
                        viewport_uv(rect, point),
                        aspect,
                        original.position.z,
                    );
                    let mut delta = b - a;
                    if let Some(axis) = drag.axis {
                        delta[1 - axis] = 0.0;
                    }
                    let vertex_snap = ctx.input(|input| input.key_down(egui::Key::V));
                    if vertex_snap {
                        if let Some(correction) = snap_vertex_delta(
                            &drag.before,
                            &self.selection_roots(),
                            &self.workspace.camera,
                            rect,
                            drag.start,
                            delta,
                            drag.axis,
                        ) {
                            delta += correction;
                        }
                    }
                    target.position += delta;
                    if snap && !vertex_snap {
                        for axis in 0..2 {
                            if drag.axis.is_none_or(|a| a == axis) {
                                target.position[axis] = (target.position[axis] * 2.0).round() / 2.0;
                            }
                        }
                    }
                }
                Tool::Rotate => {
                    let center = screen_point(&self.workspace.camera, rect, original.position);
                    let start = drag.start - center;
                    let now = point - center;
                    let mut angle = start.y.atan2(start.x) - now.y.atan2(now.x);
                    if snap {
                        angle = (angle / 15_f32.to_radians()).round() * 15_f32.to_radians();
                    }
                    target.rotation = Quat::from_rotation_z(angle) * original.rotation;
                }
                Tool::Scale => {
                    let delta = point - drag.start;
                    let directions = scale_directions(&self.workspace.camera, rect, original);
                    let distance = drag.axis.map_or_else(
                        || delta.dot(directions[0] + directions[1]),
                        |axis| delta.dot(directions[axis]),
                    );
                    let mut factor = (distance * 0.006).exp().clamp(0.05, 20.0);
                    if snap {
                        factor = (factor * 4.0).round().max(1.0) / 4.0;
                    }
                    for axis in 0..2 {
                        if drag.axis.is_none_or(|selected| selected == axis) {
                            target.scale[axis] *= factor;
                        }
                    }
                }
                Tool::Hand => {}
            }
            if self.secondary_selection.is_empty() {
                next.objects[drag.index].transform = target;
                next.move_children(drag.index, original);
            } else {
                next.transform_branches(&self.selection_roots(), original, target);
            }
            if next.validate().is_ok() && next != self.document.scene {
                self.document.scene = next;
                *changed = true;
            }
        }
        if self.workspace.drag.is_some()
            && !ctx.input(|i| i.pointer.button_down(egui::PointerButton::Primary))
        {
            self.finish_drag();
        }
        if self.workspace.gizmos {
            if let Some(object) = self
                .selected
                .and_then(|i| self.document.scene.objects.get(i))
            {
                if let Some(light) = object.light.filter(|light| !light.global) {
                    let positions = (0..64)
                        .map(|i| {
                            let direction =
                                Vec2::from_angle(i as f32 * std::f32::consts::TAU / 64.);
                            screen_point(
                                &self.workspace.camera,
                                rect,
                                object.transform.position + (direction * light.radius).extend(0.),
                            )
                        })
                        .collect();
                    ui.painter()
                        .with_clip_rect(rect)
                        .add(egui::Shape::closed_line(
                            positions,
                            Stroke::new(1_f32, Color32::GOLD),
                        ));
                }
                if let Some(pivot) = self.gizmo_pivot() {
                    draw_gizmo(
                        &ui.painter().with_clip_rect(rect),
                        screen_point(&self.workspace.camera, rect, pivot.position),
                        self.workspace.tool,
                        scale_directions(&self.workspace.camera, rect, pivot),
                    );
                }
            }
        }
        ui.painter().text(
            rect.left_bottom() + egui::vec2(12.0, -10.0),
            egui::Align2::LEFT_BOTTOM,
            "MMB: pan   Wheel: zoom   Ctrl: grid snap   V: vertex snap",
            egui::FontId::proportional(11.0),
            Color32::from_gray(180),
        );
    }

    fn gizmo_pivot(&self) -> Option<Transform> {
        let mut pivot = self.document.scene.objects.get(self.selected?)?.transform;
        if self.workspace.center_pivot {
            let roots = self.selection_roots();
            if !roots.is_empty() {
                pivot.position = roots
                    .iter()
                    .map(|&index| self.document.scene.objects[index].transform.position)
                    .sum::<Vec3>()
                    / roots.len() as f32;
            }
        }
        Some(pivot)
    }

    fn edit_spline_in_scene(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        changed: &mut bool,
    ) -> bool {
        if !self.workspace.edit_spline || self.workspace.playing || self.close_prompt {
            return false;
        }
        let Some(index) = self.selected else {
            return false;
        };
        let Some(object) = self.document.scene.objects.get(index) else {
            return false;
        };
        let Some(spline) = spline_component(object) else {
            return false;
        };
        let transform = object.transform;
        let camera = &self.workspace.camera;
        let matrix = transform.matrix();
        let project =
            |point: Vec2| screen_point(camera, rect, matrix.transform_point3(point.extend(0.0)));
        let nearest = |pointer: Pos2| {
            spline
                .points
                .iter()
                .enumerate()
                .map(|(index, &point)| (project(point).distance(pointer), index))
                .filter(|(distance, _)| *distance < 12.0)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, index)| index)
        };
        let painter = ui.painter().with_clip_rect(rect);
        let path: Vec<_> = spline
            .curve(transform)
            .points
            .into_iter()
            .map(|point| screen_point(camera, rect, point))
            .collect();
        painter.add(egui::Shape::line(
            path,
            Stroke::new(1.5_f32, Color32::LIGHT_GREEN),
        ));
        for &point in &spline.points {
            painter.circle_filled(project(point), 5.0, Color32::LIGHT_YELLOW);
        }
        let pointer = response.interact_pointer_pos();
        if response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(knot) = ui
                .input(|input| input.pointer.press_origin())
                .and_then(nearest)
            {
                self.workspace.spline_drag = Some(SplineDrag {
                    before: self.document.scene.clone(),
                    object: index,
                    knot,
                });
            }
        }
        let local = |pointer| {
            matrix
                .inverse()
                .transform_point3(camera.point_on_plane(
                    viewport_uv(rect, pointer),
                    rect.width() / rect.height(),
                    transform.position.z,
                ))
                .truncate()
        };
        let knot = pointer.and_then(nearest);
        if let Some(point) = pointer {
            if let Some(drag) = &self.workspace.spline_drag {
                if drag.object == index {
                    let mut target = local(point);
                    if ui.input(|input| input.modifiers.ctrl) {
                        target = (target * 2.0).round() * 0.5;
                    }
                    if target.is_finite() {
                        if let Some(spline) =
                            spline_component_mut(&mut self.document.scene.objects[index])
                        {
                            let before = spline.points[drag.knot];
                            *changed |= before != target && spline.set_position(drag.knot, target).is_ok();
                        }
                    }
                }
            } else if response.clicked_by(egui::PointerButton::Secondary) && spline.points.len() > 2
            {
                if let Some(knot) = knot {
                    let mut next = self.document.scene.clone();
                    spline_component_mut(&mut next.objects[index])
                        .expect("Selected spline")
                        .remove_point(knot);
                    *changed |= self.apply_edit(next);
                }
            } else if response.clicked_by(egui::PointerButton::Primary)
                && ui.input(|input| input.modifiers.alt)
                && knot.is_none()
            {
                let target = local(point);
                let next_index = spline
                    .points
                    .windows(2)
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        distance_to_segment(point, project(a[0]), project(a[1]))
                            .total_cmp(&distance_to_segment(point, project(b[0]), project(b[1])))
                    })
                    .map_or(spline.points.len(), |(index, _)| index + 1);
                let mut next = self.document.scene.clone();
                if spline_component_mut(&mut next.objects[index])
                    .expect("Selected spline")
                    .insert_point(next_index, target).is_ok() {
                    *changed |= self.apply_edit(next);
                }
            }
        }
        painter.text(
            rect.left_bottom() + egui::vec2(10.0, -10.0),
            egui::Align2::LEFT_BOTTOM,
            "Drag knots  ·  Alt+click to add  ·  Right-click a knot to remove",
            egui::FontId::proportional(12.0),
            Color32::WHITE,
        );
        true
    }
    fn drop_scene_asset(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        changed: &mut bool,
    ) -> bool {
        use super::{prefabs::PrefabDrag, sprite_assets::SpriteImageDrag};
        if self.workspace.playing || self.modal_open() {
            return false;
        }
        let prefab = response.dnd_hover_payload::<PrefabDrag>().is_some();
        let png = response.dnd_hover_payload::<SpriteImageDrag>().is_some();
        if !prefab && !png {
            return false;
        }
        let pointer = ui.ctx().pointer_interact_pos().unwrap_or(rect.center());
        ui.painter()
            .circle_stroke(pointer, 8.0, ui.visuals().selection.stroke);
        let mut position = self
            .workspace
            .camera
            .point_on_plane(
                viewport_uv(rect, pointer),
                rect.width() / rect.height(),
                0.0,
            )
            .truncate();
        if self.workspace.snap || ui.input(|input| input.modifiers.ctrl) {
            position = position.round();
        }
        let result = if let Some(asset) = response.dnd_release_payload::<PrefabDrag>() {
            self.place_prefab(&asset.0, position)
        } else if let Some(asset) = response.dnd_release_payload::<SpriteImageDrag>() {
            self.place_sprite_image(&asset.0, position)
        } else {
            return true;
        };
        match result {
            Ok(edit) => *changed |= edit,
            Err(error) => self.report(Err(error), ""),
        }
        true
    }
}

fn spline_component(object: &SceneObject) -> Option<&crate::spline::Spline2D> {
    object
        .components
        .iter()
        .find_map(|component| match component {
            crate::object_components::ObjectComponent::SplineContainer(spline) => Some(spline),
            _ => None,
        })
}

fn spline_component_mut(object: &mut SceneObject) -> Option<&mut crate::spline::Spline2D> {
    object
        .components
        .iter_mut()
        .find_map(|component| match component {
            crate::object_components::ObjectComponent::SplineContainer(spline) => Some(spline),
            _ => None,
        })
}

fn viewport_uv(rect: Rect, point: Pos2) -> Vec2 {
    Vec2::new(
        (point.x - rect.left()) / rect.width(),
        (point.y - rect.top()) / rect.height(),
    )
}
fn screen_point(camera: &Camera, rect: Rect, point: Vec3) -> Pos2 {
    let uv = camera.project(point, rect.width() / rect.height());
    egui::pos2(
        rect.left() + uv.x * rect.width(),
        rect.top() + uv.y * rect.height(),
    )
}

fn snap_vertex_delta(
    scene: &Scene,
    roots: &[usize],
    camera: &Camera,
    rect: Rect,
    start: Pos2,
    delta: Vec3,
    axis: Option<usize>,
) -> Option<Vec3> {
    let moves = |index| {
        roots
            .iter()
            .any(|&root| root == index || scene.descends_from(index, root))
    };
    let mut source = None;
    let mut nearest = f32::INFINITY;
    for (index, object) in scene
        .objects
        .iter()
        .enumerate()
        .filter(|(index, _)| moves(*index) && scene.active_in_hierarchy(*index))
    {
        let _ = index;
        for vertex in object_vertices(object) {
            let distance = screen_point(camera, rect, vertex).distance_sq(start);
            if distance < nearest {
                nearest = distance;
                source = Some(vertex);
            }
        }
    }
    let moved = source? + delta;
    let projected = screen_point(camera, rect, moved);
    let mut best = 16.0_f32.powi(2);
    let mut correction = None;
    for (index, object) in scene.objects.iter().enumerate() {
        if moves(index) || !scene.active_in_hierarchy(index) {
            continue;
        }
        for vertex in object_vertices(object) {
            let mut offset = vertex - moved;
            offset.z = 0.0;
            if let Some(axis) = axis {
                offset[1 - axis] = 0.0;
            }
            let destination = screen_point(camera, rect, moved + offset);
            if destination.distance(screen_point(camera, rect, vertex)) > 3.0 {
                continue;
            }
            let distance = projected.distance_sq(destination);
            if distance < best {
                best = distance;
                correction = Some(offset);
            }
        }
    }
    correction
}

fn object_vertices(object: &SceneObject) -> impl Iterator<Item = Vec3> + '_ {
    let corners = |half: Vec2| {
        [
            half,
            -half,
            Vec2::new(half.x, -half.y),
            Vec2::new(-half.x, half.y),
        ]
        .into_iter()
    };
    let transform = object.transform.matrix();
    let collider_points = object
        .collider
        .into_iter()
        .flat_map(move |shape| corners(shape.half_extents));
    // Box colliders are axis-aligned in the physics world.
    let boxes = collider_points.map(move |point| object.transform.position + point.extend(0.0));
    let sprites = matches!(object.kind, crate::scene::ObjectKind::Sprite)
        .then_some(object.sprite.local_bounds())
        .into_iter()
        .flat_map(|(min, max)| [min, max, Vec2::new(min.x, max.y), Vec2::new(max.x, min.y)]);
    let polygons = object
        .polygon_collider
        .iter()
        .flat_map(|shape| shape.paths().flatten().copied());
    let edges = object
        .edge_collider
        .iter()
        .flat_map(|shape| shape.points.iter().copied());
    boxes.chain(
        sprites
            .chain(polygons)
            .chain(edges)
            .map(move |point| transform.transform_point3(point.extend(0.0))),
    )
}
fn distance_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_sq()).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}
/// Intersect the camera ray with each transformed sprite plane, then choose the nearest.
fn pick_scene(scene: &Scene, camera: &Camera, rect: Rect, point: Pos2) -> Option<usize> {
    let (origin, direction) = camera.ray(viewport_uv(rect, point), rect.width() / rect.height());
    let mut hit = None;
    let mut distance = f32::INFINITY;
    for (index, object) in scene.objects.iter().enumerate() {
        if !scene.active_in_hierarchy(index)
            || (object.kind == crate::scene::ObjectKind::Empty && object.tilemap.is_none())
        {
            continue;
        }
        let inverse = object.transform.matrix().inverse();
        let local_origin = inverse.transform_point3(origin);
        let local_direction = inverse.transform_vector3(direction);
        if local_direction.z.abs() < 0.00001 {
            continue;
        }
        let t = -local_origin.z / local_direction.z;
        let local = local_origin + local_direction * t;
        let (min, max) = object.sprite.local_bounds();
        let inside_sprite = object.kind != crate::scene::ObjectKind::Empty
            && local.truncate().cmpge(min).all()
            && local.truncate().cmple(max).all();
        let inside_map = object.tilemap.as_ref().is_some_and(|map| {
            scene
                .tile_grid(index)
                .cell_at(local.truncate())
                .is_some_and(|cell| map.cells.contains_key(&cell))
        });
        if t >= 0. && t <= distance && (inside_sprite || inside_map) {
            distance = t;
            hit = Some(index);
        }
    }
    hit
}
fn scale_directions(camera: &Camera, rect: Rect, pivot: Transform) -> [egui::Vec2; 2] {
    let center = screen_point(camera, rect, pivot.position);
    [Vec3::X, Vec3::Y].map(|axis| {
        let offset = screen_point(camera, rect, pivot.position + pivot.rotation * axis) - center;
        offset.normalized()
    })
}

fn draw_gizmo(painter: &egui::Painter, center: Pos2, tool: Tool, scale: [egui::Vec2; 2]) {
    let red = Color32::from_rgb(225, 75, 65);
    let green = Color32::from_rgb(95, 200, 95);
    match tool {
        Tool::Move => {
            painter.arrow(center, egui::vec2(65.0, 0.0), Stroke::new(2.0_f32, red));
            painter.arrow(center, egui::vec2(0.0, -65.0), Stroke::new(2.0_f32, green));
            painter.rect_filled(
                Rect::from_center_size(center, egui::vec2(9.0, 9.0)),
                0.0,
                Color32::YELLOW,
            );
        }
        Tool::Rotate => {
            painter.circle_stroke(
                center,
                45.0,
                Stroke::new(2.0_f32, Color32::from_rgb(95, 150, 235)),
            );
        }
        Tool::Scale => {
            for (direction, color) in scale.into_iter().zip([red, green]) {
                let end = center + direction * 55.0;
                painter.line_segment([center, end], Stroke::new(2.0_f32, color));
                painter.rect_filled(
                    Rect::from_center_size(end, egui::vec2(9.0, 9.0)),
                    0.0,
                    color,
                );
            }
            let end = center + (scale[0] + scale[1]) * 36.0;
            painter.line_segment([center, end], Stroke::new(2.0_f32, Color32::LIGHT_GRAY));
            painter.rect_filled(
                Rect::from_center_size(end, egui::vec2(10.0, 10.0)),
                0.0,
                Color32::LIGHT_GRAY,
            );
        }
        Tool::Hand => {}
    }
}
fn draw_grid(painter: &egui::Painter, rect: Rect, camera: &Camera) {
    let aspect = rect.width() / rect.height();
    let a = camera.point_on_plane(Vec2::ZERO, aspect, 0.0);
    let b = camera.point_on_plane(Vec2::ONE, aspect, 0.0);
    let step = if camera.height > 50.0 { 5.0 } else { 1.0 };
    let color = Color32::from_white_alpha(12);
    for x in (a.x.min(b.x) / step).floor() as i32..=(a.x.max(b.x) / step).ceil() as i32 {
        painter.line_segment(
            [
                screen_point(camera, rect, Vec3::new(x as f32 * step, a.y, 0.0)),
                screen_point(camera, rect, Vec3::new(x as f32 * step, b.y, 0.0)),
            ],
            Stroke::new(1.0_f32, color),
        );
    }
    for y in (a.y.min(b.y) / step).floor() as i32..=(a.y.max(b.y) / step).ceil() as i32 {
        painter.line_segment(
            [
                screen_point(camera, rect, Vec3::new(a.x, y as f32 * step, 0.0)),
                screen_point(camera, rect, Vec3::new(b.x, y as f32 * step, 0.0)),
            ],
            Stroke::new(1.0_f32, color),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn picking_matches_projection_after_resize_rotation_and_depth_change() {
        let mut scene = Scene {
            objects: vec![SceneObject {
                camera: None,
                pixel_perfect: None,
                circle_collider: None,
                capsule_collider: None,
                polygon_collider: None,
                edge_collider: None,
                platform_effector: None,
                trigger_zone: false,
                tag: String::new(),
                prefab_origin: None,
                prefab_source: None,
                sprite_image: None,
                audio_source: None,
                audio_listener: None,
                sprite_library: None,
                sprite_resolver: None,
                material: None,
                rust_scripts: vec![],
                collision_settings: None,
                physics_material: String::new(),
                components: vec![],
                light: None,
                embedded_assets: Default::default(),
                light_targets:None,
                body: None,
                force: None,
                grid: None,
                tilemap: None,
                parent: None,
                animation: None,
                animator: None,
                kind: Default::default(),
                active: true,
                name: "Sprite".into(),
                transform: Transform::at(Vec3::new(3.0, -2.0, 0.0)),
                sprite: Sprite::solid(Vec2::splat(2.0), [1.0; 4]),
                collider: None,
            }],
        };
        scene.objects[0].transform.rotation = Quat::from_rotation_z(0.7);
        let camera = Camera {
            target: Vec2::new(1.0, 1.0),
            height: 18.0,
            ..Default::default()
        };
        for size in [egui::vec2(800.0, 500.0), egui::vec2(450.0, 700.0)] {
            let rect = Rect::from_min_size(egui::pos2(225.0, 120.0), size);
            let point = screen_point(&camera, rect, scene.objects[0].transform.position);
            assert_eq!(pick_scene(&scene, &camera, rect, point), Some(0));
            let back =
                camera.point_on_plane(viewport_uv(rect, point), rect.width() / rect.height(), 0.0);
            assert!((back - scene.objects[0].transform.position).length() < 0.001);
        }
        let mut front = scene.objects[0].clone();
        front.transform.position.z = 2.0;
        scene.objects.push(front);
        let camera = Camera::default();
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 500.0));
        let point = screen_point(&camera, rect, scene.objects[0].transform.position);
        assert_eq!(pick_scene(&scene, &camera, rect, point), Some(1));
    }
    #[test]
    fn mouse_drag_in_scene_moves_object_and_undo_restores_it() {
        let scene = Scene {
            objects: vec![SceneObject {
                camera: None,
                pixel_perfect: None,
                circle_collider: None,
                capsule_collider: None,
                polygon_collider: None,
                edge_collider: None,
                platform_effector: None,
                trigger_zone: false,
                tag: String::new(),
                prefab_origin: None,
                prefab_source: None,
                sprite_image: None,
                audio_source: None,
                audio_listener: None,
                sprite_library: None,
                sprite_resolver: None,
                material: None,
                rust_scripts: vec![],
                collision_settings: None,
                physics_material: String::new(),
                components: vec![],
                light: None,
                embedded_assets: Default::default(),
                light_targets:None,
                body: None,
                force: None,
                grid: None,
                tilemap: None,
                parent: None,
                animation: None,
                animator: None,
                kind: Default::default(),
                active: true,
                name: "Sprite".into(),
                transform: Transform::default(),
                sprite: Sprite::solid(Vec2::splat(3.0), [1.0; 4]),
                collider: None,
            }],
        };
        let mut editor = Editor::new(scene.clone(), "unused.ron");
        editor.workspace.grid = false;
        let mut world = hecs::World::new();
        editor.rebuild(&mut world);
        let context = egui::Context::default();
        let mut camera = Camera::default();
        let mut frame = |editor: &mut Editor, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280.0, 800.0))),
                events,
                ..Default::default()
            };
            let _ = context.run(input, |ctx| editor.show(ctx, &mut world, &mut camera));
        };
        frame(&mut editor, vec![]);
        frame(&mut editor, vec![]);
        let start = screen_point(
            &editor.workspace.camera,
            editor.workspace.viewport,
            Vec3::ZERO,
        );
        let end = start + egui::vec2(45.0, 0.0);
        frame(
            &mut editor,
            vec![
                egui::Event::PointerMoved(start),
                egui::Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        frame(&mut editor, vec![egui::Event::PointerMoved(end)]);
        frame(
            &mut editor,
            vec![egui::Event::PointerButton {
                pos: end,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
        assert!(
            editor.document.scene.objects[0].transform.position.x > 1.0,
            "viewport {:?}, start {start:?}, end {end:?}, object {:?}",
            editor.workspace.viewport,
            editor.document.scene.objects[0].transform.position
        );
        assert!(editor.document.undo());
        assert_eq!(editor.document.scene, scene);
        assert!(!editor.document.undo());

        let mut second = scene.objects[0].clone();
        second.name = "Second".into();
        second.transform.position = Vec3::new(2.0, 1.0, 0.0);
        let second_center = screen_point(
            &editor.workspace.camera,
            editor.workspace.viewport,
            second.transform.position,
        );
        editor.document.scene.objects.push(second);
        editor.select_only(None);
        let margin = egui::vec2(60.0, 60.0);
        let start = start.min(second_center) - margin;
        let end = screen_point(
            &editor.workspace.camera,
            editor.workspace.viewport,
            Vec3::ZERO,
        )
        .max(second_center)
            + margin;
        let press = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(
            &mut editor,
            vec![egui::Event::PointerMoved(start), press(start, true)],
        );
        frame(&mut editor, vec![egui::Event::PointerMoved(end)]);
        frame(&mut editor, vec![press(end, false)]);
        assert!(editor.is_selected(0) && editor.is_selected(1));
        assert_eq!(editor.document.scene.objects[0], scene.objects[0]);

        editor.workspace.center_pivot = true;
        editor.workspace.tool = Tool::Scale;
        frame(&mut editor, vec![]);
        let pivot = editor.gizmo_pivot().unwrap();
        assert_eq!(pivot.position, Vec3::new(1.0, 0.5, 0.0));
        let center = screen_point(
            &editor.workspace.camera,
            editor.workspace.viewport,
            pivot.position,
        );
        let start = center + egui::vec2(55.0, 0.0);
        let end = start + egui::vec2(60.0, 0.0);
        frame(
            &mut editor,
            vec![egui::Event::PointerMoved(start), press(start, true)],
        );
        frame(&mut editor, vec![egui::Event::PointerMoved(end)]);
        frame(&mut editor, vec![press(end, false)]);
        assert!(
            editor
                .gizmo_pivot()
                .unwrap()
                .position
                .distance(pivot.position)
                < 1e-5
        );
        for object in &editor.document.scene.objects {
            assert!(object.transform.scale.x > 1.2);
            assert_eq!(object.transform.scale.y, 1.0);
        }
    }
    #[test]
    fn a_viewport_drag_is_one_undo_transaction() {
        let scene = Scene {
            objects: vec![SceneObject {
                camera: None,
                pixel_perfect: None,
                circle_collider: None,
                capsule_collider: None,
                polygon_collider: None,
                edge_collider: None,
                platform_effector: None,
                trigger_zone: false,
                tag: String::new(),
                prefab_origin: None,
                prefab_source: None,
                sprite_image: None,
                audio_source: None,
                audio_listener: None,
                sprite_library: None,
                sprite_resolver: None,
                material: None,
                rust_scripts: vec![],
                collision_settings: None,
                physics_material: String::new(),
                components: vec![],
                light: None,
                embedded_assets: Default::default(),
                light_targets:None,
                body: None,
                force: None,
                grid: None,
                tilemap: None,
                parent: None,
                animation: None,
                animator: None,
                kind: Default::default(),
                active: true,
                name: "Sprite".into(),
                transform: Transform::default(),
                sprite: Sprite::solid(Vec2::ONE, [1.0; 4]),
                collider: None,
            }],
        };
        let mut editor = Editor::new(scene.clone(), "unused.ron");
        editor.workspace.drag = Some(DragEdit {
            before: scene.clone(),
            index: 0,
            start: Pos2::ZERO,
            axis: None,
            pivot: Vec3::ZERO,
            tool: Tool::Move,
        });
        for x in 0..50 {
            editor.document.scene.objects[0].transform.position.x = x as f32;
        }
        editor.finish_drag();
        assert!(editor.document.undo());
        assert_eq!(editor.document.scene, scene);
        assert!(!editor.document.undo());
    }
}
