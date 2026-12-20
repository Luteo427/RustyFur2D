use super::*;
use crate::components::{Animation, BodyType2D, Rigidbody2D};
use crate::object_components::ObjectComponentKind;
use crate::scene::ObjectKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ComponentKind {
    Transform,
    Camera,
    AudioSource,
    AudioListener,
    PixelPerfectCamera,
    SpriteRenderer,
    Animator,
    BoxCollider2D,
    CircleCollider2D,
    CapsuleCollider2D,
    PolygonCollider2D,
    EdgeCollider2D,
    PlatformEffector2D,
    TriggerZone2D,
    Rigidbody2D,
    ConstantForce2D,
    Grid,
    Tilemap,
    TilemapRenderer,
    TilemapCollider2D,
    Light2D,
    SpriteLibrary,
    SpriteResolver,
    Native(ObjectComponentKind),
}

use ComponentKind::*;

#[derive(Clone, Copy)]
struct Component {
    kind: ComponentKind,
    name: &'static str,
    reference: &'static str,
    details: &'static str,
}

const COMPONENTS: &[Component] = &[
    Component {
        kind: Transform,
        name: "Transform",
        reference: "Transform",
        details: "Required. Position, rotation and scale.",
    },
    Component {
        kind: Camera,
        name: "Camera",
        reference: "Camera",
        details: "Orthographic Game view camera.",
    },
    Component {
        kind: PixelPerfectCamera,
        name: "Pixel Perfect Camera",
        reference: "PixelPerfectCamera",
        details: "Aligns the view to the pixel grid at integer zoom. Adds a Camera if needed.",
    },
    Component {
        kind: AudioSource,
        name: "Audio Source",
        reference: "AudioSource",
        details: "Plays WAV, OGG or MP3 in the scene with optional 2D spatial audio.",
    },
    Component {
        kind: AudioListener,
        name: "Audio Listener",
        reference: "AudioListener",
        details: "Sets where the scene is heard. The active listener with the highest priority is used.",
    },
    Component {
        kind: SpriteRenderer,
        name: "Sprite Renderer",
        reference: "SpriteRenderer",
        details: "Renders a sprite from the project atlas.",
    },
    Component {
        kind: Animator,
        name: "Animator",
        reference: "Animator",
        details: "Plays named sprite clips and switches between them. Edit frames in Animation.",
    },
    Component {
        kind: BoxCollider2D,
        name: "Box Collider 2D",
        reference: "BoxCollider2D",
        details: "Axis-aligned rectangular collision shape.",
    },
    Component {
        kind: CircleCollider2D,
        name: "Circle Collider 2D",
        reference: "CircleCollider2D",
        details: "Solid circle with a radius and offset in world units.",
    },
    Component {
        kind: CapsuleCollider2D,
        name: "Capsule Collider 2D",
        reference: "CapsuleCollider2D",
        details: "Solid horizontal or vertical capsule with a configurable radius, length and offset.",
    },
    Component {
        kind: PolygonCollider2D,
        name: "Polygon Collider 2D",
        reference: "PolygonCollider2D",
        details: "Solid simple polygon with editable points in local space. Supports concave contours.",
    },
    Component {
        kind: EdgeCollider2D,
        name: "Edge Collider 2D",
        reference: "EdgeCollider2D",
        details: "Open chain of two-sided collision segments, with editable points.",
    },
    Component {
        kind: PlatformEffector2D,
        name: "Platform Effector 2D",
        reference: "PlatformEffector2D",
        details: "One-way top contact for Box and Edge colliders on this object. Adds a Box Collider 2D if neither is attached.",
    },
    Component {
        kind: TriggerZone2D,
        name: "Trigger Zone 2D",
        reference: "",
        details: "Makes this object's colliders report enter and exit events. Adds a Box Collider 2D if needed.",
    },
    Component {
        kind: Rigidbody2D,
        name: "Rigidbody 2D",
        reference: "Rigidbody2D",
        details: "Static, kinematic or dynamic translation in the XY plane.",
    },
    Component {
        kind: ConstantForce2D,
        name: "Constant Force 2D",
        reference: "ConstantForce2D",
        details: "Applies force to a dynamic body. Adds a Rigidbody 2D if needed.",
    },
    Component {
        kind: Grid,
        name: "Grid",
        reference: "Grid",
        details: "Sets rectangular grid spacing for Tilemap cells.",
    },
    Component {
        kind: Tilemap,
        name: "Tilemap",
        reference: "Tilemap",
        details: "Stores tiles edited in the Tile Palette.",
    },
    Component {
        kind: TilemapRenderer,
        name: "Tilemap Renderer",
        reference: "TilemapRenderer",
        details: "Draws Tilemap cells. Adds a Tilemap if needed.",
    },
    Component {
        kind: TilemapCollider2D,
        name: "Tilemap Collider 2D",
        reference: "TilemapCollider2D",
        details: "Per-cell collisions. Adds a Tilemap if needed. Requires a static or kinematic body when a body is attached.",
    },
    Component {
        kind: Light2D,
        name: "Light 2D",
        reference: "Light2D",
        details: "Global or point lighting for sprites.",
    },
    Component {
        kind: SpriteLibrary,
        name: "Sprite Library",
        reference: "SpriteLibrary",
        details: "Groups sprite atlas regions by category and label.",
    },
    Component {
        kind: SpriteResolver,
        name: "Sprite Resolver",
        reference: "SpriteResolver",
        details: "Selects a sprite by category and label. Requires Sprite Renderer.",
    },
];

const REFERENCE: &str = include_str!("component_reference.tsv");

fn components() -> impl Iterator<Item = Component> {
    COMPONENTS
        .iter()
        .copied()
        .chain(ObjectComponentKind::ALL.iter().map(|&kind| {
            let (reference, name, _, details) = kind.metadata();
            Component {
                kind: Native(kind),
                name,
                reference: if kind == ObjectComponentKind::LegacyAnimation { "Animation" } else { reference },
                details,
            }
        }))
}

fn reference_entries() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    REFERENCE.lines().filter_map(|line| {
        let (category, entry) = line.split_once('\t')?;
        let (name, description) = entry.split_once('\t')?;
        Some((category, name, description))
    })
}

impl ComponentKind {
    fn is_attached(self, object: &SceneObject) -> bool {
        match self {
            Transform => true,
            Camera => object.camera_height().is_some(),
            AudioSource => object.audio_source.is_some(),
            AudioListener => object.audio_listener.is_some(),
            PixelPerfectCamera => object.pixel_perfect.is_some(),
            SpriteRenderer => object.kind == ObjectKind::Sprite,
            Animator => object.animation.is_some() || object.animator.is_some(),
            BoxCollider2D => object.collider.is_some(),
            CircleCollider2D => object.circle_collider.is_some(),
            CapsuleCollider2D => object.capsule_collider.is_some(),
            PolygonCollider2D => object.polygon_collider.is_some(),
            EdgeCollider2D => object.edge_collider.is_some(),
            PlatformEffector2D => object.platform_effector.is_some(),
            TriggerZone2D => object.trigger_zone,
            Rigidbody2D => object.body.is_some(),
            ConstantForce2D => object.force.is_some(),
            Grid => object.grid.is_some(),
            Tilemap => object.tilemap.is_some(),
            TilemapRenderer => object.tilemap.as_ref().is_some_and(|t| t.renderer_enabled),
            TilemapCollider2D => object.tilemap.as_ref().is_some_and(|t| t.collider),
            Light2D => object.light.is_some(),
            SpriteLibrary => object.sprite_library.is_some(),
            SpriteResolver => object.sprite_resolver.is_some(),
            Native(kind) => object
                .components
                .iter()
                .any(|component| component.kind() == kind),
        }
    }

    fn attach_disabled(self, object: &SceneObject) -> Option<&'static str> {
        if self.is_attached(object) {
            return Some("Already attached");
        }
        match self {
            TilemapCollider2D
                if object
                    .body
                    .is_some_and(|body| body.body_type == BodyType2D::Dynamic) =>
            {
                Some("Set Rigidbody 2D to Static or Kinematic first.")
            }
            _ => None,
        }
    }

    fn attach(self, object: &mut SceneObject) -> bool {
        if self.attach_disabled(object).is_some() {
            return false;
        }
        match self {
            Transform => return false,
            Camera => object.set_camera_height(Some(18.0)),
            AudioSource => object.audio_source = Some(Default::default()),
            AudioListener => object.audio_listener = Some(Default::default()),
            PixelPerfectCamera => {
                if object.camera_height().is_none() {
                    object.set_camera_height(Some(18.0));
                }
                object.pixel_perfect = Some(16);
            }
            SpriteRenderer => set_renderer(object, ObjectKind::Sprite),
            Animator => {
                set_renderer(object, ObjectKind::Sprite);
                object.animator = Animation::new(vec![object.sprite.uv], 0.12)
                    .map(crate::animation::Animator2D::from_clip)
                    .ok();
            }
            BoxCollider2D => {
                object.collider = Some(Collider2D {
                    half_extents: object.sprite.size
                        * object.transform.scale.truncate().abs()
                        * 0.5,
                });
            }
            CircleCollider2D => {
                let size = object.sprite.size * object.transform.scale.truncate().abs();
                object.circle_collider = Some(crate::components::CircleCollider2D {
                    radius: size.min_element() * 0.5,
                    offset: Vec2::ZERO,
                });
            }
            CapsuleCollider2D => {
                // Follow the longer side of the sprite when fitting the initial shape.
                use crate::components::CapsuleDirection2D;
                let size = object.sprite.size * object.transform.scale.truncate().abs();
                let direction = if size.x > size.y {
                    CapsuleDirection2D::Horizontal
                } else {
                    CapsuleDirection2D::Vertical
                };
                object.capsule_collider = Some(crate::components::CapsuleCollider2D {
                    radius: size.min_element() * 0.5,
                    half_segment: (size.max_element() - size.min_element()) * 0.5,
                    direction,
                    offset: Vec2::ZERO,
                });
            }
            PolygonCollider2D => {
                let half =
                    (object.sprite.size * 0.5).clamp(Vec2::splat(0.01), Vec2::splat(10_000.0));
                object.polygon_collider = Some(crate::components::PolygonCollider2D {
                    extra_paths: Vec::new(),
                    no_paths: false,
                    points: vec![
                        -half,
                        Vec2::new(half.x, -half.y),
                        half,
                        Vec2::new(-half.x, half.y),
                    ],
                });
            }
            EdgeCollider2D => {
                let half = (object.sprite.size.x * 0.5).clamp(0.01, 10_000.0);
                object.edge_collider = Some(crate::components::EdgeCollider2D {
                    radius: 0.,
                    points: vec![Vec2::new(-half, 0.0), Vec2::new(half, 0.0)],
                });
            }
            PlatformEffector2D => {
                if object.collider.is_none() && object.edge_collider.is_none() {
                    BoxCollider2D.attach(object);
                }
                object.platform_effector = Some(Default::default());
            }
            TriggerZone2D => {
                if !object.has_collision_geometry() {
                    BoxCollider2D.attach(object);
                }
                object.trigger_zone = true;
            }
            Rigidbody2D => add_body(object),
            ConstantForce2D => {
                add_body(object);
                object.force = Some(Default::default());
            }
            Grid => object.grid = Some(Default::default()),
            Tilemap => {
                object.tilemap = Some(crate::tiles::Tilemap2D {
                    renderer_enabled: false,
                    ..Default::default()
                });
            }
            TilemapRenderer | TilemapCollider2D => {
                let tilemap = object
                    .tilemap
                    .get_or_insert_with(|| crate::tiles::Tilemap2D {
                        renderer_enabled: false,
                        ..Default::default()
                    });
                if self == TilemapRenderer {
                    tilemap.renderer_enabled = true;
                } else {
                    tilemap.collider = true;
                }
            }
            Light2D => object.light = Some(Default::default()),
            SpriteLibrary => object.sprite_library = Some(Default::default()),
            SpriteResolver => {
                set_renderer(object, ObjectKind::Sprite);
                object.sprite_resolver = Some(Default::default());
            }
            Native(kind) => {
                if kind.metadata().2 == "Audio" && kind != ObjectComponentKind::AudioReverbZone {
                    object.audio_source.get_or_insert_with(Default::default);
                }
                if kind.metadata().2 == "Joints 2D" {
                    add_body(object);
                }
                if kind == ObjectComponentKind::Canvas {
                    Native(ObjectComponentKind::GraphicRaycaster).attach(object);
                }
                if kind == ObjectComponentKind::ParticleSystem {
                    Native(ObjectComponentKind::ParticleSystemRenderer).attach(object);
                }
                if matches!(
                    kind,
                    ObjectComponentKind::SpriteShapeController
                        | ObjectComponentKind::SpriteShapeRenderer
                ) {
                    Native(ObjectComponentKind::SplineContainer).attach(object);
                }
                if kind == ObjectComponentKind::SpriteShapeController {
                    Native(ObjectComponentKind::SpriteShapeRenderer).attach(object);
                }
                if kind == ObjectComponentKind::CinemachineSplineDolly {
                    Native(ObjectComponentKind::CinemachineCamera).attach(object);
                }
                if matches!(
                    kind,
                    ObjectComponentKind::CCDSolver2D
                        | ObjectComponentKind::FabrikSolver2D
                        | ObjectComponentKind::LimbSolver2D
                ) {
                    Native(ObjectComponentKind::IKManager2D).attach(object);
                }
                if kind == ObjectComponentKind::IKManager2D {
                    Native(ObjectComponentKind::SpriteSkin).attach(object);
                }
                if kind == ObjectComponentKind::SpriteSkin {
                    SpriteRenderer.attach(object);
                }
                if kind == ObjectComponentKind::UniversalAdditionalCameraData
                    && object.camera_height().is_none()
                {
                    Camera.attach(object);
                }
                if kind == ObjectComponentKind::UIDocument {
                    Native(ObjectComponentKind::Canvas).attach(object);
                    Native(ObjectComponentKind::PanelRenderer).attach(object);
                }
                if kind == ObjectComponentKind::PlayerInput {
                    add_body(object);
                }
                if kind == ObjectComponentKind::NetworkManager {
                    Native(ObjectComponentKind::UnityTransport).attach(object);
                }
                if kind == ObjectComponentKind::ScriptMachine {
                    Native(ObjectComponentKind::Variables).attach(object);
                }
                if kind == ObjectComponentKind::StudioEventEmitter {
                    AudioSource.attach(object);
                }
                if kind == ObjectComponentKind::VideoPlayer {
                    SpriteRenderer.attach(object);
                }
                if matches!(
                    kind,
                    ObjectComponentKind::NetworkTransform
                        | ObjectComponentKind::AnticipatedNetworkTransform
                        | ObjectComponentKind::NetworkAnimator
                        | ObjectComponentKind::NetworkRigidbody2D
                ) {
                    Native(ObjectComponentKind::NetworkObject).attach(object);
                }
                if matches!(
                    kind,
                    ObjectComponentKind::Image
                        | ObjectComponentKind::RawImage
                        | ObjectComponentKind::TextMeshProUGUI
                ) {
                    Native(ObjectComponentKind::CanvasRenderer).attach(object);
                }
                match kind {
                    ObjectComponentKind::LocalizeStringEvent => {
                        Native(ObjectComponentKind::TextMeshProUGUI).attach(object);
                    }
                    ObjectComponentKind::LocalizeStringListEvent => {
                        Native(ObjectComponentKind::TMP_Dropdown).attach(object);
                    }
                    ObjectComponentKind::LocalizeSpriteEvent => {
                        SpriteRenderer.attach(object);
                    }
                    ObjectComponentKind::LocalizeTextureEvent => {
                        if !Native(ObjectComponentKind::Image).is_attached(object)
                            && !Native(ObjectComponentKind::RawImage).is_attached(object)
                        {
                            Native(ObjectComponentKind::RawImage).attach(object);
                        }
                    }
                    ObjectComponentKind::LocalizeAudioClipEvent => {
                        AudioSource.attach(object);
                    }
                    _ => {}
                }
                object.components.push(kind.create());
            }
        }
        true
    }

    fn remove(self, object: &mut SceneObject) {
        match self {
            Transform => {}
            Camera => object.set_camera_height(None),
            AudioSource => object.audio_source = None,
            AudioListener => object.audio_listener = None,
            PixelPerfectCamera => object.pixel_perfect = None,
            SpriteRenderer => {
                object.kind = ObjectKind::Empty;
                object.animation = None;
                object.animator = None;
                object.sprite_resolver = None;
            }
            Animator => {
                object.animation = None;
                object.animator = None;
            }
            BoxCollider2D => object.collider = None,
            CircleCollider2D => object.circle_collider = None,
            CapsuleCollider2D => object.capsule_collider = None,
            PolygonCollider2D => object.polygon_collider = None,
            EdgeCollider2D => object.edge_collider = None,
            PlatformEffector2D => object.platform_effector = None,
            TriggerZone2D => object.trigger_zone = false,
            Rigidbody2D => {
                object.body = None;
                object.force = None;
            }
            ConstantForce2D => object.force = None,
            Grid => object.grid = None,
            Tilemap => object.tilemap = None,
            TilemapRenderer => {
                if let Some(tilemap) = &mut object.tilemap {
                    tilemap.renderer_enabled = false;
                }
            }
            TilemapCollider2D => {
                if let Some(tilemap) = &mut object.tilemap {
                    tilemap.collider = false;
                }
            }
            Light2D => object.light = None,
            SpriteLibrary => object.sprite_library = None,
            SpriteResolver => object.sprite_resolver = None,
            Native(kind) => object
                .components
                .retain(|component| component.kind() != kind),
        }
    }
}

fn add_body(object: &mut SceneObject) {
    object.body.get_or_insert_with(|| Rigidbody2D {
        body_type: if object.tilemap.as_ref().is_some_and(|t| t.collider) {
            BodyType2D::Static
        } else {
            BodyType2D::Dynamic
        },
        ..Default::default()
    });
}

fn set_renderer(object: &mut SceneObject, renderer: ObjectKind) {
    let camera = object.camera_height();
    object.set_camera_height(camera);
    object.kind = renderer;
}

#[derive(Default)]
pub(super) struct ComponentPicker {
    search: String,
    show_reference: bool,
}

impl Editor {
    pub(super) fn open_components(&mut self, reference: bool) {
        self.workspace.components.show_reference = reference;
        self.show_panel(Panel::Components);
    }

    pub(super) fn components_panel(&mut self, ui: &mut egui::Ui, changed: &mut bool) {
        let picker = &mut self.workspace.components;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut picker.show_reference, false, "Engine components");
            ui.selectable_value(&mut picker.show_reference, true, "Unity 2D reference");
        });
        ui.add(
            egui::TextEdit::singleline(&mut picker.search)
                .hint_text("Search components")
                .desired_width(f32::INFINITY),
        );
        let query = picker.search.to_lowercase();
        let show_reference = picker.show_reference;
        let selected = self
            .selected
            .filter(|_| self.workspace.selected_asset.is_none());
        let object = selected.and_then(|i| self.document.scene.objects.get(i));
        let can_edit = object.is_some() && !self.workspace.playing;
        if let Some(object) = object {
            ui.label(format!("Selected: {}", object.name));
        } else {
            ui.label("Select an object in Hierarchy to add a component.");
        }
        if self.workspace.playing {
            ui.label("Stop Play Mode to edit components.");
        }
        ui.separator();
        let mut attach = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            if show_reference {
                ui.small(format!(
                    "{} entries in the Unity 6000.5.11f1 2D reference",
                    reference_entries().count()
                ));
                let mut last_category = "";
                let mut found = false;
                for (category, name, description) in reference_entries() {
                    let component = components().find(|row| row.reference == name);
                    let display_name = component.map_or(name, |row| row.name);
                    if !matches_search(&query, &[category, name, display_name, description]) {
                        continue;
                    }
                    found = true;
                    if category != last_category {
                        ui.separator();
                        ui.strong(category);
                        last_category = category;
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.label(name).on_hover_text(description);
                        if let Some(component) = component {
                            if add_button(ui, &component, object, can_edit, "Add engine equivalent")
                            {
                                attach = Some(component.kind);
                            }
                        } else {
                            ui.weak("Unavailable in RustyFur2D");
                        }
                    });
                }
                if !found {
                    ui.label("No matching components.");
                }
            } else {
                let mut found = false;
                for component in components()
                    .filter(|row| matches_search(&query, &[row.name, row.reference, row.details]))
                {
                    found = true;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(component.name).on_hover_text(component.details);
                        if add_button(ui, &component, object, can_edit, "Add") {
                            attach = Some(component.kind);
                        }
                    });
                }
                if !found {
                    ui.label("No matching components.");
                }
            }
        });
        if let (Some(_), Some(kind)) = (selected, attach) {
            *changed |= self.attach_component_to_selection(kind);
        }
    }

    fn attach_component_to_selection(&mut self, kind: ComponentKind) -> bool {
        let mut next = self.document.scene.clone();
        let mut changed = false;
        for index in self.selection() {
            changed |= kind.attach(&mut next.objects[index]);
        }
        changed && self.apply_edit(next)
    }
}

fn matches_search(query: &str, fields: &[&str]) -> bool {
    query.split_whitespace().all(|word| {
        fields
            .iter()
            .any(|field| field.to_lowercase().contains(word))
    })
}

fn add_button(
    ui: &mut egui::Ui,
    component: &Component,
    object: Option<&SceneObject>,
    can_edit: bool,
    label: &str,
) -> bool {
    let disabled = object.and_then(|object| component.kind.attach_disabled(object));
    let attached = disabled == Some("Already attached");
    ui.add_enabled(
        can_edit && disabled.is_none(),
        egui::Button::new(if attached { "Attached" } else { label }),
    )
    .on_disabled_hover_text(disabled.unwrap_or("Select an object in Edit Mode."))
    .on_hover_text(component.details)
    .clicked()
}

pub(super) fn installed_components(ui: &mut egui::Ui, object: &mut SceneObject) {
    egui::CollapsingHeader::new("Attached components")
        .default_open(true)
        .show(ui, |ui| {
            for component in components() {
                let kind = component.kind;
                if !kind.is_attached(object) {
                    continue;
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(component.name).on_hover_text(component.details);
                    if kind == Transform {
                        ui.weak("Required");
                        return;
                    }
                    let note = match kind {
                        Camera => "Also removes Pixel Perfect Camera if attached.",
                        SpriteRenderer => "Also removes Animator and Sprite Resolver if attached.",
                        Rigidbody2D => "Also removes Constant Force 2D if attached.",
                        Tilemap => "Deletes the tiles and removes Tilemap Renderer and Collider. Undo restores them.",
                        _ => "Remove this component.",
                    };
                    ui.push_id(component.name, |ui| {
                        if ui.small_button("Remove").on_hover_text(note).clicked() {
                            kind.remove(object);
                        }
                    });
                });
            }
        });
}

pub(super) fn multi_components_field(
    ui: &mut egui::Ui,
    scene: &mut Scene,
    selection: &[usize],
) -> bool {
    let mut changed = false;
    egui::CollapsingHeader::new("Common components").show(ui, |ui| {
        for component in components().filter(|component| component.kind != Transform) {
            if !selection
                .iter()
                .all(|&index| component.kind.is_attached(&scene.objects[index]))
            {
                continue;
            }
            ui.horizontal(|ui| {
                ui.label(component.name);
                if ui.small_button("Remove from all").clicked() {
                    for &index in selection {
                        component.kind.remove(&mut scene.objects[index]);
                    }
                    changed = true;
                }
            });
        }
    });
    changed
}

impl Editor {
    pub(super) fn component_shortcuts(
        &mut self,
        ui: &mut egui::Ui,
        changed: &mut bool,
        selected: bool,
    ) {
        let groups: &[(&str, &[ComponentKind])] = &[
            (
                "Rendering",
                &[Camera, PixelPerfectCamera, SpriteRenderer, Light2D],
            ),
            ("Animation", &[Animator]),
            ("Constraints", &[]),
            ("Joints 2D", &[]),
            ("UI (Canvas)", &[]),
            ("UI Toolkit", &[]),
            ("Input", &[]),
            ("Networking", &[]),
            ("Visual Scripting", &[]),
            ("Audio Events", &[]),
            ("Video", &[]),
            ("Effects", &[]),
            ("Localization", &[]),
            ("Cameras", &[]),
            ("Splines", &[]),
            ("Audio", &[AudioSource, AudioListener]),
            ("2D Animation", &[SpriteLibrary, SpriteResolver]),
            (
                "Tilemap",
                &[Grid, Tilemap, TilemapRenderer, TilemapCollider2D],
            ),
            (
                "Physics 2D",
                &[
                    Rigidbody2D,
                    BoxCollider2D,
                    CircleCollider2D,
                    CapsuleCollider2D,
                    PolygonCollider2D,
                    EdgeCollider2D,
                    PlatformEffector2D,
                    TriggerZone2D,
                    ConstantForce2D,
                ],
            ),
        ];
        let index = self
            .selected
            .filter(|_| selected && self.workspace.selected_asset.is_none());
        let object = index.and_then(|i| self.document.scene.objects.get(i));
        let mut attach = None;
        for &(category, kinds) in groups {
            ui.menu_button(category, |ui| {
                for component in components().filter(|row| {
                    kinds.contains(&row.kind)
                        || matches!(row.kind, Native(kind) if kind.metadata().2 == category)
                }) {
                    let disabled = object.and_then(|o| component.kind.attach_disabled(o));
                    if ui
                        .add_enabled(
                            object.is_some() && disabled.is_none(),
                            egui::Button::new(component.name),
                        )
                        .on_disabled_hover_text(
                            disabled.unwrap_or("Select an object in Edit Mode."),
                        )
                        .on_hover_text(component.details)
                        .clicked()
                    {
                        attach = Some(component.kind);
                        ui.close_menu();
                    }
                }
            });
        }
        if let (Some(_), Some(kind)) = (index, attach) {
            if self.attach_component_to_selection(kind) {
                *changed = true;
                self.show_panel(Panel::Inspector);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_editor() -> Editor {
        let mut editor = Editor::new(Scene { objects: vec![] }, "test.ron");
        assert!(editor.add_object(ObjectKind::Empty, "Test"));
        editor
    }

    #[test]
    fn inspector_button_opens_picker_and_ui_clicks_attach_and_remove_light() {
        let mut editor = empty_editor();
        editor.workspace.components.search = "Light 2D".into();
        let ctx = egui::Context::default();
        let render = |editor: &mut Editor, events, picker| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(550.0, 700.0))),
                events,
                ..Default::default()
            };
            ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut changed = false;
                    if picker {
                        editor.components_panel(ui, &mut changed);
                    } else {
                        editor.inspector_panel(ui, &mut changed, &hecs::World::new());
                    }
                });
            })
        };
        let click = |editor: &mut Editor, label, picker| {
            render(editor, vec![], picker);
            let frame = render(editor, vec![], picker);
            let pos = frame
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::epaint::Shape::Text(text) = &shape.shape {
                        if text.galley.job.text == label {
                            return Some(text.visual_bounding_rect().center());
                        }
                    }
                    None
                })
                .unwrap_or_else(|| panic!("Button {label} is missing"));
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            render(
                editor,
                vec![egui::Event::PointerMoved(pos), button(true)],
                picker,
            );
            render(editor, vec![button(false)], picker);
        };
        click(&mut editor, "+ Add Component", false);
        assert_eq!(editor.workspace.pending_panels, vec![Panel::Components]);
        click(&mut editor, "Add", true);
        assert!(editor.document.scene.objects[0].light.is_some());
        click(&mut editor, "Remove", false);
        assert!(editor.document.scene.objects[0].light.is_none());
        assert!(editor.document.undo());
        assert!(editor.document.scene.objects[0].light.is_some());
    }

    #[test]
    fn reference_covers_all_documented_2d_entries_with_unique_names() {
        let entries = reference_entries().collect::<Vec<_>>();
        assert_eq!(entries.len(), 164);
        let mut names = std::collections::HashSet::new();
        for (category, name, description) in entries {
            assert!(!category.is_empty() && !description.is_empty());
            assert!(names.insert(name), "Duplicate reference entry: {name}");
        }
        let mut implemented = std::collections::HashSet::new();
        for component in components().filter(|row| !row.reference.is_empty()) {
            assert!(
                implemented.insert(component.reference),
                "Duplicate mapping for {}",
                component.reference
            );
        }
        assert_eq!(implemented, names);
    }

    #[test]
    fn every_registered_component_can_be_added_removed_saved_and_undone() {
        for component in components() {
            let mut editor = empty_editor();
            let mut next = editor.document.scene.clone();
            let object = &mut next.objects[0];
            let kind = component.kind;

            if kind == Transform {
                assert!(!kind.attach(object));
                kind.remove(object);
                assert!(kind.is_attached(object));
                continue;
            }

            assert!(kind.attach(object), "Add {}", component.name);
            assert!(kind.is_attached(object));
            assert!(!kind.attach(object), "Duplicate {}", component.name);
            assert!(editor.apply_edit(next));
            let scene = editor.document.scene().clone();
            let encoded = ron::to_string(&scene).unwrap();
            let restored = ron::from_str::<Scene>(&encoded).unwrap();
            assert_eq!(restored, scene);
            restored
                .validate()
                .unwrap_or_else(|error| panic!("Validate {}: {error:#}", component.name));
            let mut world = hecs::World::new();
            let entities = restored.spawn(&mut world);
            assert!(
                world
                    .get::<&crate::components::Transform>(entities[0])
                    .is_ok(),
                "Spawn {}",
                component.name
            );

            let mut next = scene.clone();
            kind.remove(&mut next.objects[0]);
            assert!(
                !kind.is_attached(&next.objects[0]),
                "Remove {}",
                component.name
            );
            assert!(editor.apply_edit(next));
            assert!(editor.document.undo());
            assert_eq!(*editor.document.scene(), scene);
            assert!(editor.document.redo());
            assert!(!kind.is_attached(&editor.document.scene().objects[0]));
        }
    }

    #[test]
    fn legacy_camera_survives_adding_and_removing_sprite_dependencies() {
        let mut editor = empty_editor();
        let object = &mut editor.document.scene.objects[0];
        object.kind = ObjectKind::Camera { height: 12.0 };
        assert!(Animator.attach(object));
        assert!(SpriteResolver.attach(object));
        assert_eq!(object.camera_height(), Some(12.0));
        SpriteRenderer.remove(object);
        assert_eq!(object.camera_height(), Some(12.0));
        assert!(!Animator.is_attached(object));
        assert!(!SpriteResolver.is_attached(object));
        Camera.remove(object);
        assert_eq!(object.camera_height(), None);
    }

    #[test]
    fn removing_tilemap_renderer_preserves_tiles_and_collisions() {
        let mut editor = empty_editor();
        let object = &mut editor.document.scene.objects[0];
        assert!(Rigidbody2D.attach(object));
        assert!(!TilemapCollider2D.attach(object));
        object.body.as_mut().unwrap().body_type = BodyType2D::Static;
        assert!(TilemapCollider2D.attach(object));
        assert!(TilemapRenderer.attach(object));
        object
            .tilemap
            .as_mut()
            .unwrap()
            .cells
            .insert([0, 0], crate::tiles::Tile2D::default());
        TilemapRenderer.remove(object);
        let map = object.tilemap.as_ref().unwrap();
        assert_eq!(map.cells.len(), 1);
        assert_eq!(map.sprites(Default::default(), object.transform).count(), 0);
        assert_eq!(
            map.obstacles(Default::default(), object.transform).count(),
            1
        );
        assert!(TilemapRenderer.attach(object));
        Tilemap.remove(object);
        assert!(!TilemapCollider2D.is_attached(object));
        assert!(!TilemapRenderer.is_attached(object));

        let legacy: crate::tiles::Tilemap2D = ron::from_str("(cells:{},collider:true)").unwrap();
        assert!(legacy.renderer_enabled);
        assert!(legacy.collider);
    }
}
