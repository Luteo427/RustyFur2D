use super::*;
use crate::canvas::{CanvasImage2D, CanvasUpdate2D as Update};

type Handler = Box<dyn FnMut(usize, Update) + Send + Sync>;

#[derive(Default)]
pub(super) struct RebuildQueue {
    roots: Vec<usize>,
    graphics: Vec<(usize, bool, bool)>,
    observer: Option<Handler>,
    meshes: HashMap<usize, (CanvasImage2D, Rect, f32, egui::Mesh)>,
}

fn group(o: &SceneObject) -> bool {
    get!(o, HorizontalLayoutGroup).is_some()
        || get!(o, VerticalLayoutGroup).is_some()
        || get!(o, GridLayoutGroup).is_some()
        || get!(o, ScrollRect).is_some()
}

pub(super) fn controller(o: &SceneObject) -> bool {
    group(o)
        || get!(o, ContentSizeFitter).is_some_and(|f| f.enabled)
        || get!(o, AspectRatioFitter).is_some()
}

fn ancestors(scene: &Scene, index: usize) -> impl Iterator<Item = usize> + '_ {
    std::iter::successors(Some(index), |&i| scene.objects.get(i)?.parent).take(scene.objects.len())
}

pub(super) fn within(scene: &Scene, index: usize, root: usize) -> bool {
    ancestors(scene, index).any(|i| i == root)
}

fn active(scene: &Scene, i: usize) -> bool {
    scene.objects.get(i).is_some() && scene.active_in_hierarchy(i)
}

impl RebuildQueue {
    pub(super) fn pending(&self) -> bool {
        !self.roots.is_empty() || !self.graphics.is_empty()
    }
    fn notify(&mut self, i: usize, event: Update) {
        if let Some(callback) = &mut self.observer {
            callback(i, event);
        }
    }
    pub(super) fn placed(&mut self, i: usize, axis: usize) {
        self.notify(
            i,
            if axis == 0 {
                Update::PlaceHorizontal
            } else {
                Update::PlaceVertical
            },
        );
    }
    fn enqueue(&mut self, i: usize) {
        if !self.roots.contains(&i) {
            self.roots.push(i);
        }
    }
    pub(super) fn mesh(
        &self,
        i: usize,
        config: &CanvasImage2D,
        rect: Rect,
        scale: f32,
        id: egui::TextureId,
    ) -> Option<egui::Mesh> {
        let (old, bounds, s, mesh) = self.meshes.get(&i)?;
        if old != config || *bounds != rect || *s != scale {
            return None;
        }
        let mut mesh = mesh.clone();
        mesh.texture_id = id;
        Some(mesh)
    }
}

impl CanvasState {
    pub(in super::super) fn update_handler(&mut self, handler: Option<Handler>) {
        self.rebuild.observer = handler;
    }
    pub(in super::super) fn mark_layout(&mut self, scene: &Scene, i: usize, playing: bool) -> bool {
        if !active(scene, i) {
            return false;
        }
        let start = ancestors(scene, i)
            .skip(1)
            .take_while(|&p| group(&scene.objects[p]))
            .last()
            .unwrap_or(i);
        if !playing {
            for (j, o) in scene.objects.iter().enumerate() {
                if j != start && group(o) && active(scene, j) && within(scene, j, start) {
                    self.rebuild.enqueue(j);
                }
            }
        }
        if !controller(&scene.objects[start]) {
            return false;
        }
        self.rebuild.enqueue(start);
        true
    }
    pub(in super::super) fn dirty(
        &mut self,
        scene: &Scene,
        i: usize,
        event: Update,
        playing: bool,
    ) -> bool {
        if !active(scene, i) {
            return false;
        }
        let o = &scene.objects[i];
        if get!(o, Image).is_none()
            && get!(o, RawImage).is_none()
            && get!(o, TextMeshProUGUI).is_none()
        {
            return false;
        }
        match event {
            Update::LayoutDirty => {
                self.mark_layout(scene, i, playing);
            }
            Update::MaterialDirty | Update::VerticesDirty => {
                let queue = &mut self.rebuild.graphics;
                let index = queue.iter().position(|v| v.0 == i).unwrap_or_else(|| {
                    queue.push((i, false, false));
                    queue.len() - 1
                });
                queue[index].1 |= event == Update::VerticesDirty;
                queue[index].2 |= event == Update::MaterialDirty;
            }
            _ => return false,
        }
        self.rebuild.notify(i, event);
        true
    }

    pub(in super::super) fn immediate(
        &mut self,
        ctx: &egui::Context,
        viewport: Rect,
        frame: &CanvasFrame<'_>,
        start: usize,
    ) -> bool {
        let scene = frame.scene;
        if !active(scene, start) || !viewport.is_positive() {
            return false;
        }
        self.resolved_rects
            .retain(|&i, _| !within(scene, i, start) || active(scene, i));
        let Some((canvas_index, canvas)) =
            ancestors(scene, start).find_map(|i| get!(&scene.objects[i], Canvas).map(|c| (i, c)))
        else {
            return false;
        };
        if !canvas.enabled {
            return false;
        }
        let Some((_, scale)) = canvas_area(
            ctx,
            viewport,
            &scene.objects[canvas_index],
            canvas,
            canvas_index,
            frame.world,
            frame.entities,
            frame.camera,
        ) else {
            return false;
        };
        let mut children = HashMap::<usize, Vec<usize>>::new();
        for (i, o) in scene.objects.iter().enumerate() {
            if let Some(parent) = o.parent.filter(|_| o.active && get!(o, Canvas).is_none()) {
                children.entry(parent).or_default().push(i);
            }
        }
        let mut order = Vec::new();
        let mut stack = vec![(start, false)];
        while let Some((i, visited)) = stack.pop() {
            if visited {
                order.push(i);
                continue;
            }
            stack.push((i, true));
            if let Some(list) = children.get(&i) {
                stack.extend(list.iter().rev().map(|&child| (child, false)));
            }
        }
        for axis in 0..2 {
            let mut measured = HashMap::new();
            for &i in &order {
                let value = measure_node(
                    frame.root,
                    scene,
                    i,
                    ctx,
                    scale,
                    children.get(&i).map_or(&[], Vec::as_slice),
                    &measured,
                    self.resolved_rects.get(&i).copied().filter(|_| axis != 0),
                );
                measured.insert(i, value);
                if !controller(&scene.objects[i]) {
                    continue;
                }
                self.rebuild.notify(
                    i,
                    if axis == 0 {
                        Update::MeasureHorizontal
                    } else {
                        Update::MeasureVertical
                    },
                );
            }
            self.resolve_pass(
                frame.root,
                ctx,
                viewport,
                scene,
                frame.world,
                frame.entities,
                frame.camera,
                Some((start, axis, &measured)),
            );
        }
        self.resolved_rects.contains_key(&start)
    }

    pub(in super::super) fn flush_rebuilds(
        &mut self,
        ctx: &egui::Context,
        viewport: Rect,
        frame: &CanvasFrame<'_>,
    ) {
        if !viewport.is_positive() {
            return;
        }
        let scene = frame.scene;
        let mut roots = std::mem::take(&mut self.rebuild.roots);
        roots.sort_by_key(|&i| ancestors(scene, i).count());
        for start in roots {
            self.immediate(ctx, viewport, frame, start);
        }
        self.resolve_layout(
            frame.root,
            ctx,
            viewport,
            scene,
            frame.world,
            frame.entities,
            frame.camera,
        );
        for (i, vertices, material) in std::mem::take(&mut self.rebuild.graphics) {
            let Some(&(area, scale)) = self.resolved_rects.get(&i) else {
                continue;
            };
            let o = &scene.objects[i];
            if !get!(o, CanvasRenderer).is_some_and(|r| r.enabled) {
                continue;
            }
            let sprite = get!(o, Image);
            let image = sprite.or_else(|| get!(o, RawImage));
            if vertices {
                self.rebuild.meshes.remove(&i);
                if let Some(config) = image {
                    let id = egui::TextureId::default();
                    let tint = color(config.tint);
                    let mesh = if sprite.is_some()
                        && config.mode != crate::canvas::CanvasImageMode::Simple
                    {
                        config.mesh(
                            id,
                            area,
                            image_sprite_pixels(frame.root, config, ctx),
                            scale * canvas_reference_density(scene, i) / config.pixels_per_unit,
                            tint,
                        )
                    } else {
                        let mut mesh = egui::Mesh::with_texture(id);
                        let [x, y, u, v] = config.uv;
                        mesh.add_rect_with_uv(
                            area,
                            Rect::from_min_max(egui::pos2(x, y), egui::pos2(u, v)),
                            tint,
                        );
                        mesh
                    };
                    self.rebuild
                        .meshes
                        .insert(i, (config.clone(), area, scale, mesh));
                }
                if let Some(text) = get!(o, TextMeshProUGUI) {
                    text.preferred_size(ctx, None, None, scale);
                }
                self.rebuild.notify(i, Update::Geometry);
            }
            if material {
                if let Some(config) = image {
                    self.textures.remove(&frame.root.join(&config.path));
                    texture(&mut self.textures, ctx, frame.root, &config.path);
                }
                self.rebuild.notify(i, Update::Material);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::ObjectKind;
    use std::sync::{Arc, Mutex};

    fn editor_tree() -> Editor {
        let mut e = Editor::new(Scene { objects: vec![] }, "ui.ron");
        let mut canvas = e.new_scene_object(ObjectKind::Empty, "canvas");
        canvas.components.push(C::Canvas(Default::default()));
        let mut root = e.new_scene_object(ObjectKind::Empty, "root");
        root.parent = Some(0);
        root.components
            .push(C::HorizontalLayoutGroup(Default::default()));
        let mut sub = e.new_scene_object(ObjectKind::Empty, "sub");
        sub.parent = Some(1);
        sub.components
            .push(C::HorizontalLayoutGroup(Default::default()));
        let mut leaf = e.new_scene_object(ObjectKind::Empty, "image");
        leaf.parent = Some(2);
        leaf.components.push(C::CanvasRenderer(Default::default()));
        leaf.components.push(C::Image(Default::default()));
        e.document.scene.objects = vec![canvas, root, sub, leaf];
        e
    }

    #[test]
    fn dirty_notifications_and_rebuilds_follow_unity_editor_trace() {
        use Update::*;
        let mut editor = editor_tree();
        let trace = Arc::new(Mutex::new(Vec::new()));
        let sink = trace.clone();
        editor.set_canvas_update_handler(move |i, event| sink.lock().unwrap().push((i, event)));
        let take = || std::mem::take(&mut *trace.lock().unwrap());
        let world = hecs::World::new();
        let viewport = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320., 180.));
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            editor.document.scene.objects[3].active = true;
            editor.set_material_dirty(3);
            editor.set_vertices_dirty(3);
            editor.set_vertices_dirty(3);
            editor.set_layout_dirty(3);
            editor.set_layout_dirty(3);
            assert_eq!(
                take(),
                [
                    (3, MaterialDirty),
                    (3, VerticesDirty),
                    (3, VerticesDirty),
                    (3, LayoutDirty),
                    (3, LayoutDirty)
                ]
            );
            assert!(editor.force_rebuild_layout_immediate(2, ctx, viewport, &world));
            let local = [
                (2, MeasureHorizontal),
                (2, PlaceHorizontal),
                (2, MeasureVertical),
                (2, PlaceVertical),
            ];
            assert_eq!(take(), local);
            editor.force_update_canvases(ctx, viewport, &world);
            assert_eq!(
                take(),
                [
                    (2, MeasureHorizontal),
                    (1, MeasureHorizontal),
                    (1, PlaceHorizontal),
                    (2, PlaceHorizontal),
                    (2, MeasureVertical),
                    (1, MeasureVertical),
                    (1, PlaceVertical),
                    (2, PlaceVertical),
                    local[0],
                    local[1],
                    local[2],
                    local[3],
                    (3, Geometry),
                    (3, Material)
                ]
            );
            editor.force_update_canvases(ctx, viewport, &world);
            assert!(take().is_empty());
            editor.document.scene.objects[3].active = false;
            assert!(!editor.set_vertices_dirty(3));
            assert!(!editor.set_material_dirty(3));
            assert!(!editor.set_layout_dirty(3));
            assert!(!editor.mark_layout_for_rebuild(999));
            assert!(take().is_empty());
        });
    }

    #[test]
    fn normal_frame_drains_queue_and_rebinds_replaced_texture() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("panel.png");
        let mut editor = editor_tree();
        let scene = &mut editor.document.scene;
        let C::Image(image) = &mut scene.objects[3].components[1] else {
            panic!()
        };
        image.path = "panel.png".into();
        let world = hecs::World::new();
        let viewport = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320., 180.));
        let mut state = CanvasState::default();
        let mut events = Default::default();
        let ctx = egui::Context::default();
        for width in [24, 48] {
            image::RgbaImage::new(width, 12).save(&path).unwrap();
            state.dirty(scene, 3, Update::VerticesDirty, true);
            state.dirty(scene, 3, Update::MaterialDirty, true);
            state.dirty(scene, 3, Update::LayoutDirty, true);
            assert_eq!(state.rebuild.roots, [1]);
            let _ = ctx.run(Default::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    state.show(
                        ui,
                        viewport,
                        CanvasFrame {
                            scene,
                            root: dir.path(),
                            playing: true,
                            world: &world,
                            entities: &[],
                            camera: &editor.workspace.gameplay_camera,
                        },
                        &mut events,
                    );
                });
            });
            assert!(!state.rebuild.pending());
            let handle = state.textures[&path].as_ref().unwrap();
            assert_eq!(handle.size(), [width as usize, 12]);
            let (_, area, _, mesh) = &state.rebuild.meshes[&3];
            assert_eq!(mesh.vertices.len(), 4);
            assert_eq!(mesh.indices.len(), 6);
            assert_eq!(area.width(), width as f32);
            assert_eq!(mesh.vertices[0].pos, area.min);
        }
    }

    #[test]
    fn immediate_layout_leaves_sibling_bounds_untouched_until_flush() {
        let mut editor = editor_tree();
        let mut other = editor.new_scene_object(ObjectKind::Empty, "other");
        other.parent = Some(0);
        other.components.push(C::RectTransform(Default::default()));
        editor.document.scene.objects.push(other);
        let world = hecs::World::new();
        let viewport = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(320., 180.));
        let _ = egui::Context::default().run(Default::default(), |ctx| {
            editor.force_update_canvases(ctx, viewport, &world);
            let original = editor.canvas_relative_rect_bounds(0, Some(4)).unwrap().size;
            let C::RectTransform(rect) = &mut editor.document.scene.objects[4].components[0] else {
                panic!()
            };
            rect.size.x += 20.;
            assert!(editor.mark_layout_for_rebuild(3));
            assert!(editor.force_rebuild_layout_immediate(1, ctx, viewport, &world));
            assert_eq!(
                editor.canvas_relative_rect_bounds(0, Some(4)).unwrap().size,
                original
            );
            editor.force_update_canvases(ctx, viewport, &world);
            assert_eq!(
                editor.canvas_relative_rect_bounds(0, Some(4)).unwrap().size,
                original + Vec2::X * 20.
            );
        });
    }
}
