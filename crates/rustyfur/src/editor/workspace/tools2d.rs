use super::*;
use crate::{
    scene::ObjectKind,
    tiles::{Grid2D, Tile2D, TilePalette2D, TileRule2D, Tilemap2D},
};

fn physics_counts(ui: &mut egui::Ui, world: &hecs::World) {
    use crate::components::{
        CapsuleCollider2D, CircleCollider2D, EdgeCollider2D, PlatformEffector2D, PolygonCollider2D,
        Rigidbody2D, TriggerZone2D,
    };
    let bodies = world.query::<&Rigidbody2D>().iter().count();
    let triggers = world.query::<&TriggerZone2D>().iter().count();
    let boxes = world.query::<&Collider2D>().iter().count();
    let circles = world.query::<&CircleCollider2D>().iter().count();
    let capsules = world.query::<&CapsuleCollider2D>().iter().count();
    let polygons = world.query::<&PolygonCollider2D>().iter().count();
    let edges = world.query::<&EdgeCollider2D>().iter().count();
    let effectors = world.query::<&PlatformEffector2D>().iter().count();
    let tiles: usize = world
        .query::<&Tilemap2D>()
        .iter()
        .filter(|(_, map)| map.collider)
        .map(|(_, map)| map.cells.len())
        .sum();
    ui.label(format!("Physics 2D: {bodies} bodies, {boxes} boxes, {circles} circles, {capsules} capsules, {polygons} polygons, {edges} edge chains, {effectors} platform effectors, {triggers} trigger zones, {tiles} tile colliders"));
}

#[derive(Clone, Copy)]
pub(super) struct DeviceProfile {
    name: &'static str,
    pub width: u32,
    pub height: u32,
    safe_inset: [f32; 2],
}

impl DeviceProfile {
    pub fn aspect(self) -> f32 {
        self.width as f32 / self.height as f32
    }
}

const DEVICE_PROFILES: [DeviceProfile; 3] = [
    DeviceProfile {
        name: "Phone 20:9",
        width: 1080,
        height: 2400,
        safe_inset: [0.025, 0.065],
    },
    DeviceProfile {
        name: "Tablet 4:3",
        width: 1536,
        height: 2048,
        safe_inset: [0.035, 0.035],
    },
    DeviceProfile {
        name: "Desktop 16:9",
        width: 1920,
        height: 1080,
        safe_inset: [0., 0.],
    },
];

pub(super) struct DeviceSimulator {
    profile: usize,
    landscape: bool,
    preview: bool,
    safe_area: bool,
}

impl Default for DeviceSimulator {
    fn default() -> Self {
        Self {
            profile: 0,
            landscape: false,
            preview: false,
            safe_area: true,
        }
    }
}

impl DeviceSimulator {
    pub fn active_profile(&self) -> Option<DeviceProfile> {
        if !self.preview {
            return None;
        }
        let mut profile = DEVICE_PROFILES[self.profile];
        if self.landscape && profile.width < profile.height {
            std::mem::swap(&mut profile.width, &mut profile.height);
            profile.safe_inset.swap(0, 1);
        }
        Some(profile)
    }
}

struct AtlasPreview {
    path: PathBuf,
    texture: egui::TextureHandle,
    transparent: usize,
}

#[derive(Default)]
struct SpriteSheetPreview {
    image: Option<AtlasPreview>,
    error: Option<(PathBuf, String)>,
    region: [u32; 4],
    slice_start: Option<[u32; 2]>,
}

impl SpriteSheetPreview {
    fn load(
        &mut self,
        ctx: &egui::Context,
        path: PathBuf,
        decode: impl FnOnce() -> Result<crate::assets::TextureAsset>,
    ) {
        if self.image.as_ref().is_some_and(|image| image.path == path)
            || self
                .error
                .as_ref()
                .is_some_and(|(failed, _)| *failed == path)
        {
            return;
        }
        *self = Self::default();
        match decode() {
            Ok(asset) => {
                let size = [asset.width as usize, asset.height as usize];
                let limit = ctx.input(|input| input.max_texture_side);
                if size[0].max(size[1]) > limit {
                    self.error = Some((
                        path,
                        format!(
                            "Image exceeds the editor preview limit of {limit} pixels per side."
                        ),
                    ));
                    return;
                }
                let image = egui::ColorImage::from_rgba_unmultiplied(size, &asset.rgba);
                let transparent = asset
                    .rgba
                    .iter()
                    .skip(3)
                    .step_by(4)
                    .filter(|&&alpha| alpha == 0)
                    .count();
                self.region = [0, 0, asset.width, asset.height];
                self.image = Some(AtlasPreview {
                    path,
                    texture: ctx.load_texture("sprite_sheet", image, egui::TextureOptions::NEAREST),
                    transparent,
                });
            }
            Err(error) => self.error = Some((path, format!("{error:#}"))),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
enum BrushMode {
    #[default]
    Select,
    Paint,
    Erase,
    Pick,
}

#[derive(Default)]
pub(super) struct Tools2D {
    atlas: SpriteSheetPreview,
    sprite_image: SpriteSheetPreview,
    brush: Tile2D,
    category: String,
    label: String,
    palette: Vec<Tile2D>,
    palette_root: Option<PathBuf>,
    palette_path: PathBuf,
    palette_saved: Vec<Tile2D>,
    palette_drafts: std::collections::BTreeMap<PathBuf, Vec<Tile2D>>,
    rule_set: u16,
    mode: BrushMode,
    stroke: Option<TileStroke>,
    frame_times: std::collections::VecDeque<f32>,
}

struct TileStroke {
    before: Scene,
    object: usize,
    last_cell: [i32; 2],
}

impl Editor {
    fn ensure_tile_palette(&mut self) {
        let root = self.project_asset_root().to_owned();
        if self.workspace.tools_2d.palette_root.as_ref() != Some(&root) {
            use crate::project_data::ProjectAsset;
            let path = root.join(TilePalette2D::FILE_NAME);
            self.workspace.tools_2d.palette_root = Some(root);
            if let Err(error) = self.switch_tile_palette(path, false) {
                self.report(Err(error), "");
            }
        }
    }

    fn switch_tile_palette(&mut self, path: PathBuf, reload: bool) -> Result<()> {
        let tools = &mut self.workspace.tools_2d;
        if !reload && tools.palette_path == path {
            return Ok(());
        }
        let saved: TilePalette2D = crate::project_data::load_at(&path)?;
        if !reload
            && !tools.palette_path.as_os_str().is_empty()
            && tools.palette != tools.palette_saved
        {
            tools.palette_drafts.insert(
                tools.palette_path.clone(),
                std::mem::take(&mut tools.palette),
            );
        }
        tools.palette_saved = saved.0;
        let draft = tools.palette_drafts.remove(&path).filter(|_| !reload);
        tools.palette = draft.unwrap_or_else(|| tools.palette_saved.clone());
        tools.palette_path = path;
        Ok(())
    }

    pub(super) fn open_tile_palette(&mut self, path: &Path) -> Result<()> {
        let root = self.project_asset_root().canonicalize()?;
        anyhow::ensure!(
            path.canonicalize()?.starts_with(root) && path.is_file(),
            "Choose a tile palette inside Assets"
        );
        self.ensure_tile_palette();
        self.switch_tile_palette(path.to_owned(), false)?;
        self.show_panel(Panel::TilePalette);
        Ok(())
    }

    pub(super) fn clear_sprite_image_preview(&mut self) {
        self.workspace.tools_2d.sprite_image = SpriteSheetPreview::default();
    }

    pub(super) fn device_simulator_panel(&mut self, ui: &mut egui::Ui) {
        let device = &mut self.workspace.device_simulator;
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut device.preview, "Preview device");
            egui::ComboBox::from_id_salt("device_profile")
                .selected_text(DEVICE_PROFILES[device.profile].name)
                .show_ui(ui, |ui| {
                    for (i, profile) in DEVICE_PROFILES.iter().enumerate() {
                        ui.selectable_value(&mut device.profile, i, profile.name);
                    }
                });
            ui.checkbox(&mut device.landscape, "Landscape");
            ui.checkbox(&mut device.safe_area, "Safe area");
        });
        let Some(profile) = device.active_profile() else {
            ui.label("Enable the device preview to apply its aspect ratio to the Game view.");
            return;
        };
        let safe_area = device.safe_area;
        ui.label(format!(
            "{} × {} / aspect-ratio preview",
            profile.width, profile.height
        ));
        let (area, response) =
            ui.allocate_exact_size(ui.available_size().max(egui::vec2(1., 1.)), Sense::click());
        let rect = self.paint_game_preview(ui, area, &response, profile.aspect());
        if safe_area {
            let [x, y] = profile.safe_inset;
            let inner = rect.shrink2(egui::vec2(rect.width() * x, rect.height() * y));
            ui.painter().rect_stroke(
                inner,
                0.,
                Stroke::new(1_f32, Color32::LIGHT_GREEN),
                egui::StrokeKind::Inside,
            );
        }
    }

    pub(super) fn add_tilemap(&mut self) -> bool {
        let mut scene = self.document.scene.clone();
        let mut center = self.workspace.camera.target;
        center = center.floor();
        let grid = scene.objects.len();
        scene.objects.push(SceneObject {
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
            name: "Grid".into(),
            kind: ObjectKind::Empty,
            active: true,
            parent: None,
            animation: None,
            animator: None,
            transform: Transform::at(center.extend(0.)),
            sprite: Sprite::solid(Vec2::ONE, [1.; 4]),
            collider: None,
            grid: Some(Grid2D::default()),
            tilemap: None,
        });
        let mut map = scene.objects[grid].clone();
        map.name = "Tilemap".into();
        map.parent = Some(grid);
        map.grid = None;
        map.tilemap = Some(Tilemap2D::default());
        scene.objects.push(map);
        if self.apply_edit(scene) {
            self.select_only(Some(grid + 1));
            self.workspace.selected_asset = None;
            self.show_panel(Panel::TilePalette);
            return true;
        }
        false
    }

    pub(super) fn add_light(&mut self, global: bool) -> bool {
        let mut scene = self.document.scene.clone();
        let label = if global {
            "Global Light 2D"
        } else {
            "Point Light 2D"
        };
        scene.objects.push(SceneObject {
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
            name: format!("{label} {}", scene.objects.len() + 1),
            kind: ObjectKind::Empty,
            active: true,
            parent: None,
            animation: None,
            animator: None,
            grid: None,
            tilemap: None,
            collider: None,
            body: None,
            force: None,
            transform: Transform::at(self.workspace.camera.target.extend(0.)),
            sprite: Sprite::solid(Vec2::ONE, [1.; 4]),
            embedded_assets: Default::default(),
            light_targets:None,
            light: Some(crate::components::Light2D {
                global,
                intensity: if global { 0.35 } else { 1.0 },
                ..Default::default()
            }),
        });
        if self.apply_edit(scene) {
            self.select_only(Some(self.document.scene.objects.len() - 1));
            self.workspace.selected_asset = None;
            self.show_panel(Panel::Inspector);
            return true;
        }
        false
    }

    pub(super) fn lighting_panel(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        ui.add_enabled_ui(!self.workspace.playing, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Add Point Light").clicked() {
                    *changed |= self.add_light(false);
                }
                if ui.button("Add Global Light").clicked() {
                    *changed |= self.add_light(true);
                }
            });
        });
        ui.label("Select a light to edit it in Inspector.");
        let mut select = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (index, object) in self.document.scene.objects.iter().enumerate() {
                let Some(light) = object.light else {
                    continue;
                };
                let kind = if light.global { "Global" } else { "Point" };
                if ui
                    .selectable_label(
                        self.selected == Some(index),
                        format!("{} / {kind} / {:.2}", object.name, light.intensity),
                    )
                    .clicked()
                {
                    select = Some(index);
                }
            }
        });
        if let Some(index) = select {
            self.select_only(Some(index));
            self.workspace.selected_asset = None;
            self.show_panel(Panel::Inspector);
        }
    }

    fn load_atlas_preview(&mut self, ctx: &egui::Context) {
        let path = self.workspace.commands.asset_root().join("atlas.png");
        self.workspace.tools_2d.atlas.load(ctx, path.clone(), || {
            crate::assets::TextureAsset::load(path)
        });
    }

    pub(super) fn sprite_editor(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        self.ensure_tile_palette();
        let selected = self.selected.filter(|&i| {
            self.document
                .scene
                .objects
                .get(i)
                .is_some_and(|o| o.kind == ObjectKind::Sprite)
                && self.workspace.selected_asset.is_none()
        });
        let image = selected.and_then(|i| self.document.scene.objects[i].sprite_image.as_ref());
        let use_atlas = image.is_none();
        if let Some(image) = image {
            let root = self.workspace.commands.asset_root();
            let path = match self.texture_assets.resolve_sprite_path(root, image) {
                Ok(path) => path,
                Err(error) => {
                    ui.colored_label(Color32::LIGHT_RED, format!("{error:#}"));
                    return;
                }
            };
            self.workspace
                .tools_2d
                .sprite_image
                .load(ui.ctx(), path.clone(), || {
                    crate::assets::TextureAsset::load(path)
                });
        } else {
            self.load_atlas_preview(ui.ctx());
        }
        let tools = &mut self.workspace.tools_2d;
        let sheet = if use_atlas {
            &mut tools.atlas
        } else {
            &mut tools.sprite_image
        };
        if ui.button("Reload image").clicked() {
            *sheet = SpriteSheetPreview::default();
            if !use_atlas {
                self.workspace.reload_sprite_images = true;
            }
            return;
        }
        let Some(atlas) = &sheet.image else {
            if let Some((_, error)) = &sheet.error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            return;
        };
        ui.label(atlas.path.file_name().unwrap_or_default().to_string_lossy());
        let [width, height] = atlas.texture.size().map(|n| n as u32);
        ui.label("Drag on the image or enter a rectangle in pixels.");
        ui.horizontal_wrapped(|ui| {
            for (value, label) in sheet.region.iter_mut().zip(["X ", "Y ", "W ", "H "]) {
                ui.add(egui::DragValue::new(value).prefix(label));
            }
        });
        clamp_region(&mut sheet.region, width, height);
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            let can_edit = selected.is_some() && !self.workspace.playing;
            if ui
                .add_enabled(can_edit, egui::Button::new("Apply to sprite"))
                .clicked()
            {
                action = Some(false);
            }
            if ui
                .add_enabled(can_edit, egui::Button::new("Append animation frame"))
                .clicked()
            {
                action = Some(true);
            }
            if ui
                .add_enabled(use_atlas, egui::Button::new("Add to Tile Palette"))
                .clicked()
            {
                let tile = Tile2D {
                    uv: uv_region(sheet.region, width, height),
                    tint: [1.; 4],
                    rule: None,
                    ..Default::default()
                };
                if let Some(existing) = tools.palette.iter().find(|t| t.uv==tile.uv && t.tint==tile.tint && t.rule==tile.rule) {
                    tools.brush=*existing;
                } else {
                    match tile.with_new_asset_id() {
                        Ok(tile)=>{tools.palette.push(tile);tools.brush=tile;}
                        Err(error)=>log::error!("Creating tile palette asset: {error}"),
                    }
                }
            }
        });
        let size = egui::vec2(width as f32, height as f32);
        let available = ui.available_size().max(egui::vec2(1.0, 1.0));
        let factor = (available.x / size.x).min(available.y / size.y).min(12.);
        let (rect, response) = ui.allocate_exact_size(size * factor, Sense::click_and_drag());
        ui.painter().image(
            atlas.texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
        let to_pixel = |point: Pos2| {
            [
                ((point.x - rect.left()) / factor)
                    .floor()
                    .clamp(0., (width - 1) as f32) as u32,
                ((point.y - rect.top()) / factor)
                    .floor()
                    .clamp(0., (height - 1) as f32) as u32,
            ]
        };
        if response.drag_started() {
            sheet.slice_start = ui.input(|i| i.pointer.press_origin()).map(to_pixel);
        }
        if let Some(pointer) = response.interact_pointer_pos() {
            let end = to_pixel(pointer);
            if let Some(start) = sheet.slice_start {
                sheet.region = [
                    start[0].min(end[0]),
                    start[1].min(end[1]),
                    start[0].abs_diff(end[0]) + 1,
                    start[1].abs_diff(end[1]) + 1,
                ];
            } else if response.clicked() {
                sheet.region = [end[0], end[1], 1, 1];
            }
        }
        if !ui.input(|i| i.pointer.primary_down()) {
            sheet.slice_start = None;
        }
        let [x, y, w, h] = sheet.region;
        let highlight = Rect::from_min_size(
            rect.min + egui::vec2(x as f32, y as f32) * factor,
            egui::vec2(w as f32, h as f32) * factor,
        );
        ui.painter().rect_stroke(
            highlight,
            0.,
            Stroke::new(1.5_f32, Color32::LIGHT_GREEN),
            egui::StrokeKind::Inside,
        );

        if let (Some(index), Some(append)) = (selected, action) {
            let uv = uv_region(sheet.region, width, height);
            if append {
                *changed |= self.append_animation_frame(index, uv);
            } else {
                let mut next = self.document.scene.clone();
                next.objects[index].sprite.uv = uv;
                *changed |= self.apply_edit(next);
            }
        }
    }

    pub(super) fn sprite_library_panel(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        let Some(selected) = self
            .selected
            .filter(|&i| i < self.document.scene.objects.len())
        else {
            ui.label("Select an object in Hierarchy.");
            return;
        };
        let Some(owner) = self.document.scene.sprite_library_owner(selected) else {
            if ui
                .add_enabled(
                    !self.workspace.playing,
                    egui::Button::new("Add Sprite Library"),
                )
                .clicked()
            {
                let mut scene = self.document.scene.clone();
                scene.objects[selected].sprite_library = Some(Default::default());
                *changed |= self.apply_edit(scene);
            }
            return;
        };
        self.load_atlas_preview(ui.ctx());
        let tools = &mut self.workspace.tools_2d;
        let mut scene = self.document.scene.clone();
        let object = &mut scene.objects[owner];
        ui.heading(&object.name);
        let sprite_uv = object.sprite.uv;
        let atlas_uv = tools.atlas.image.as_ref().map(|atlas| {
            let [width, height] = atlas.texture.size().map(|value| value as u32);
            uv_region(tools.atlas.region, width, height)
        });
        let library = object
            .sprite_library
            .as_mut()
            .expect("Library owner has a library");
        let mut open_atlas = false;
        ui.add_enabled_ui(!self.workspace.playing, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut tools.category)
                        .hint_text("Category")
                        .desired_width(125.),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut tools.label)
                        .hint_text("Label")
                        .desired_width(125.),
                );
            });
            let category = tools.category.trim().to_owned();
            let label = tools.label.trim().to_owned();
            let valid = !category.is_empty() && !label.is_empty();
            ui.horizontal_wrapped(|ui| {
                open_atlas = ui.button("Choose region in Sprite Editor").clicked();
                if ui
                    .add_enabled(
                        valid && atlas_uv.is_some(),
                        egui::Button::new("Store atlas selection"),
                    )
                    .clicked()
                {
                    library
                        .categories
                        .entry(category.clone())
                        .or_default()
                        .insert(label.clone(), atlas_uv.unwrap());
                }
                if ui
                    .add_enabled(
                        valid && object.sprite_image.is_none(),
                        egui::Button::new("Store object UV"),
                    )
                    .clicked()
                {
                    library
                        .categories
                        .entry(category)
                        .or_default()
                        .insert(label, sprite_uv);
                }
            });
            let mut remove = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (category, entries) in &library.categories {
                    ui.strong(category);
                    for (label, uv) in entries {
                        ui.horizontal(|ui| {
                            if let Some(atlas) = &tools.atlas.image {
                                let [u, v, s, t] = *uv;
                                ui.add(
                                    egui::Image::new((atlas.texture.id(), egui::vec2(32., 32.)))
                                        .uv(Rect::from_min_max(egui::pos2(u, v), egui::pos2(s, t))),
                                );
                            }
                            if ui.button(label).clicked() {
                                tools.category.clone_from(category);
                                tools.label.clone_from(label);
                            }
                            if ui.button("Remove").clicked() {
                                remove = Some((category.clone(), label.clone()));
                            }
                        });
                    }
                }
            });
            if let Some((category, label)) = remove {
                library.remove_category_label(&category,&label,true);
            }
        });
        if open_atlas {
            self.show_panel(Panel::SpriteEditor);
        }
        if scene.objects[owner] != self.document.scene.objects[owner] {
            *changed |= self.apply_edit(scene);
        }
    }

    pub(super) fn sprite_library_fields(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        object: &mut SceneObject,
    ) {
        if object.sprite_library.is_some() {
            let action = egui::CollapsingHeader::new("Sprite Library")
                .show(ui, |ui| {
                    if ui.button("Open Sprite Library Editor").clicked() {
                        self.show_panel(Panel::SpriteLibrary);
                    }
                    ui.button("Remove Sprite Library").clicked()
                })
                .body_returned
                .unwrap_or_default();
            if action {
                object.sprite_library = None;
            }
        }
        if let Some(resolver) = &mut object.sprite_resolver {
            let library = self
                .document
                .scene
                .sprite_library_owner(index)
                .and_then(|i| self.document.scene.objects[i].sprite_library.as_ref());
            let action = egui::CollapsingHeader::new("Sprite Resolver")
                .default_open(true)
                .show(ui, |ui| {
                    if object.sprite_image.is_some() {
                        ui.label("Sprite Resolver uses the project atlas.");
                    } else if let Some(library) = library {
                        egui::ComboBox::from_id_salt("sprite_library_category")
                            .selected_text(&resolver.category)
                            .show_ui(ui, |ui| {
                                for (key, entries) in &library.categories {
                                    if ui
                                        .selectable_label(resolver.category == *key, key)
                                        .clicked()
                                    {
                                        resolver.category.clone_from(key);
                                        resolver.label =
                                            entries.keys().next().cloned().unwrap_or_default();
                                    }
                                }
                            });
                        if let Some(entries) = library.categories.get(&resolver.category) {
                            egui::ComboBox::from_id_salt("sprite_library_label")
                                .selected_text(&resolver.label)
                                .show_ui(ui, |ui| {
                                    for key in entries.keys() {
                                        ui.selectable_value(&mut resolver.label, key.clone(), key);
                                    }
                                });
                        }
                    } else {
                        ui.label("Add a Sprite Library to this object or a parent.");
                    }
                    ui.button("Remove Sprite Resolver").clicked()
                })
                .body_returned
                .unwrap_or_default();
            if action {
                object.sprite_resolver = None;
            }
        }
    }

    pub(super) fn atlas_analyzer(&mut self, ui: &mut egui::Ui) {
        self.load_atlas_preview(ui.ctx());
        let Some(atlas) = &self.workspace.tools_2d.atlas.image else {
            if let Some((_, error)) = &self.workspace.tools_2d.atlas.error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            return;
        };
        let [width, height] = atlas.texture.size();
        ui.label(atlas.path.display().to_string());
        ui.label(format!(
            "{width} x {height} pixels  /  {} bytes RGBA8",
            width * height * 4
        ));
        ui.label(format!(
            "Fully transparent pixels: {} ({:.1}%)",
            atlas.transparent,
            atlas.transparent as f32 * 100. / (width * height) as f32
        ));
        let scene = &self.document.scene;
        let sprites = scene
            .objects
            .iter()
            .filter(|o| o.kind == ObjectKind::Sprite)
            .count();
        let tiles = scene
            .objects
            .iter()
            .filter_map(|o| o.tilemap.as_ref())
            .map(|map| map.cells.len())
            .sum::<usize>();
        ui.label(format!(
            "Active scene references: {sprites} sprites, {tiles} tiles"
        ));
        if ui.button("Open Sprite Editor").clicked() {
            self.show_panel(Panel::SpriteEditor);
        }
    }

    pub(super) fn tile_palette(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        self.ensure_tile_palette();
        self.load_atlas_preview(ui.ctx());
        let target = self
            .selected
            .and_then(|i| self.document.scene.objects.get(i))
            .filter(|o| o.tilemap.is_some())
            .map(|o| o.name.clone());
        ui.horizontal_wrapped(|ui| {
            let root = self.project_asset_root();
            let active = &self.workspace.tools_2d.palette_path;
            let current = crate::assets::relative_asset_path(root, active).unwrap_or_default();
            let mut choice = None;
            egui::ComboBox::from_label("Palette")
                .selected_text(current)
                .show_ui(ui, |ui| {
                    for asset in self.workspace.tree.values().flatten().filter(|asset| {
                        !asset.directory
                            && asset.path.extension().is_some_and(|extension| {
                                extension.eq_ignore_ascii_case("rfpalette")
                            })
                    }) {
                        if ui
                            .selectable_label(asset.path == *active, &asset.name)
                            .clicked()
                        {
                            choice = Some(asset.path.clone());
                        }
                    }
                });
            if let Some(path) = choice {
                let result = self.open_tile_palette(&path);
                self.report(result, "Opened tile palette");
            }
            if ui
                .add_enabled(!self.workspace.playing, egui::Button::new("Create Tilemap"))
                .clicked()
            {
                *changed |= self.add_tilemap();
            }
            if ui.button("Sprite Editor").clicked() {
                self.show_panel(Panel::SpriteEditor);
            }
            if ui.button("Save Palette").clicked() {
                let palette = TilePalette2D(self.workspace.tools_2d.palette.clone());
                let path = &self.workspace.tools_2d.palette_path;
                let result = crate::assets::relative_asset_path(self.project_asset_root(), path)
                    .and_then(|_| crate::project_data::save_at(path, &palette));
                if result.is_ok() {
                    self.workspace.tools_2d.palette_saved = palette.0;
                }
                self.report(result, "Tile palette saved");
            }
            if ui.button("Reload Palette").clicked() {
                let path = self.workspace.tools_2d.palette_path.clone();
                let result = self.switch_tile_palette(path, true);
                self.report(result, "Reloaded tile palette");
            }
        });
        if let Some(index) = self
            .selected
            .filter(|_| target.is_some() && !self.workspace.playing)
        {
            let map = self.document.scene.objects[index].tilemap.as_ref().unwrap();
            let streamed = !map.chunks.is_empty();
            let label = if streamed {
                "Load all chunks for painting"
            } else {
                "Save tiles as streamed chunks"
            };
            if ui
                .add_enabled(streamed || !map.cells.is_empty(), egui::Button::new(label))
                .clicked()
            {
                let mut scene = self.document.scene.clone();
                let map = scene.objects[index].tilemap.as_mut().unwrap();
                let result = if streamed {
                    map.embed_chunks(self.project_asset_root())
                } else {
                    map.export_chunks(self.project_asset_root())
                };
                match result {
                    Ok(()) => *changed |= self.apply_edit(scene),
                    Err(error) => self.report(Err(error), ""),
                }
            }
        }
        let tools = &mut self.workspace.tools_2d;
        if let Some(target) = target {
            ui.label(target);
        } else {
            ui.label("Select a Tilemap in Hierarchy to paint.");
        }
        ui.horizontal_wrapped(|ui| {
            for (mode, name) in [
                (BrushMode::Select, "Select"),
                (BrushMode::Paint, "Paint"),
                (BrushMode::Erase, "Erase"),
                (BrushMode::Pick, "Pick"),
            ] {
                ui.selectable_value(&mut tools.mode, mode, name);
            }
        });
        ui.label("Use the left mouse button in Scene. Use the middle button to pan.");
        ui.horizontal(|ui| {
            ui.label("Brush tint");
            ui.color_edit_button_rgba_unmultiplied(&mut tools.brush.tint);
            if ui.button("Solid tile").clicked() {
                tools.brush = Tile2D::default();
            }
            if ui.button("Tile without sprite").clicked() {
                tools.brush = Tile2D {sprite_binding: crate::tiles::TileSpriteBinding2D::None, ..Default::default()};
            }
        });
        ui.collapsing("Brush tile flags", |ui| {
            let flags=&mut tools.brush.flags;
            ui.checkbox(&mut flags.lock_color,"Lock cell color");
            ui.checkbox(&mut flags.lock_transform,"Lock cell transform");
            ui.checkbox(&mut flags.instantiate_runtime_only,"Instantiate prefab only in Play mode");
            ui.checkbox(&mut flags.keep_game_object_runtime_only,"Keep prefab when tile is erased in Play mode");
        });
        let mut rule = tools.brush.rule.unwrap_or(0);
        if ui
            .add(egui::DragValue::new(&mut rule).prefix("Brush rule set "))
            .on_hover_text("0 paints a regular tile")
            .changed()
        {
            tools.brush.rule = (rule > 0).then_some(rule);
            if rule > 0 {
                tools.rule_set = rule;
            }
        }
        if let Some(atlas) = &tools.atlas.image {
            let texture = atlas.texture.id();
            ui.horizontal_wrapped(|ui| {
                for (index, tile) in tools.palette.iter().enumerate() {
                    let [x, y, u, v] = tile.uv;
                    let texture_img = egui::Image::new((texture, egui::vec2(32., 32.)))
                        .uv(Rect::from_min_max(egui::pos2(x, y), egui::pos2(u, v)));
                    if ui
                        .push_id(index, |ui| {
                            ui.add(egui::Button::image(texture_img).selected(*tile == tools.brush))
                        })
                        .inner
                        .clicked()
                    {
                        tools.brush = *tile;
                        tools.mode = BrushMode::Paint;
                    }
                }
            });
        }
        self.tile_rule_panel(ui, changed);
    }

    fn tile_rule_panel(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        let Some(index) = self
            .selected
            .filter(|&index| self.document.scene.objects[index].tilemap.is_some())
        else {
            return;
        };
        if self.workspace.playing {
            return;
        }
        let mut next = self.document.scene.clone();
        let grid = next.tile_grid(index);
        let map = next.objects[index]
            .tilemap
            .as_mut()
            .expect("Selected tilemap");
        let asset_root=self.project_asset_root().to_owned();
        let tools = &mut self.workspace.tools_2d;
        let mut edited = false;
        let tile_id=tools.brush.identity();
        let original=map.tile_prefabs.get(&tile_id).cloned();
        let mut chosen=original.clone();
        egui::ComboBox::from_label("Brush tile prefab")
            .selected_text(chosen.as_deref().unwrap_or("None"))
            .show_ui(ui,|ui|{
                ui.selectable_value(&mut chosen,None,"None");
                for asset in self.workspace.tree.values().flatten().filter(|a| !a.directory && a.path.extension().is_some_and(|ext|ext.eq_ignore_ascii_case("prefab"))) {
                    if let Ok(path)=crate::assets::relative_asset_path(&asset_root,&asset.path) {
                        ui.selectable_value(&mut chosen,Some(path.clone()),path);
                    }
                }
            });
        if chosen!=original {
            if let Some(path)=chosen {map.tile_prefabs.insert(tile_id,path);} else {map.tile_prefabs.remove(&tile_id);}
            edited=true;
        }
        egui::CollapsingHeader::new("Rule Tile variants").show(ui, |ui| {
            ui.add(
                egui::DragValue::new(&mut tools.rule_set)
                    .range(1..=u16::MAX)
                    .prefix("Rule set "),
            );
            let id = tools.rule_set.max(1);
            ui.weak(if grid.layout == crate::tiles::GridLayout2D::Hexagon {
                "Bits 0–5 go around the six axial neighbors"
            } else {
                "Bits 0–3 are +X, +Y, −X, −Y"
            });
            let maximum = if grid.layout == crate::tiles::GridLayout2D::Hexagon {
                63
            } else {
                15
            };
            if ui.button("Add Brush as Variant").clicked() {
                map.rules.entry(id).or_default().push(TileRule2D {
                    requires: 0,
                    excludes: 0,
                    variant: Tile2D {
                        rule: None,
                        ..tools.brush
                    },
                });
                edited = true;
            }
            if let Some(rules) = map.rules.get_mut(&id) {
                let mut slot = 0;
                rules.retain_mut(|rule| {
                    let keep = ui.horizontal_wrapped(|ui| {
                        let required = ui
                            .add(
                                egui::DragValue::new(&mut rule.requires)
                                    .range(0..=maximum)
                                    .prefix("Required mask "),
                            )
                            .changed();
                        if required {
                            rule.excludes &= !rule.requires;
                        }
                        let excluded = ui
                            .add(
                                egui::DragValue::new(&mut rule.excludes)
                                    .range(0..=maximum)
                                    .prefix("Excluded mask "),
                            )
                            .changed();
                        if excluded {
                            rule.requires &= !rule.excludes;
                        }
                        edited |= required || excluded;
                        if ui.small_button("Use Brush Appearance").clicked() {
                            rule.variant = Tile2D {
                                rule: None,
                                ..tools.brush
                            };
                            edited = true;
                        }
                        if ui.small_button("Override with Brush").clicked() {
                            let output = Tile2D { rule:None, ..tools.brush };
                            edited |= map.overrides.apply_rules(&[((id,slot),Some(output))]).is_ok();
                        }
                        if map.overrides.rule(id,slot).is_some() && ui.small_button("Clear Override").clicked() {
                            edited |= map.overrides.apply_rules(&[((id,slot),None)]).is_ok();
                        }
                        use crate::tiles::neighborhood::{RandomRuleTransform2D, RuleGrid, RuleSprite2D, RuleSymmetry, TileNeighborhood2D};
                        if ui.small_button("Add random brush sprite").clicked() {
                            let pattern = map.neighborhoods.entry((id,slot)).or_insert_with(|| TileNeighborhood2D {
                                use_rule_masks: true,
                                grid: if maximum == 63 { RuleGrid::HexPointTop } else { RuleGrid::Square },
                                ..Default::default()
                            });
                            pattern.random_sprites.push(RuleSprite2D { uv:tools.brush.uv, binding:tools.brush.sprite_binding });
                            pattern.random_transform.get_or_insert(RandomRuleTransform2D {symmetry:RuleSymmetry::Fixed, scale:0.5});
                            edited=true;
                        }
                        if let Some(pattern) = map.neighborhoods.get_mut(&(id,slot)) {
                            if !pattern.random_sprites.is_empty() {
                                ui.label(format!("{} random sprites",pattern.random_sprites.len()));
                                if ui.small_button("Remove last random sprite").clicked() {
                                    pattern.random_sprites.pop();
                                    edited=true;
                                }
                            }
                            if let Some(random) = &mut pattern.random_transform {
                                edited |= ui.add(egui::DragValue::new(&mut random.scale).prefix("Noise scale ").speed(0.01)).changed();
                                egui::ComboBox::from_id_salt(("tile variation",id,slot))
                                    .selected_text(format!("{:?}",random.symmetry)).show_ui(ui,|ui|{
                                        for mode in [RuleSymmetry::Fixed,RuleSymmetry::Rotated,RuleSymmetry::MirrorX,RuleSymmetry::MirrorY,RuleSymmetry::MirrorXY,RuleSymmetry::RotatedMirror] {
                                            edited |= ui.selectable_value(&mut random.symmetry,mode,format!("{mode:?}")).changed();
                                        }
                                    });
                            }
                        }
                        let remove = ui.small_button("Remove").clicked();
                        edited |= remove;
                        !remove
                    })
                    .inner;
                    if keep { slot += 1; } else {
                        map.overrides.remove_rule_slot(id,slot);
                        let old=std::mem::take(&mut map.neighborhoods);
                        map.neighborhoods=old.into_iter().filter(|(k,_)|*k!=(id,slot)).map(|((set,i),p)|{
                            ((set,if set==id && i>slot {i-1}else{i}),p)
                        }).collect();
                    }
                    keep
                });
            }
            if edited {map.update_rule_neighbor_positions(id);}
        });
        if edited {
            *changed |= self.apply_edit(next);
        }
    }

    pub(super) fn edit_tiles_in_scene(
        &mut self,
        ui: &egui::Ui,
        viewport: Rect,
        response: &egui::Response,
        changed: &mut bool,
    ) -> bool {
        let mode = self.workspace.tools_2d.mode;
        let Some(index) = self.selected.filter(|&i| {
            self.document
                .scene
                .objects
                .get(i)
                .is_some_and(|o| o.tilemap.is_some())
        }) else {
            return false;
        };
        if mode == BrushMode::Select || self.workspace.playing || self.modal_open() {
            return false;
        }
        let object = &self.document.scene.objects[index];
        if object
            .tilemap
            .as_ref()
            .is_some_and(|map| !map.chunks.is_empty())
        {
            return false;
        }
        let transform = object.transform.matrix();
        let grid = self.document.scene.tile_grid(index);
        let grid_pos = |point: Pos2| {
            let uv = Vec2::new(
                (point.x - viewport.left()) / viewport.width(),
                (point.y - viewport.top()) / viewport.height(),
            );
            let (origin, ray) = self
                .workspace
                .camera
                .ray(uv, viewport.width() / viewport.height());
            let inverse = transform.inverse();
            let origin = inverse.transform_point3(origin);
            let ray = inverse.transform_vector3(ray);
            if ray.z.abs() < 0.00001 {
                return None;
            }
            grid.cell_at((origin - ray * (origin.z / ray.z)).truncate())
        };
        let point = response
            .interact_pointer_pos()
            .or_else(|| response.hover_pos());
        let Some(cell) = point.filter(|p| viewport.contains(*p)).and_then(grid_pos) else {
            return true;
        };
        let camera = &self.workspace.camera;
        let polygon = grid
            .cell_vertices(cell)
            .map(|p| {
                let uv = camera.project(
                    transform.transform_point3(p.extend(0.)),
                    viewport.width() / viewport.height(),
                );
                viewport.min + egui::vec2(uv.x * viewport.width(), uv.y * viewport.height())
            })
            .collect();
        ui.painter()
            .with_clip_rect(viewport)
            .add(egui::Shape::closed_line(
                polygon,
                Stroke::new(2_f32, Color32::LIGHT_GREEN),
            ));
        let click = response.clicked_by(egui::PointerButton::Primary);
        if mode == BrushMode::Pick {
            if click {
                if let Some(tile) = object.tilemap.as_ref().and_then(|m| m.cells.get(&cell)) {
                    self.workspace.tools_2d.brush = *tile;
                    self.workspace.tools_2d.mode = BrushMode::Paint;
                }
            }
            return true;
        }
        let dragging = response.dragged_by(egui::PointerButton::Primary);
        if click || dragging {
            let tools = &mut self.workspace.tools_2d;
            if tools.stroke.is_none() {
                let start = ui
                    .input(|i| i.pointer.press_origin())
                    .and_then(grid_pos)
                    .unwrap_or(cell);
                tools.stroke = Some(TileStroke {
                    before: self.document.scene.clone(),
                    object: index,
                    last_cell: start,
                });
            }
            let stroke = tools.stroke.as_mut().expect("Tile stroke started");
            if stroke.object == index {
                let map = self.document.scene.objects[index]
                    .tilemap
                    .as_mut()
                    .expect("Selected Tilemap");
                *changed |= paint_cells(
                    map,
                    stroke.last_cell,
                    cell,
                    (mode == BrushMode::Paint).then_some(tools.brush),
                );
                stroke.last_cell = cell;
            }
        }
        true
    }

    pub(super) fn finish_tile_stroke(&mut self) {
        if let Some(stroke) = self.workspace.tools_2d.stroke.take() {
            let next = std::mem::replace(&mut self.document.scene, stroke.before);
            self.apply_edit(next);
        }
    }

    pub fn record_trigger_events(
        &mut self,
        world: &hecs::World,
        events: &[crate::physics::TriggerEvent2D],
    ) {
        use crate::physics::TriggerEventKind2D;
        let name = |entity| {
            world
                .get::<&String>(entity)
                .map_or_else(|_| format!("Entity {entity:?}"), |name| name.to_string())
        };
        for event in events {
            let kind = match event.kind {
                TriggerEventKind2D::Enter => "Enter",
                TriggerEventKind2D::Exit => "Exit",
            };
            self.push_physics_event(format!(
                "Trigger {kind}: {} → {}",
                name(event.trigger),
                name(event.other)
            ));
        }
    }

    pub fn record_collision_events(
        &mut self,
        world: &hecs::World,
        events: &[crate::physics::CollisionEvent2D],
    ) {
        use crate::physics::CollisionEventKind2D;
        let name = |entity| {
            world
                .get::<&String>(entity)
                .map_or_else(|_| format!("Entity {entity:?}"), |name| name.to_string())
        };
        for event in events
            .iter()
            .filter(|event| event.kind != CollisionEventKind2D::Stay)
        {
            let points = event
                .manifold
                .map(|m| format!(" ({} contact points)", m.points().len()))
                .unwrap_or_default();
            self.push_physics_event(format!(
                "Contact {:?}: {} <-> {}{}",
                event.kind,
                name(event.first),
                name(event.second),
                points
            ));
        }
    }

    fn push_physics_event(&mut self, event: String) {
        if self.workspace.trigger_events.len() == 64 {
            self.workspace.trigger_events.pop_front();
        }
        self.workspace.trigger_events.push_back(event);
    }

    pub(super) fn physics_panel(&mut self, ui: &mut egui::Ui, world: &hecs::World) {
        physics_counts(ui, world);
        ui.checkbox(&mut self.workspace.gizmos, "Scene gizmos");
        ui.separator();
        let scene = &self.document.scene;
        let mut selection = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::CollapsingHeader::new("Physics events")
                .default_open(true)
                .show(ui, |ui| {
                    if self.workspace.trigger_events.is_empty() {
                        ui.label("Enter and exit events appear here in Play Mode.");
                        return;
                    }
                    if ui.button("Clear events").clicked() {
                        self.workspace.trigger_events.clear();
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("trigger_events")
                        .max_height(150.0)
                        .show(ui, |ui| {
                            for event in self.workspace.trigger_events.iter().rev() {
                                ui.label(event);
                            }
                        });
                });
            ui.separator();
            let mut found = false;
            for (index, object) in scene.objects.iter().enumerate() {
                let mut components = Vec::new();
                if object.collider.is_some() {
                    components.push("Box");
                }
                if object.circle_collider.is_some() {
                    components.push("Circle");
                }
                if object.capsule_collider.is_some() {
                    components.push("Capsule");
                }
                if object.polygon_collider.is_some() {
                    components.push("Polygon");
                }
                if object.edge_collider.is_some() {
                    components.push("Edge");
                }
                if object.tilemap.as_ref().is_some_and(|map| map.collider) {
                    components.push("Tilemap");
                }
                if object.trigger_zone {
                    components.push("Trigger");
                }
                if let Some(effector) = object.platform_effector {
                    components.push(if effector.one_way {
                        "One-way platform"
                    } else {
                        "Platform effector"
                    });
                }
                if let Some(body) = object.body {
                    components.push(match body.body_type {
                        crate::components::BodyType2D::Static => "Static body",
                        crate::components::BodyType2D::Kinematic => "Kinematic body",
                        crate::components::BodyType2D::Dynamic => "Dynamic body",
                    });
                }
                if components.is_empty() {
                    continue;
                }
                found = true;
                ui.horizontal_wrapped(|ui| {
                    ui.push_id(index, |ui| {
                        let selected =
                            self.selected == Some(index) && self.workspace.selected_asset.is_none();
                        if ui.selectable_label(selected, &object.name).clicked() {
                            selection = Some(index);
                        }
                    });
                    ui.label(components.join(", "));
                    if !scene.active_in_hierarchy(index) {
                        ui.weak("Inactive");
                    }
                });
            }
            if !found {
                ui.label("No colliders or rigid bodies in this scene.");
            }
        });
        if let Some(index) = selection {
            self.select_only(Some(index));
            self.workspace.selected_asset = None;
            self.show_panel(Panel::Inspector);
        }
    }

    pub(super) fn profiler_panel(&mut self, ui: &mut egui::Ui, world: &hecs::World) {
        self.workspace.diagnostics.capture_render = true;
        if let Some(trace) = &self.workspace.diagnostics.trace {
            ui.label(format!(
                "CPU · UI {:.2} ms · Update {:.2} ms · Fixed {:.2} ms · Render/Present {:.2} ms",
                trace.cpu.ui_ms, trace.cpu.update_ms, trace.cpu.fixed_ms, trace.cpu.render_ms
            ));
            if let Some(gpu) = trace.gpu {
                let game = gpu
                    .game_ms
                    .map_or_else(|| "—".into(), |ms| format!("{ms:.2} ms"));
                ui.label(format!(
                    "GPU · Scene {:.2} ms · Game {game} · UI {:.2} ms",
                    gpu.scene_ms, gpu.ui_ms
                ));
            }
            ui.label(format!(
                "Render targets and vertex buffer: {:.2} MiB",
                trace.allocated_render_bytes as f64 / (1024.0 * 1024.0)
            ));
        }
        let samples = &self.workspace.tools_2d.frame_times;
        let mut ordered = samples.iter().copied().collect::<Vec<_>>();
        ordered.sort_by(f32::total_cmp);
        if let Some(median) = ordered.get(ordered.len() / 2) {
            ui.label(format!(
                "Frame interval: {median:.2} ms median / {} samples",
                ordered.len()
            ));
        }
        let sprites = world.query::<&Sprite>().iter().count();
        let cells: usize = world
            .query::<&Tilemap2D>()
            .iter()
            .map(|(_, map)| map.cells.len())
            .sum();
        ui.label(format!(
            "World: {} entities, {sprites} sprite renderers, {cells} tiles",
            world.len()
        ));
        physics_counts(ui, world);
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 100.), Sense::hover());
        ui.painter().rect_filled(rect, 2., Color32::from_gray(28));
        let peak = ordered.last().copied().unwrap_or(16.7).max(16.7);
        let n = samples.len().max(2) as f32;
        let points = samples
            .iter()
            .enumerate()
            .map(|(i, &ms)| {
                egui::pos2(
                    rect.left() + rect.width() * i as f32 / (n - 1.),
                    rect.bottom() - rect.height() * ms / peak,
                )
            })
            .collect::<Vec<_>>();
        if points.len() >= 2 {
            ui.painter().add(egui::Shape::line(
                points,
                Stroke::new(1.5_f32, Color32::LIGHT_GREEN),
            ));
        }
        ui.small(format!("Vertical range: 0 to {peak:.1} ms"));
    }

    pub(super) fn sample_frame_interval(&mut self, ctx: &egui::Context) {
        let ms = ctx.input(|i| i.unstable_dt) * 1000.;
        if !ms.is_finite() || ms <= 0. {
            return;
        }
        let samples = &mut self.workspace.tools_2d.frame_times;
        if samples.len() == 120 {
            samples.pop_front();
        }
        samples.push_back(ms);
    }
}

fn clamp_region(region: &mut [u32; 4], width: u32, height: u32) {
    region[0] = region[0].min(width - 1);
    region[1] = region[1].min(height - 1);
    region[2] = region[2].clamp(1, width - region[0]);
    region[3] = region[3].clamp(1, height - region[1]);
}

fn uv_region([x, y, w, h]: [u32; 4], width: u32, height: u32) -> [f32; 4] {
    [
        x as f32 / width as f32,
        y as f32 / height as f32,
        (x + w) as f32 / width as f32,
        (y + h) as f32 / height as f32,
    ]
}

fn paint_cells(map: &mut Tilemap2D, from: [i32; 2], to: [i32; 2], brush: Option<Tile2D>) -> bool {
    let delta = [to[0] - from[0], to[1] - from[1]];
    let steps = delta[0].abs().max(delta[1].abs());
    let mut changed = false;
    for n in 0..=steps {
        let t = n as f32 / steps.max(1) as f32;
        let cell = [
            from[0] + (delta[0] as f32 * t).round() as i32,
            from[1] + (delta[1] as f32 * t).round() as i32,
        ];
        changed |= map.set_tile(cell, brush).unwrap_or(false);
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sprite_resolver_uses_parent_library_and_updates_in_play() -> Result<()> {
        use crate::sprite_library::{update_sprite_resolvers, SpriteResolver2D};
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("library.ron");
        let mut editor = Editor::new(Scene { objects: vec![] }, &path);
        assert!(editor.add_object(ObjectKind::Empty, "Library"));
        assert!(editor.add_rectangle());
        let first = [0., 0., 0.125, 0.5];
        let second = [0.125, 0., 0.25, 0.5];
        let library = crate::sprite_library::SpriteLibrary2D {
            overrides:Default::default(),
            categories: [(
                "Character".into(),
                [("Idle".into(), first), ("Run".into(), second)].into(),
            )]
            .into(),
        };
        editor.document.scene.objects[0].sprite_library = Some(library);
        editor.document.scene.objects[1].parent = Some(0);
        editor.document.scene.objects[1].sprite_resolver = Some(SpriteResolver2D {
            category: "Character".into(),
            label: "Idle".into(),
        });
        editor.document.save()?;
        let scene = Scene::load(&path)?;
        let mut world = hecs::World::new();
        let entities = scene.spawn(&mut world);
        assert_eq!(world.get::<&Sprite>(entities[1])?.uv, first);
        world.get::<&mut SpriteResolver2D>(entities[1])?.label = "Run".into();
        update_sprite_resolvers(&world);
        assert_eq!(world.get::<&Sprite>(entities[1])?.uv, second);
        world.get::<&mut SpriteResolver2D>(entities[1])?.label = "Missing".into();
        update_sprite_resolvers(&world);
        assert_eq!(
            world.get::<&Sprite>(entities[1])?.uv,
            second
        );
        Ok(())
    }

    #[test]
    fn tile_palette_assigns_project_prefab_to_the_current_brush() -> Result<()> {
        use anyhow::Context;
        let project=tempfile::tempdir()?;
        let assets=project.path().join("assets");
        std::fs::create_dir(&assets)?;
        let mut editor=Editor::new(Scene{objects:vec![]},assets.join("main.ron"));
        editor.prepare_workspace();
        editor.add_rectangle();
        crate::prefab::PrefabAsset::capture(&editor.document.scene,0)?.save_new(assets.join("Plant.prefab"))?;
        editor.workspace.refresh_assets(&assets)?;
        assert!(editor.add_tilemap());
        let ctx=egui::Context::default();
        let frame=|editor:&mut Editor,events:Vec<egui::Event>|ctx.run(egui::RawInput{
            events, screen_rect:Some(Rect::from_min_size(Pos2::ZERO,egui::vec2(1000.,1000.))),..Default::default()
        },|ctx| {egui::CentralPanel::default().show(ctx,|ui|editor.tile_palette(ui,&mut false));});
        let label=|out:&egui::FullOutput,name:&str|out.shapes.iter().find_map(|s|match &s.shape{
            egui::epaint::Shape::Text(t) if t.galley.job.text==name => Some(t.visual_bounding_rect().center()), _=>None,
        });
        let click=|e:&mut Editor,pos|{
            for pressed in [true,false] {frame(e,vec![egui::Event::PointerMoved(pos),egui::Event::PointerButton{pos,button:egui::PointerButton::Primary,pressed,modifiers:Default::default()}]);}
        };
        frame(&mut editor,vec![]);
        let out=frame(&mut editor,vec![]);
        click(&mut editor,label(&out,"None").context("Missing prefab selector")?);
        let out=frame(&mut editor,vec![]);
        click(&mut editor,label(&out,"Plant.prefab").context("Missing prefab menu item")?);
        let index=editor.selected.unwrap();
        assert_eq!(editor.document.scene.objects[index].tilemap.as_ref().unwrap().tile_prefabs.get(&editor.workspace.tools_2d.brush.identity()).map(String::as_str),Some("Plant.prefab"));
        Ok(())
    }

    #[test]
    fn switching_named_tile_palettes_preserves_each_unsaved_draft() -> Result<()> {
        let project = tempfile::tempdir()?;
        let root = project.path().join("assets");
        std::fs::create_dir(&root)?;
        let ground = root.join("Ground.rfpalette");
        let props = root.join("Props.rfpalette");
        let tile = Tile2D::default();
        crate::project_data::save_at(&ground, &TilePalette2D(vec![tile]))?;
        crate::project_data::save_at(&props, &TilePalette2D::default())?;
        let mut editor = Editor::new(Scene { objects: vec![] }, root.join("main.ron"));
        editor.prepare_workspace();
        editor.open_tile_palette(&ground)?;
        assert_eq!(editor.workspace.tools_2d.palette, [tile]);
        editor.workspace.tools_2d.palette.push(tile);
        editor.open_tile_palette(&props)?;
        assert!(editor.workspace.tools_2d.palette.is_empty());
        editor.open_tile_palette(&ground)?;
        assert_eq!(editor.workspace.tools_2d.palette, [tile, tile]);
        editor.switch_tile_palette(ground, true)?;
        assert_eq!(editor.workspace.tools_2d.palette, [tile]);
        Ok(())
    }

    #[test]
    fn tile_palette_paints_through_scene_viewport_click() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("test.ron");
        let mut editor = Editor::new(Scene { objects: vec![] }, &path);
        assert!(editor.add_tilemap());
        // Keep the viewport unobstructed and select the exact mode exposed by Tile Palette.
        editor.workspace.pending_panels.clear();
        editor.workspace.tools_2d.mode = BrushMode::Paint;
        let mut world = hecs::World::new();
        editor.rebuild(&mut world);
        let mut camera = Camera::default();
        let ctx = egui::Context::default();
        let mut frame = |editor: &mut Editor, events| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(1280., 800.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| editor.show(ctx, &mut world, &mut camera));
        };
        frame(&mut editor, vec![]);
        frame(&mut editor, vec![]);
        let rect = editor.workspace.viewport;
        let uv = editor
            .workspace
            .camera
            .project(glam::vec3(0.5, 0.5, 0.), rect.width() / rect.height());
        let point = rect.min + egui::vec2(uv.x * rect.width(), uv.y * rect.height());
        let button = |pressed| egui::Event::PointerButton {
            pos: point,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        frame(&mut editor, vec![egui::Event::PointerMoved(point)]);
        frame(&mut editor, vec![button(true)]);
        frame(&mut editor, vec![button(false)]);
        let map = editor.document.scene.objects[1].tilemap.as_ref().unwrap();
        assert!(map.cells.contains_key(&[0, 0]));
        assert!(editor.document.undo());
        assert!(editor.document.scene.objects[1]
            .tilemap
            .as_ref()
            .unwrap()
            .cells
            .is_empty());
        Ok(())
    }

    #[test]
    fn tilemap_strokes_roundtrip_and_follow_parent_grid() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let path = temp.path().join("tiles.ron");
        let mut editor = Editor::new(Scene { objects: vec![] }, &path);
        assert!(editor.add_tilemap());
        let grid = Grid2D {
            cell_size: Vec2::new(2., 3.),
            ..Default::default()
        };
        editor.document.scene.objects[0].grid = Some(grid);
        let before = editor.document.scene.clone();
        let map = editor.document.scene.objects[1].tilemap.as_mut().unwrap();
        map.collider = true;
        assert!(paint_cells(map, [-2, 0], [2, 0], Some(Tile2D::default())));
        editor.workspace.tools_2d.stroke = Some(TileStroke {
            before,
            object: 1,
            last_cell: [2, 0],
        });
        editor.finish_tile_stroke();
        assert_eq!(editor.document.undo.len(), 2);
        editor.document.save()?;

        let loaded = Scene::load(&path)?;
        let mut world = hecs::World::new();
        let entities = loaded.spawn(&mut world);
        let (_, map) = world.query_one_mut::<(&Grid2D, &Tilemap2D)>(entities[1])?;
        assert_eq!(map.cells.len(), 5);
        assert_eq!(loaded.tile_grid(1), grid);
        let obstacles = crate::physics::static_obstacles(&world, entities[0]);
        let position = crate::physics::move_and_slide(
            Vec2::new(0., 4.),
            Collider2D {
                half_extents: Vec2::splat(0.25),
            },
            Vec2::new(0., -6.),
            &obstacles,
        );
        assert_eq!(position, Vec2::new(0., 3.25));
        assert!(editor.document.undo());
        assert!(editor.document.scene.objects[1]
            .tilemap
            .as_ref()
            .unwrap()
            .cells
            .is_empty());
        Ok(())
    }
}
