use crate::{
    assets::{SpriteTexture, TextureAsset},
    camera::Camera,
    components::{Light2D, Sprite, Transform},
    object_components::{
        Line2D, SortGroup2D, SpriteMask2D, SpriteRenderContext, Trail2D, TrailHistory2D,
    },
};
use anyhow::{Context, Result};
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec2, Vec3};
use std::{
    collections::HashMap,
    ops::Range,
    sync::{Arc, Weak},
};
use wgpu::util::DeviceExt;
use winit::{dpi::PhysicalSize, window::Window};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 3],
    uv: [f32; 2],
    color: [f32; 4],
    lit: f32,
    blend_uv: [f32; 3],
    third_uv: [f32; 3],
    light_mask: u32,
    shader_user_value: u32,
}
const ATTRIBUTES: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2, 2 => Float32x4, 3 => Float32, 4 => Float32x3, 5 => Float32x3, 6 => Uint32, 7 => Uint32];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuLight2D {
    path_range: [u32; 4],
    position_radius: [f32; 4],
    color: [f32; 4],
    world_to_local: [f32; 4],
    freeform: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct GpuShadow2D {
    bounds: [f32; 4],
    opacity: [f32; 4],
    vertices: [[f32; 4]; crate::components::COLLIDER_POINT_LIMIT],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CameraUniform {
    view_projection: [f32; 16],
    effects: [f32; 4],
    pixel_scale:[f32;4],
}

impl CameraUniform {
    fn new(camera: &Camera, world: &hecs::World, size: [u32; 2]) -> Self {
        let [exposure, saturation] = if camera.render.color_grading {
            crate::render_components::grade(world, camera.target)
        } else {
            [1.0; 2]
        };
        Self {
            view_projection: camera.view_projection_for_target(size).to_cols_array(),
            pixel_scale:[2./size[0].max(1) as f32,2./size[1].max(1) as f32,0.,0.],
            effects: [
                exposure,
                saturation,
                if camera.render.lighting { 1.0 } else { 0.0 },
                0.0,
            ],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Lighting2D {
    // RGB ambient and the number of point lights are stored in one aligned vector.
    ambient_count: [f32; 4],
    points: [GpuLight2D; Light2D::MAX_POINTS],
    shadow_count: [f32; 4],
    shadows: [GpuShadow2D; 32],
}

impl Lighting2D {
    fn from_world(world: &hecs::World) -> (Self, Vec<(usize, std::collections::BTreeSet<i16>)>, Vec<[f32; 2]>) {
        let mut path_vertices = Vec::new();
        let mut restrictions = Vec::new();
        let mut result = Self::zeroed();
        let mut ambient = Vec3::ZERO;
        let mut count = 0;
        let mut any = false;
        for (_, (transform, light, target)) in world
            .query::<(
                &Transform,
                &Light2D,
                Option<&crate::components::LightTargets2D>,
            )>()
            .iter()
        {
            any = true;
            let color = Vec3::from_array(light.color) * light.intensity;
            if light.global && target.is_none_or(|t| t.layers.is_none() && t.path.is_empty() && t.freeform_falloff.is_none()) {
                ambient += color;
            } else if count < Light2D::MAX_POINTS {
                let points = target.map_or(&[][..], |t| t.path.as_slice());
                let start = path_vertices.len();
                let matrix = transform.matrix();
                path_vertices.extend(points.iter().map(|p| matrix.transform_point3(p.extend(0.)).truncate().to_array()));
                if let Some(layers) = target.and_then(|t| t.layers.as_ref()) {
                    restrictions.push((count, layers.clone()));
                }
                let basis = glam::Mat2::from_cols(matrix.x_axis.truncate().truncate(), matrix.y_axis.truncate().truncate());
                let inverse = (basis.determinant() != 0.).then(|| basis.inverse()).filter(|m| m.is_finite());
                let falloff = target.and_then(|t| t.freeform_falloff).filter(|_| inverse.is_some() && points.len() >= 3);
                result.points[count] = GpuLight2D {
                    world_to_local: inverse.map_or([0.;4], |m| m.to_cols_array()),
                    freeform: [falloff.unwrap_or(-1.), 0., 0., 0.],
                    path_range: [start as u32, points.len() as u32, u32::from(target.is_some_and(|t| t.freeform_falloff.is_some())), 0],
                    position_radius: [
                        transform.position.x,
                        transform.position.y,
                        light.radius,
                        0.,
                    ],
                    color: color.extend(if light.global { 1. } else { 0. }).to_array(),
                };
                count += 1;
            }
        }
        if !any {
            ambient = Vec3::ONE;
        }
        result.ambient_count = ambient.extend(count as f32).to_array();
        if count > 0 {
            use crate::render_components::{CompositeShadow2D, ShadowCaster2D, ShadowGroups2D};
            let mut count = 0;
            for (_, (transform, caster, groups, polygon)) in world
                .query::<(
                    &Transform,
                    &ShadowCaster2D,
                    Option<&ShadowGroups2D>,
                    Option<&crate::components::PolygonCollider2D>,
                )>()
                .iter()
            {
                if count == result.shadows.len() {
                    break;
                }
                let opacity = groups.map_or(caster.opacity, |groups| {
                    groups
                        .0
                        .iter()
                        .filter_map(|&entity| world.get::<&CompositeShadow2D>(entity).ok())
                        .fold(caster.opacity, |opacity, group| opacity * group.opacity)
                });
                if opacity == 0.0 {
                    continue;
                }
                let h = caster.size * 0.5;
                let matrix = transform.matrix();
                let rectangle = [-h, Vec2::new(h.x, -h.y), h, Vec2::new(-h.x, h.y)];
                let points = polygon.filter(|polygon| {
                    caster.use_polygon
                        && (3..=crate::components::COLLIDER_POINT_LIMIT)
                            .contains(&polygon.points.len())
                });
                let pieces=points.filter(|p|p.path_count()>1).map(|p|p.convex_paths().unwrap_or_default());
                let outlines:Vec<&[Vec2]>=match &pieces {
                    Some(pieces)=>pieces.iter().map(Vec::as_slice).collect(),
                    None=>vec![points.map_or(rectangle.as_slice(),|p|p.points.as_slice())]
                };
                for outline in outlines {
                    if count==result.shadows.len(){break;}
                let mut min = Vec2::splat(f32::INFINITY);
                let mut max = Vec2::splat(f32::NEG_INFINITY);
                let target = &mut result.shadows[count];
                for (index, &point) in outline.iter().enumerate() {
                    let point = matrix.transform_point3(point.extend(0.0)).truncate();
                    min = min.min(point);
                    max = max.max(point);
                    target.vertices[index] = [point.x, point.y, 0.0, 0.0];
                }
                target.bounds = [min.x, min.y, max.x, max.y];
                target.opacity = [opacity, outline.len() as f32, 0.0, 0.0];
                count += 1;
                }
            }
            result.shadow_count[0] = count as f32;
        }
        (result, restrictions, path_vertices)
    }
}

pub struct GuiFrame {
    pub primitives: Vec<egui::ClippedPrimitive>,
    pub textures: egui::TexturesDelta,
    pub pixels_per_point: f32,
    pub preview: Option<([u32; 2], Camera)>,
    pub viewport_size: Option<[u32; 2]>,
}

struct ViewportTarget {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    sample_view: wgpu::TextureView,
    depth: wgpu::TextureView,
    size: [u32; 2],
    id: egui::TextureId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DrawTexture {
    Atlas,
    Image(usize),
    Missing,
}

impl From<Option<&SpriteTexture>> for DrawTexture {
    fn from(texture: Option<&SpriteTexture>) -> Self {
        match texture {
            None => Self::Atlas,
            Some(SpriteTexture::Missing) => Self::Missing,
            Some(texture) => {
                Self::Image(Arc::as_ptr(texture.image_arc().expect("loaded texture")) as usize)
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct SpriteBatch {
    texture: DrawTexture,
    shader: Option<u64>,
    normal: Option<usize>,
    vertices: Range<u32>,
}

struct SpriteDraw {
    owner: hecs::Entity,
    shader_user_value: u32,
    transform: Transform,
    sprite: Sprite,
    texture: DrawTexture,
    context: Option<hecs::Entity>,
    shader: Option<u64>,
    normal: Option<usize>,
    unlit: bool,
    outline: Option<hecs::Entity>,
    tile_layout: crate::tiles::GridLayout2D,
    tile_matrix: Option<Mat4>,
    skin: Option<hecs::Entity>,
    blend: Option<crate::animation::SpriteBlend>,
    layer: (i16, i16),
    group_depth: f32,
    group_id: u64,
    nested_groups: Vec<((i16,i16), f32, u64)>,
}

impl SpriteDraw {
    fn new(
        world: &hecs::World,
        transform: Transform,
        mut sprite: Sprite,
        texture: DrawTexture,
        owner: hecs::Entity,
        context: Option<&SpriteRenderContext>,
    ) -> Self {
        let mut groups = context.into_iter().flat_map(|ctx| ctx.groups.iter().copied())
            .filter_map(|entity| {
                let sort = *world.get::<&SortGroup2D>(entity).ok()?;
                let transform = *world.get::<&Transform>(entity).ok()?;
                Some(((sort.layer,sort.order), transform.position.z, entity.to_bits().get()))
            });
        let (layer, group_depth, group_id) = groups.next().unwrap_or(((0,0),transform.position.z,0));
        let nested_groups = groups.collect();
        let blend = (|| {
            let animator = world.get::<&crate::animation::Animator2D>(owner).ok()?;
            let player = world
                .get::<&crate::animation::AnimationPlayer2D>(owner)
                .ok()?;
            player.sprite_blend_with_default(&animator, sprite.uv)
        })();
        if let Some(blend) = &blend {
            sprite.uv = blend.first;
        }
        Self {
            transform,
            owner,
            sprite,
            texture,
            shader_user_value: 0,
            context: context.map(|_| owner),
            shader: world
                .get::<&crate::render_components::SpriteShader>(owner)
                .ok()
                .map(|shader| shader.id),
            normal: world
                .get::<&crate::render_components::SpriteNormal>(owner)
                .ok()
                .map(|texture| Arc::as_ptr(&texture.0) as usize),
            unlit: world
                .get::<&crate::render_components::SpriteMaterial2D>(owner)
                .is_ok_and(|material| material.unlit),
            outline: world
                .get::<&crate::render_components::SpriteMaterial2D>(owner)
                .is_ok_and(|material| material.use_polygon_mesh)
                .then_some(owner),
            tile_layout: Default::default(),
            tile_matrix: None,
            skin: None,
            blend,
            layer,
            group_depth,
            group_id,
            nested_groups,
        }
    }

    fn compare_order(&self, other: &Self) -> std::cmp::Ordering {
        let own_sprite = ((0, 0), self.transform.position.z, 0);
        let other_sprite = ((0, 0), other.transform.position.z, 0);
        let root_order = self.layer.cmp(&other.layer)
            .then_with(|| self.group_depth.total_cmp(&other.group_depth))
            .then_with(|| self.group_id.cmp(&other.group_id));
        root_order.then_with(|| {
            let own = self.nested_groups.iter().chain(std::iter::once(&own_sprite));
            let others = other.nested_groups.iter().chain(std::iter::once(&other_sprite));
            for (a, b) in own.zip(others) {
                let order = a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)).then_with(|| a.2.cmp(&b.2));
                if !order.is_eq() { return order; }
            }
            std::cmp::Ordering::Equal
        })
    }

    fn visible_in(&self, cameras: &[Mat4]) -> bool {
        if self.skin.is_some() || self.outline.is_some() {
            return true;
        }
        let (min, max) = self.sprite.local_bounds();
        let transform = self.tile_matrix.unwrap_or_else(|| self.transform.matrix());
        cameras
            .iter()
            .any(|camera| intersects_clip_rect(*camera * transform, min, max))
    }

    fn geometry(&self, output: &mut Vec<Vertex>, world: &hecs::World) {
        if self.tile_layout != crate::tiles::GridLayout2D::Rectangle {
            let matrix = self.tile_matrix.unwrap_or_else(|| self.transform.matrix());
            let [u0, v0, u1, v1] = self.sprite.uv;
            let vertex = |point: Vec2| Vertex {
                blend_uv: [0.0; 3],
                light_mask: u32::MAX,
                shader_user_value: 0,
                third_uv: [0.0; 3],
                position: matrix
                    .transform_point3((point * self.sprite.size).extend(0.0))
                    .to_array(),
                uv: [
                    u0 + (point.x + 0.5) * (u1 - u0),
                    v0 + (0.5 - point.y) * (v1 - v0),
                ],
                color: self.sprite.tint,
                lit: if self.unlit { 0.0 } else { 1.0 },
            };
            let footprint = self.tile_layout.footprint();
            for (&first, &second) in footprint.iter().zip(footprint.iter().cycle().skip(1)) {
                output.extend([vertex(Vec2::ZERO), vertex(first), vertex(second)]);
            }
            return;
        }
        let start = output.len();
        let skin = self.skin.and_then(|entity| {
            let skin=world.get::<&crate::rig2d::SkinnedSprite2D>(entity).ok()?;
            let matrices=crate::rig2d::current_skin_matrices(world,entity,&skin.pose,self.sprite).ok()?;
            Some((skin,matrices))
        });
        if let Some(matrix) = self.tile_matrix {
            quad_matrix(output, matrix, self.sprite, !self.unlit);
        } else if let Some((skin,matrices))=skin {
            let start=output.len();
            skinned_sprite(output,self.transform,self.sprite,&skin.pose,&matrices);
            if self.unlit {
                for vertex in &mut output[start..] {
                    vertex.lit = 0.0;
                }
            }
        } else if let Some(asset)=world.get::<&crate::assets::runtime_sprite::RuntimeSprite2D>(self.owner).ok().filter(|a|a.geometry.is_some() && self.sprite.nine_slice.is_none()) {
            for piece in asset.geometry.as_ref().unwrap(){
                let local:Vec<_>=piece.iter().map(|p|{
                    let mut p=*p;
                    if self.sprite.flip_x {p.x=1.-p.x;}
                    (p-self.sprite.pivot)*self.sprite.size
                }).collect();
                outlined_sprite(output,self.transform,self.sprite,&local,!self.unlit);
            }
        } else if let Some(outline) = self.outline.and_then(|entity| {
            world
                .get::<&crate::components::PolygonCollider2D>(entity)
                .ok()
        }) {
            if outline.path_count()>1 {
                for piece in outline.convex_paths().unwrap_or_default() {
                    outlined_sprite(output,self.transform,self.sprite,&piece,!self.unlit);
                }
            }else if !outlined_sprite(output,self.transform,self.sprite,&outline.points,!self.unlit) {
                quad(output,self.transform,self.sprite,!self.unlit);
            }
        } else {
            quad(output, self.transform, self.sprite, !self.unlit);
        }
        if let Some(blend) = &self.blend {
            let convert = |value: f32, axis: usize, rect: [f32; 4]| {
                let size = blend.first[axis + 2] - blend.first[axis];
                let position = if size.abs() > 1e-6 {
                    (value - blend.first[axis]) / size
                } else {
                    0.5
                };
                rect[axis] + position * (rect[axis + 2] - rect[axis])
            };
            for vertex in &mut output[start..] {
                vertex.third_uv = [
                    convert(vertex.uv[0], 0, blend.third),
                    convert(vertex.uv[1], 1, blend.third),
                    blend.third_weight,
                ];
                vertex.blend_uv = [
                    convert(vertex.uv[0], 0, blend.second),
                    convert(vertex.uv[1], 1, blend.second),
                    blend.weight,
                ];
            }
        }
    }
}

fn outlined_sprite(
    output: &mut Vec<Vertex>,
    transform: Transform,
    sprite: Sprite,
    points: &[Vec2],
    lit: bool,
) -> bool {
    use crate::polygon::ConvexParts;
    let Some(parts) = crate::polygon::decompose(points) else {
        return false;
    };
    let matrix = transform.matrix();
    let (min, _) = sprite.local_bounds();
    let [mut u0, v0, mut u1, v1] = sprite.uv;
    if sprite.flip_x {
        std::mem::swap(&mut u0, &mut u1);
    }
    let vertex = |point: Vec2| {
        let ratio = ((point - min) / sprite.size).clamp(Vec2::ZERO, Vec2::ONE);
        Vertex {
            blend_uv: [0.0; 3],
            light_mask: u32::MAX,
            shader_user_value: 0,
            third_uv: [0.0; 3],
            position: matrix.transform_point3(point.extend(0.0)).to_array(),
            uv: [u0 + (u1 - u0) * ratio.x, v1 + (v0 - v1) * ratio.y],
            color: sprite.tint,
            lit: f32::from(u8::from(lit)),
        }
    };
    match parts {
        ConvexParts::Contour(points) => {
            for edge in points[1..].windows(2) {
                output.extend([vertex(points[0]), vertex(edge[0]), vertex(edge[1])]);
            }
        }
        ConvexParts::Triangles(triangles) => {
            for triangle in triangles {
                output.extend(triangle.map(vertex));
            }
        }
    }
    true
}

#[derive(Clone, Debug, Default)]
pub struct RenderTrace {
    pub adapter: String,
    pub surface_format: String,
    pub scene_size: [u32; 2],
    pub preview_size: Option<[u32; 2]>,
    pub batches: Vec<RenderBatch>,
    pub scene_draws: usize,
    pub game_draws: usize,
    pub vertex_bytes: usize,
    pub culled_sprites: usize,
    pub ambient: [f32; 3],
    pub point_lights: usize,
    pub ignored_lights: usize,
    pub gpu: Option<GpuPassTimes>,
    pub cpu: CpuFrameTimes,
    pub allocated_render_bytes: u64,
    pub bloom_passes: [bool; 2],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CpuFrameTimes {
    pub ui_ms: f32,
    pub update_ms: f32,
    pub fixed_ms: f32,
    pub render_ms: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct GpuPassTimes {
    pub scene_ms: f32,
    pub game_ms: Option<f32>,
    pub ui_ms: f32,
}

mod bloom;
mod visibility;
mod capture;
mod hdr;

#[derive(Clone, Debug)]
pub struct RenderBatch {
    pub texture: &'static str,
    pub vertices: Range<u32>,
}

fn record_batch(
    batches: &mut Vec<SpriteBatch>,
    texture: DrawTexture,
    shader: Option<u64>,
    normal: Option<usize>,
    vertices: Range<u32>,
) {
    if vertices.is_empty() {
        return;
    }
    if let Some(last) = batches.last_mut().filter(|last| {
        last.texture == texture
            && last.shader == shader
            && last.normal == normal
            && last.vertices.end == vertices.start
    }) {
        last.vertices.end = vertices.end;
    } else {
        batches.push(SpriteBatch {
            texture,
            shader,
            normal,
            vertices,
        });
    }
}

struct SpriteUpload {
    asset: Weak<TextureAsset>,
    binding: Option<wgpu::BindGroup>,
}

pub struct Renderer {
    visible_sprite_owners: std::collections::HashSet<hecs::Entity>,
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pipeline: wgpu::RenderPipeline,
    pipeline_layout: wgpu::PipelineLayout,
    materials: HashMap<(u64, bool), Option<wgpu::RenderPipeline>>,
    hdr_capture: Option<hdr::Target>,
    bindings: wgpu::BindGroup,
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    atlas_binding: wgpu::BindGroup,
    missing_binding: wgpu::BindGroup,
    flat_normal: wgpu::BindGroup,
    sprite_uploads: HashMap<usize, SpriteUpload>,
    normal_uploads: HashMap<usize, SpriteUpload>,
    camera_buffer: wgpu::Buffer,
    lights: wgpu::Buffer,
    light_paths: wgpu::Buffer,
    scene_layout: wgpu::BindGroupLayout,
    depth: wgpu::TextureView,
    vertices: wgpu::Buffer,
    capacity: usize,
    gui: egui_wgpu::Renderer,
    viewport: ViewportTarget,
    preview: ViewportTarget,
    preview_buffer: wgpu::Buffer,
    preview_bindings: wgpu::BindGroup,
    pub adapter_name: String,
    trace: Option<RenderTrace>,
    scene_draw_limit: Option<usize>,
    gpu_timing: Option<capture::Timing>,
    bloom: bloom::Bloom,
    capture_requests: std::collections::VecDeque<capture::CaptureDestination>,
    capture_pending: Option<capture::ImageReadback>,
}
impl Renderer {
    pub async fn new(window: Arc<Window>, atlas: &TextureAsset) -> Result<Self> {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(
            &wgpu::InstanceDescriptor {
                #[cfg(windows)]
                backends: wgpu::Backends::DX12,
                ..Default::default()
            }
            .with_env(),
        );
        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .context("No compatible GPU adapter found")?;
        let adapter_name = adapter.get_info().name;
        let required_features = adapter.features()
            & (wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::FLOAT32_FILTERABLE);
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("RustyFur GPU"),
                    required_features,
                    required_limits: wgpu::Limits::default(),
                    memory_hints: Default::default(),
                },
                None,
            )
            .await?;
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);
        let gui_format = format.remove_srgb_suffix();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: caps.alpha_modes[0],
            view_formats: (gui_format != format)
                .then_some(gui_format)
                .into_iter()
                .collect(),
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Pixel nearest sampler"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let make_camera = || {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Camera matrix"),
                contents: bytemuck::bytes_of(&CameraUniform::zeroed()),
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            })
        };
        let camera_buffer = make_camera();
        let preview_buffer = make_camera();

        let uniform = |binding, visibility| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            count: None,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        };
        let scene_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Scene uniforms"),
            entries: &[
                uniform(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                uniform(1, wgpu::ShaderStages::FRAGMENT),
                wgpu::BindGroupLayoutEntry {
                    binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, count: None,
                    ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false, min_binding_size: None },
                },
            ],
        });
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Sprite texture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    count: None,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Sprite material layout"),
            bind_group_layouts: &[&scene_layout, &texture_layout, &texture_layout],
            push_constant_ranges: &[],
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let pipeline = sprite_pipeline(&device, &pipeline_layout, format, &shader);
        let lights = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("2D lights"),
            contents: bytemuck::bytes_of(&Lighting2D::zeroed()),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let light_paths = Self::light_path_buffer(&device, 8);
        let bindings = Self::light_bindings(&device, &scene_layout, &camera_buffer, &lights, &light_paths);
        let preview_bindings = Self::light_bindings(&device, &scene_layout, &preview_buffer, &lights, &light_paths);
        let atlas_binding = Self::upload_sprite(&device, &queue, &texture_layout, &sampler, atlas)?;
        let missing = TextureAsset {
            width: 2,
            height: 2,
            rgba: vec![
                255, 0, 190, 255, 28, 22, 28, 255, 28, 22, 28, 255, 255, 0, 190, 255,
            ],
        };
        let missing_binding =
            Self::upload_sprite(&device, &queue, &texture_layout, &sampler, &missing)?;
        let flat_normal = Self::upload_texture(
            &device,
            &queue,
            &texture_layout,
            &sampler,
            &TextureAsset {
                width: 1,
                height: 1,
                rgba: vec![128, 128, 255, 0],
            },
            &[],
            wgpu::TextureFormat::Rgba8Unorm,
            None,
        )?;
        let depth = Self::create_depth(&device, &config);
        let capacity = 1024 * 1024;
        let vertices = Self::create_vertices(&device, capacity);
        let mut gui = egui_wgpu::Renderer::new(&device, gui_format, None, 1, false);
        let mut make_target = || {
            let (texture, viewport_view, sample_view) =
                Self::viewport_views(&device, &config, [config.width, config.height]);
            let id = gui.register_native_texture(&device, &sample_view, wgpu::FilterMode::Linear);
            ViewportTarget {
                texture,
                view: viewport_view,
                sample_view,
                depth: Self::create_depth(&device, &config),
                size: [config.width, config.height],
                id,
            }
        };
        let viewport = make_target();
        let preview = make_target();
        let gpu_timing = required_features
            .contains(wgpu::Features::TIMESTAMP_QUERY)
            .then(|| capture::Timing::new(&device, queue.get_timestamp_period()));
        let bloom = bloom::Bloom::new(&device, config.format);
        // Flush the atlas upload before startup hands control to the game.
        queue.submit([]);
        let _ = device.poll(wgpu::Maintain::Wait);
        Ok(Self {
            instance,
            adapter,
            surface,
            device,
            queue,
            config,
            pipeline,
            pipeline_layout,
            materials: HashMap::new(),
            hdr_capture: None,
            bindings,
            texture_layout,
            sampler,
            atlas_binding,
            missing_binding,
            flat_normal,
            sprite_uploads: HashMap::new(),
            normal_uploads: HashMap::new(),
            camera_buffer,
            lights,
            light_paths,
            scene_layout,
            depth,
            vertices,
            capacity,
            gui,
            viewport,
            preview,
            preview_buffer,
            preview_bindings,
            adapter_name,
            trace: None,
            visible_sprite_owners: Default::default(),
            scene_draw_limit: None,
            gpu_timing,
            bloom,
            capture_requests: Default::default(),
            capture_pending: None,
        })
    }
    fn light_path_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {label: Some("Freeform light paths"), size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    }
    fn light_bindings(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, camera: &wgpu::Buffer,
        lights: &wgpu::Buffer, paths: &wgpu::Buffer) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {label: Some("Camera and lighting"),layout,
            entries: &[wgpu::BindGroupEntry{binding:0,resource:camera.as_entire_binding()},
            wgpu::BindGroupEntry{binding:1,resource:lights.as_entire_binding()},
            wgpu::BindGroupEntry{binding:2,resource:paths.as_entire_binding()}]})
    }
    fn upload_sprite(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        image: &TextureAsset,
    ) -> Result<wgpu::BindGroup> {
        Self::upload_texture(
            device,
            queue,
            layout,
            sampler,
            image,
            &[],
            wgpu::TextureFormat::Rgba8UnormSrgb,
            None,
        )
    }

    fn upload_texture(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        layout: &wgpu::BindGroupLayout,
        sampler: &wgpu::Sampler,
        image: &TextureAsset,
        mips: &[TextureAsset],
        format: wgpu::TextureFormat,
        hdr_levels: Option<&crate::assets::FloatMipLevels>,
    ) -> Result<wgpu::BindGroup> {
        let limit = device.limits().max_texture_dimension_2d;
        anyhow::ensure!(
            image.width > 0 && image.height > 0 && image.width <= limit && image.height <= limit,
            "Sprite image {}×{} exceeds the GPU's supported dimensions (maximum {limit})",
            image.width,
            image.height
        );
        anyhow::ensure!(
            image.rgba.len() as u64 == u64::from(image.width) * u64::from(image.height) * 4,
            "Invalid sprite image data"
        );
        if let Some(levels) = hdr_levels {
            anyhow::ensure!(levels.bytes.len() == 1 + mips.len(), "Incomplete HDR mip chain");
        }
        let format = match hdr_levels {
            Some(levels) if levels.full_precision &&
                device.features().contains(wgpu::Features::FLOAT32_FILTERABLE) =>
                wgpu::TextureFormat::Rgba32Float,
            Some(_) => wgpu::TextureFormat::Rgba16Float,
            None => format,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Sprite image"),
            size: wgpu::Extent3d {
                width: image.width,
                height: image.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: (1 + mips.len()) as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (index, level) in std::iter::once(image).chain(mips).enumerate() {
            let converted: Vec<u8>;
            let (bytes, stride) = match hdr_levels {
                Some(levels) if levels.full_precision && format == wgpu::TextureFormat::Rgba16Float => {
                    // The shared sprite layout requires a filterable texture.
                    converted = levels.bytes[index].as_chunks::<4>().0.iter().flat_map(|b| {
                        half::f16::from_f32(f32::from_le_bytes(*b)).to_le_bytes()
                    }).collect();
                    (converted.as_slice(), 8)
                }
                Some(levels) => (levels.bytes[index].as_slice(), if levels.full_precision { 16 } else { 8 }),
                None => (level.rgba.as_slice(), 4),
            };
            anyhow::ensure!(bytes.len() as u64 == u64::from(level.width) * u64::from(level.height) * u64::from(stride), "Invalid sprite mip data");
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    mip_level: index as u32,
                    ..texture.as_image_copy()
                },
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride * level.width),
                    rows_per_image: Some(level.height),
                },
                wgpu::Extent3d {
                    width: level.width,
                    height: level.height,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = texture.create_view(&Default::default());
        Ok(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Sprite image and sampler"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        }))
    }

    fn sync_sprite_uploads(&mut self, world: &hecs::World) {
        self.sprite_uploads
            .retain(|_, upload| upload.asset.strong_count() != 0);
        let mut sprites=world.query::<&SpriteTexture>();
        let mut meshes=world.query::<&crate::spline::mesh::SpriteShapeMesh2D>();
        let shape_images=meshes.iter().flat_map(|(_,m)|m.fill_texture.iter().chain(&m.sprite_textures));
        for texture in sprites.iter().map(|(_,image)|image).chain(shape_images) {
            let Some(image) = texture.image_arc() else {
                continue;
            };
            let key = Arc::as_ptr(image) as usize;
            self.sprite_uploads.entry(key).or_insert_with(|| {
                let binding = Self::upload_texture(
                    &self.device,
                    &self.queue,
                    &self.texture_layout,
                    &self.sampler,
                    image,
                    texture.mip_levels(),
                    wgpu::TextureFormat::Rgba8UnormSrgb,
                    texture.hdr_levels(),
                )
                .map_err(|error| log::warn!("{error}"))
                .ok();
                SpriteUpload {
                    asset: Arc::downgrade(image),
                    binding,
                }
            });
        }
    }

    fn sync_materials(&mut self, world: &hecs::World) {
        let mut shaders = world.query::<&crate::render_components::SpriteShader>();
        let active: std::collections::HashSet<_> =
            shaders.iter().map(|(_, shader)| shader.id).collect();
        self.materials.retain(|(key, _), _| active.contains(key));
        let capture_hdr = self.wants_hdr_capture();
        for (_, shader) in shaders.iter() {
            for hdr in [false, true] {
                if hdr && !capture_hdr { continue; }
                self.materials.entry((shader.id, hdr)).or_insert_with(|| {
                    let source = with_sprite_shader(&shader.source);
                    self.device.push_error_scope(wgpu::ErrorFilter::Validation);
                    let module = self
                        .device
                        .create_shader_module(wgpu::ShaderModuleDescriptor {
                            label: Some("Sprite Shader Graph"),
                            source: wgpu::ShaderSource::Wgsl(source.into()),
                        });
                    let pipeline = sprite_pipeline(
                        &self.device,
                        &self.pipeline_layout,
                        if hdr { hdr::FORMAT } else { self.config.format },
                        &module,
                    );
                    let error = pollster::block_on(self.device.pop_error_scope());
                    if let Some(error) = &error {
                        log::error!("Sprite material: {error}");
                    }
                    error.is_none().then_some(pipeline)
                });
            }
        }
        self.normal_uploads
            .retain(|_, upload| upload.asset.strong_count() > 0);
        for (_, texture) in world
            .query::<&crate::render_components::SpriteNormal>()
            .iter()
        {
            let image = &texture.0;
            self.normal_uploads
                .entry(Arc::as_ptr(image) as usize)
                .or_insert_with(|| SpriteUpload {
                    asset: Arc::downgrade(image),
                    binding: Self::upload_texture(
                        &self.device,
                        &self.queue,
                        &self.texture_layout,
                        &self.sampler,
                        image,
                        &[],
                        wgpu::TextureFormat::Rgba8Unorm,
                        None,
                    )
                    .map_err(|error| log::warn!("Sprite normal map: {error}"))
                    .ok(),
                });
        }
    }

    pub(crate) fn prepare_sprite_textures(&mut self, world: &hecs::World) {
        self.sync_sprite_uploads(world);
        self.sync_materials(world);
        self.queue.submit([]);
        let _ = self.device.poll(wgpu::Maintain::Wait);
    }

    fn texture_binding(&self, texture: DrawTexture) -> &wgpu::BindGroup {
        match texture {
            DrawTexture::Atlas => &self.atlas_binding,
            DrawTexture::Missing => &self.missing_binding,
            DrawTexture::Image(key) => self
                .sprite_uploads
                .get(&key)
                .and_then(|upload| upload.binding.as_ref())
                .unwrap_or(&self.missing_binding),
        }
    }

    fn create_vertices(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Dynamic geometry"),
            size: capacity as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
    fn create_depth(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
    ) -> wgpu::TextureView {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Scene depth"),
                size: wgpu::Extent3d {
                    width: config.width,
                    height: config.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default())
    }
    fn viewport_views(
        device: &wgpu::Device,
        config: &wgpu::SurfaceConfiguration,
        size: [u32; 2],
    ) -> (wgpu::Texture, wgpu::TextureView, wgpu::TextureView) {
        // Write scene colors via the sRGB view and let egui sample their encoded values.
        let sample_format = config.format.remove_srgb_suffix();
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Scene/Game render target"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: config.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &config.view_formats,
        });
        let render_view = texture.create_view(&Default::default());
        let sample_view = texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(sample_format),
            ..Default::default()
        });
        (texture, render_view, sample_view)
    }
    pub(crate) fn create_panel_surface(
        &self,
        window: Arc<Window>,
    ) -> Result<wgpu::Surface<'static>> {
        let surface = self.instance.create_surface(window)?;
        anyhow::ensure!(
            surface
                .get_capabilities(&self.adapter)
                .formats
                .contains(&self.config.format),
            "Secondary display does not support the editor surface format"
        );
        Ok(surface)
    }
    pub(crate) fn configure_panel(&self, surface: &wgpu::Surface, size: PhysicalSize<u32>) {
        let mut config = self.config.clone();
        config.width = size.width.max(1);
        config.height = size.height.max(1);
        surface.configure(&self.device, &config);
    }
    pub(crate) fn draw_panel(
        &mut self,
        surface: &wgpu::Surface,
        size: PhysicalSize<u32>,
        ctx: &egui::Context,
        output: egui::FullOutput,
    ) -> Result<()> {
        for (id, delta) in &output.textures_delta.set {
            self.gui
                .update_texture(&self.device, &self.queue, *id, delta);
        }
        let result = (|| -> Result<()> {
            let frame = match surface.get_current_texture() {
                Ok(frame) => frame,
                Err(wgpu::SurfaceError::Timeout) => return Ok(()),
                Err(wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost) => {
                    self.configure_panel(surface, size);
                    return Ok(());
                }
                Err(error) => return Err(error.into()),
            };
            let screen = egui_wgpu::ScreenDescriptor {
                size_in_pixels: [size.width, size.height],
                pixels_per_point: output.pixels_per_point,
            };
            let jobs = ctx.tessellate(output.shapes, output.pixels_per_point);
            let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.config.format.remove_srgb_suffix()),
                ..Default::default()
            });
            let mut encoder = self.device.create_command_encoder(&Default::default());
            let extra =
                self.gui
                    .update_buffers(&self.device, &self.queue, &mut encoder, &jobs, &screen);
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Native editor panel"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.gui.render(&mut pass.forget_lifetime(), &jobs, &screen);
            self.queue
                .submit(extra.into_iter().chain(Some(encoder.finish())));
            frame.present();
            Ok(())
        })();
        for id in output.textures_delta.free {
            self.gui.free_texture(&id);
        }
        result
    }
    pub fn viewport_texture(&self) -> egui::TextureId {
        self.viewport.id
    }
    pub fn preview_texture(&self) -> egui::TextureId {
        self.preview.id
    }
    fn resize_viewport(&mut self, size: [u32; 2], secondary: bool) {
        let target = if secondary {
            &mut self.preview
        } else {
            &mut self.viewport
        };
        let maximum = self.device.limits().max_texture_dimension_2d;
        let size = [size[0].clamp(1, maximum), size[1].clamp(1, maximum)];
        if target.size == size {
            return;
        }
        (target.texture, target.view, target.sample_view) =
            Self::viewport_views(&self.device, &self.config, size);
        let mut config = self.config.clone();
        config.width = size[0];
        config.height = size[1];
        target.depth = Self::create_depth(&self.device, &config);
        target.size = size;
        self.gui.update_egui_texture_from_wgpu_texture(
            &self.device,
            &target.sample_view,
            wgpu::FilterMode::Linear,
            target.id,
        );
    }
    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
        self.depth = Self::create_depth(&self.device, &self.config);
    }
    pub(crate) fn trace(&mut self, enabled: bool, scene_draw_limit: Option<usize>) {
        self.scene_draw_limit = scene_draw_limit;
        self.trace = enabled.then(|| RenderTrace {
            adapter: self.adapter_name.clone(),
            surface_format: format!("{:?}", self.config.format),
            ..Default::default()
        });
    }

    pub(crate) fn take_trace(&mut self) -> Option<RenderTrace> {
        self.trace.take().filter(|trace| trace.scene_size != [0, 0])
    }

    /// Queue a readback of the next available preview or scene viewport.
    /// The receiver disconnects if the frame has no eligible viewport or GPU readback fails.
    pub fn request_viewport_pixels(
        &mut self,
        output: std::sync::mpsc::Sender<crate::assets::TextureAsset>,
    ) {
        self.capture_requests
            .push_back(capture::CaptureDestination::Pixels(output));
    }
    /// Request linear RGBA16F pixels of the preview or scene, before display
    /// encoding and editor UI. Consume with EditableTexture2D::read_pixels_from_texture.
    pub fn request_viewport_hdr(
        &mut self,
        output: std::sync::mpsc::Sender<crate::assets::editable_texture::EditableTexture2D>,
    ) {
        self.capture_requests.push_back(capture::CaptureDestination::Linear(output));
    }

    fn wants_hdr_capture(&self) -> bool {
        self.capture_pending.is_none()
            && matches!(self.capture_requests.front(), Some(capture::CaptureDestination::Linear(_)))
    }

    pub(crate) fn request_capture(&mut self, path: std::path::PathBuf) {
        self.capture_requests
            .push_back(capture::CaptureDestination::File(path));
    }

    /// Owners of visible 2D renderers, including lines, trails, particles and shapes.
    /// Editor gizmos and physics debug overlays are excluded.
    pub fn visible_sprite_owners(&self) -> &std::collections::HashSet<hecs::Entity> {
        &self.visible_sprite_owners
    }

    pub fn render(
        &mut self,
        world: &hecs::World,
        camera: &Camera,
        debug: bool,
        gui: GuiFrame,
    ) -> Result<()> {
        // Font/texture deltas must survive a lost surface too: egui only sends them once.
        for (id, delta) in &gui.textures.set {
            self.gui
                .update_texture(&self.device, &self.queue, *id, delta);
        }
        let result = self.render_frame(world, camera, debug, &gui);
        for id in &gui.textures.free {
            self.gui.free_texture(id);
        }
        result
    }
    fn render_frame(
        &mut self,
        world: &hecs::World,
        camera: &Camera,
        debug: bool,
        gui: &GuiFrame,
    ) -> Result<()> {
        if self
            .gpu_timing
            .as_ref()
            .is_some_and(capture::Timing::pending)
            || self.capture_pending.is_some()
        {
            let _ = self.device.poll(wgpu::Maintain::Poll);
        }
        if let Some(timing) = &mut self.gpu_timing {
            timing.poll();
        }
        if self
            .capture_pending
            .as_mut()
            .is_some_and(capture::ImageReadback::complete)
        {
            self.capture_pending = None;
        }
        if let Some(size) = gui.viewport_size {
            self.resize_viewport(size, false);
        }
        if let Some((size, camera)) = &gui.preview {
            self.resize_viewport(*size, true);
            let matrix = CameraUniform::new(camera, world, self.preview.size);
            self.queue
                .write_buffer(&self.preview_buffer, 0, bytemuck::bytes_of(&matrix));
        }
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            Err(wgpu::SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(e.into()),
        };
        let size = gui
            .viewport_size
            .map(|_| self.viewport.size)
            .unwrap_or([self.config.width, self.config.height]);
        self.bloom.prepare(
            &self.device,
            self.config.format,
            &self.queue,
            0,
            size,
            camera.render,
        );
        let game_render = gui.preview.as_ref().map_or_else(
            crate::render_components::CameraRenderSettings2D::default,
            |(_, camera)| camera.render,
        );
        self.bloom.prepare(
            &self.device,
            self.config.format,
            &self.queue,
            1,
            self.preview.size,
            game_render,
        );
        let vp = CameraUniform::new(camera, world, size);
        self.queue
            .write_buffer(&self.camera_buffer, 0, bytemuck::bytes_of(&vp));
        let (lighting, restrictions, paths) = Lighting2D::from_world(world);
        let vertices_bytes: &[u8] = bytemuck::cast_slice(&paths);
        let bytes = vertices_bytes.len() as u64;
        if bytes > self.light_paths.size() {
            let limit = u64::from(self.device.limits().max_storage_buffer_binding_size);
            anyhow::ensure!(bytes <= limit, "Freeform light paths exceed adapter storage capacity");
            self.light_paths = Self::light_path_buffer(&self.device, bytes.next_power_of_two().min(limit));
            self.bindings = Self::light_bindings(&self.device,&self.scene_layout,&self.camera_buffer,&self.lights,&self.light_paths);
            self.preview_bindings = Self::light_bindings(&self.device,&self.scene_layout,&self.preview_buffer,&self.lights,&self.light_paths);
        }
        if bytes != 0 { self.queue.write_buffer(&self.light_paths,0,vertices_bytes); }
        self.queue
            .write_buffer(&self.lights, 0, bytemuck::bytes_of(&lighting));
        self.sync_sprite_uploads(world);
        self.sync_materials(world);
        let mut vertices = Vec::new();
        let mut batches = Vec::new();
        let mut sprites: Vec<_> = world
            .query::<(
                &Transform,
                &Sprite,
                Option<&SpriteTexture>,
                Option<&SpriteRenderContext>,
            )>()
            .iter()
            .map(|(entity, (t, s, texture, context))| {
                let mut draw =
                    SpriteDraw::new(world, *t, *s, DrawTexture::from(texture), entity, context);
                if world.get::<&crate::video::VideoFrame2D>(entity).is_ok() {
                    draw.sprite.uv = [0.0, 0.0, 1.0, 1.0];
                    draw.blend = None;
                }
                draw.skin = world
                    .get::<&crate::rig2d::SkinnedSprite2D>(entity)
                    .is_ok()
                    .then_some(entity);
                draw
            })
            .collect();
        for (entity, (transform, grid, tilemap, context)) in world
            .query::<(
                &Transform,
                &crate::tiles::Grid2D,
                &crate::tiles::Tilemap2D,
                Option<&SpriteRenderContext>,
            )>()
            .iter()
        {
            sprites.extend(tilemap.sprite_draws(*grid, *transform).map(|(t, s, matrix)| {
                let mut draw = SpriteDraw::new(world, t, s, DrawTexture::Atlas, entity, context);
                draw.shader_user_value = tilemap.shader_user_value;
                draw.tile_layout = grid.layout;
                draw.tile_matrix = matrix;
                draw
            }));
        }
        let main_camera = Mat4::from_cols_array(&vp.view_projection);
        let preview_camera = gui
            .preview
            .as_ref()
            .map(|(_, camera)| camera.view_projection_for_target(self.preview.size));
        let both = [main_camera, preview_camera.unwrap_or(main_camera)];
        let camera_count = 1 + usize::from(preview_camera.is_some());
        for (_, (map, grid, transform)) in world
            .query::<(&mut crate::tiles::Tilemap2D, &crate::tiles::Grid2D, &Transform)>().iter()
        {
            map.update_animation_visibility(*grid, transform.matrix(), &both[..camera_count]);
        }
        let sprite_count = sprites.len();
        sprites.retain(|draw| draw.visible_in(&both[..camera_count]));
        self.visible_sprite_owners.clear();
        let cameras = &both[..camera_count];
        let owners = &mut self.visible_sprite_owners;
        let culled_sprites = sprite_count - sprites.len();
        sprites.sort_by(SpriteDraw::compare_order);
        for draw in sprites {
            let start = vertices.len() as u32;
            let context = draw
                .context
                .and_then(|entity| world.get::<&SpriteRenderContext>(entity).ok());
            if let Some(context) = context.filter(|context| !context.masks.is_empty()) {
                let masks: Vec<_> = context
                    .masks
                    .iter()
                    .filter_map(|&mask| {
                        let transform = world.get::<&Transform>(mask).ok()?;
                        let bounds = world.get::<&SpriteMask2D>(mask).ok()?;
                        Some((transform.matrix().inverse(), bounds.size * 0.5))
                    })
                    .collect();
                let mut original = Vec::with_capacity(6);
                draw.geometry(&mut original, world);
                clipped_triangles(&mut vertices, &original, &masks);
            } else {
                draw.geometry(&mut vertices, world);
            }
            let submitted = &vertices[start as usize..];
            if draw.skin.is_some() || draw.outline.is_some() || draw.context.is_some() {
                visibility::record(owners, draw.owner, cameras, submitted);
            } else if !submitted.is_empty() {
                owners.insert(draw.owner);
            }
            let mut mask = u32::MAX;
            for (index, layers) in &restrictions {
                if !layers.contains(&draw.layer.0) {
                    mask &= !(1u32 << index);
                }
            }
            if mask != u32::MAX || draw.shader_user_value != 0 {
                for vertex in &mut vertices[start as usize..] {
                    vertex.light_mask = mask;
                    vertex.shader_user_value = draw.shader_user_value;
                }
            }
            record_batch(
                &mut batches,
                draw.texture,
                draw.shader,
                draw.normal,
                start..vertices.len() as u32,
            );
        }
        let atlas_geometry_start = vertices.len() as u32;
        for (_, (transform,point)) in world.query::<(&Transform,&crate::physics::draw::DebugPoint2D)>().iter() {
            let center=transform.matrix().transform_point3(point.location.extend(0.)).to_array();
            for (x,y) in [(-1.,-1.),(1.,-1.),(1.,1.),(-1.,-1.),(1.,1.),(-1.,1.)] {
                vertices.push(Vertex{position:center,uv:[x,y],blend_uv:[point.radius,0.,0.],color:point.color,lit:-2.,light_mask:u32::MAX,..Vertex::zeroed()});
            }
        }
        for (_, (transform, fill)) in world.query::<(&Transform,&crate::physics::draw::DebugFill2D)>().iter() {
            let matrix=transform.matrix();
            for edge in fill.hull[1..].windows(2) {
                vertices.extend([fill.hull[0],edge[0],edge[1]].map(|p| Vertex {
                    position:matrix.transform_point3(p.extend(0.)).to_array(), color:fill.color, lit:-1., light_mask:u32::MAX,
                    ..Vertex::zeroed()
                }));
            }
        }
        for (owner, (transform, line)) in world.query::<(&Transform, &Line2D)>().iter() {
            let start = vertices.len();
            let matrix = transform.matrix();
            let mut draw_segment = |from: Vec2, to: Vec2| {
                solid_segment(
                    &mut vertices,
                    matrix.transform_point3(from.extend(0.0)),
                    matrix.transform_point3(to.extend(0.0)),
                    line.width,
                    line.color,
                );
            };
            for points in line.points.windows(2) {
                draw_segment(points[0], points[1]);
            }
            if line.closed {
                if let (Some(&first), Some(&last)) = (line.points.first(), line.points.last()) {
                    draw_segment(last, first);
                }
            }
            visibility::record(owners, owner, cameras, &vertices[start..]);
        }
        for (owner, (trail, history)) in world.query::<(&Trail2D, &TrailHistory2D)>().iter() {
            let start = vertices.len();
            for (&(from, age), &(to, _)) in history.points.iter().zip(history.points.iter().skip(1))
            {
                let mut color = trail.color;
                color[3] *= (1.0 - age / trail.lifetime).clamp(0.0, 1.0);
                solid_segment(&mut vertices, from, to, trail.width, color);
            }
            visibility::record(owners, owner, cameras, &vertices[start..]);
        }
        use crate::particles::{ParticleRenderer2D, ParticleState2D, ParticleSystem2D};
        for (owner, (system, renderer, particles)) in world
            .query::<(&ParticleSystem2D, &ParticleRenderer2D, &ParticleState2D)>()
            .iter()
        {
            let start = vertices.len();
            for particle in &particles.particles {
                let age = particle.age / system.lifetime;
                solid_quad(
                    &mut vertices,
                    Transform::at(particle.position),
                    Vec2::splat(renderer.size_at(age)),
                    renderer.color_at(age),
                );
            }
            visibility::record(owners, owner, cameras, &vertices[start..]);
        }
        record_batch(&mut batches,DrawTexture::Atlas,None,None,atlas_geometry_start..vertices.len() as u32);
        let mut record_shape=|owner:hecs::Entity,range:Range<u32>,section:Option<&SpriteTexture>| {
            let texture=world.get::<&SpriteTexture>(owner).ok();
            let shader=world.get::<&crate::render_components::SpriteShader>(owner).ok().map(|s|s.id);
            let normal=world.get::<&crate::render_components::SpriteNormal>(owner).ok().map(|n|Arc::as_ptr(&n.0) as usize);
            record_batch(&mut batches,DrawTexture::from(section.or(texture.as_deref())),shader,normal,range);
        };
        for (owner, (transform, spline, style, enabled)) in world
            .query::<(
                &Transform,
                &crate::spline::Spline2D,
                &crate::spline::SpriteShapeStyle2D,
                Option<&crate::spline::ShapeEnabled>,
            )>()
            .iter()
        {
            if enabled.is_some_and(|enabled| !enabled.0) {
                continue;
            }
            if world.entity(owner).is_ok_and(|e|e.has::<crate::spline::mesh::SpriteShapeMesh2D>()) {continue;}
            let start=vertices.len() as u32;
            append_spline(&mut vertices,spline,*transform,*style, crate::spline::Spline2D::SAMPLES_PER_SEGMENT, 0., |_,_,_,_| {});
            visibility::record(owners, owner, cameras, &vertices[start as usize..]);
            record_shape(owner,start..vertices.len() as u32,None);
        }
        for (owner, (transform,mesh,style,enabled)) in world.query::<(&Transform,&crate::spline::mesh::SpriteShapeMesh2D,Option<&crate::spline::SpriteShapeStyle2D>,Option<&crate::spline::ShapeEnabled>)>().iter(){
            if enabled.is_some_and(|s|!s.0){continue;}
            if let Some([min,max])=mesh.local_bounds {
                if !both[..camera_count].iter().any(|camera|intersects_clip_rect(*camera*transform.matrix(),min.truncate(),max.truncate())) {continue;}
            }
            let start=vertices.len() as u32;
            append_spline_channels(&mut vertices,mesh,*transform,style.copied().unwrap_or_default(),|texture,range|record_shape(owner,range,texture));
            visibility::record(owners, owner, cameras, &vertices[start as usize..]);

        }
        let game_vertices = vertices.len() as u32;
        if debug {
            for (_, (transform, compound, zone)) in world
                .query::<(
                    &Transform,
                    &crate::object_components::CompoundCollider2D,
                    Option<&crate::components::TriggerZone2D>,
                )>()
                .iter()
            {
                let color = collider_gizmo_color(None, zone.is_some());
                for polygon in &compound.polygons {
                    for path in polygon.paths(){path_collider_outline(&mut vertices,*transform,path,true,color);}
                }
                for edge in &compound.edges {
                    path_collider_outline(&mut vertices, *transform, &edge.points, false, color);
                }
            }
            use crate::components::{
                CapsuleCollider2D, CircleCollider2D, Collider2D, EdgeCollider2D,
                PlatformEffector2D, PolygonCollider2D, TriggerZone2D,
            };
            use crate::tiles::{Grid2D, Tilemap2D};
            for (entity, (t, collider, effector, trigger)) in world
                .query::<(
                    &Transform,
                    &Collider2D,
                    Option<&PlatformEffector2D>,
                    Option<&TriggerZone2D>,
                )>()
                .iter()
            {
                let pose = collider_pose(world, entity, *t);
                let h = collider.half_extents;
                path_collider_outline(
                    &mut vertices,
                    pose,
                    &[-h, Vec2::new(h.x, -h.y), h, Vec2::new(-h.x, h.y)],
                    true,
                    collider_gizmo_color(effector, trigger.is_some()),
                );
            }
            for (entity, (transform, circle, trigger)) in world
                .query::<(&Transform, &CircleCollider2D, Option<&TriggerZone2D>)>()
                .iter()
            {
                rounded_collider_outline(
                    &mut vertices,
                    collider_pose(world, entity, *transform),
                    (*circle).into(),
                    collider_gizmo_color(None, trigger.is_some()),
                );
            }
            for (entity, (transform, capsule, trigger)) in world
                .query::<(&Transform, &CapsuleCollider2D, Option<&TriggerZone2D>)>()
                .iter()
            {
                rounded_collider_outline(
                    &mut vertices,
                    collider_pose(world, entity, *transform),
                    (*capsule).into(),
                    collider_gizmo_color(None, trigger.is_some()),
                );
            }
            for (_, (transform, polygon, trigger)) in world
                .query::<(&Transform, &PolygonCollider2D, Option<&TriggerZone2D>)>()
                .iter()
            {
                for path in polygon.paths(){path_collider_outline(&mut vertices,*transform,path,true,collider_gizmo_color(None, trigger.is_some()));}
            }
            for (_, (transform, edge, effector, trigger)) in world
                .query::<(
                    &Transform,
                    &EdgeCollider2D,
                    Option<&PlatformEffector2D>,
                    Option<&TriggerZone2D>,
                )>()
                .iter()
            {
                path_collider_outline(
                    &mut vertices,
                    *transform,
                    &edge.points,
                    false,
                    collider_gizmo_color(effector, trigger.is_some()),
                );
            }
            for (_, (transform, grid, map, _)) in world
                .query::<(&Transform, &Grid2D, &Tilemap2D, &TriggerZone2D)>()
                .iter()
            {
                for (position, collider) in map.obstacles(*grid, *transform) {
                    box_collider_outline(
                        &mut vertices,
                        position.extend(transform.position.z),
                        collider,
                        TRIGGER_COLOR,
                    );
                }
                for polygon in map.cell_contours(*grid) {
                    for path in polygon.paths(){path_collider_outline(&mut vertices,*transform,path,true,TRIGGER_COLOR);}
                }
            }
        }
        for (_, (transform, sprite, _)) in world
            .query::<(&Transform, &Sprite, &crate::editor::EditorSelection)>()
            .iter()
        {
            let h = sprite.size * 0.5;
            for (offset, size) in [
                (Vec2::new(0.0, h.y), Vec2::new(sprite.size.x, 0.045)),
                (Vec2::new(0.0, -h.y), Vec2::new(sprite.size.x, 0.045)),
                (Vec2::new(h.x, 0.0), Vec2::new(0.045, sprite.size.y)),
                (Vec2::new(-h.x, 0.0), Vec2::new(0.045, sprite.size.y)),
            ] {
                let edge = Transform {
                    position: transform.matrix().transform_point3(offset.extend(0.03)),
                    ..*transform
                };
                quad(
                    &mut vertices,
                    edge,
                    Sprite::solid(size, [1.0, 0.7, 0.15, 1.0]),
                    false,
                );
            }
        }
        record_batch(
            &mut batches,
            DrawTexture::Atlas,
            None,
            None,
            game_vertices..vertices.len() as u32,
        );
        let bytes = bytemuck::cast_slice(&vertices);
        let scene_draws = self
            .scene_draw_limit
            .unwrap_or(batches.len())
            .min(batches.len());
        if let Some(trace) = &mut self.trace {
            trace.gpu = self.gpu_timing.as_ref().and_then(capture::Timing::latest);
            trace.bloom_passes = [self.bloom.input(0).is_some(), self.bloom.input(1).is_some()];
            trace.allocated_render_bytes = self.capacity as u64
                + [&self.viewport, &self.preview]
                    .into_iter()
                    .map(|target| u64::from(target.size[0]) * u64::from(target.size[1]) * 8)
                    .sum::<u64>()
                + u64::from(self.config.width) * u64::from(self.config.height) * 4;
            trace.scene_size = size;
            trace.culled_sprites = culled_sprites;
            trace.preview_size = gui.preview.as_ref().map(|_| self.preview.size);
            trace.scene_draws = scene_draws;
            trace.game_draws = trace.preview_size.map_or(0, |_| {
                batches
                    .iter()
                    .take_while(|batch| batch.vertices.start < game_vertices)
                    .count()
            });
            trace.vertex_bytes = bytes.len();
            trace.ambient = [
                lighting.ambient_count[0],
                lighting.ambient_count[1],
                lighting.ambient_count[2],
            ];
            trace.point_lights = lighting.ambient_count[3] as usize;
            trace.ignored_lights = world
                .query::<(&Transform, &Light2D)>()
                .iter()
                .filter(|(_, (_, light))| !light.global)
                .count()
                .saturating_sub(trace.point_lights);
            trace.batches = batches
                .iter()
                .map(|batch| RenderBatch {
                    texture: match batch.texture {
                        DrawTexture::Atlas => "Project atlas",
                        DrawTexture::Image(_) => "Sprite image",
                        DrawTexture::Missing => "Missing texture",
                    },
                    vertices: batch.vertices.clone(),
                })
                .collect();
        }
        if bytes.len() > self.capacity {
            self.capacity = bytes.len().next_power_of_two();
            self.vertices = Self::create_vertices(&self.device, self.capacity);
        }
        if !bytes.is_empty() {
            self.queue.write_buffer(&self.vertices, 0, bytes);
        }
        let view = frame.texture.create_view(&Default::default());
        let gui_view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.config.format.remove_srgb_suffix()),
            ..Default::default()
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: gui.pixels_per_point,
        };
        let extra_commands = self.gui.update_buffers(
            &self.device,
            &self.queue,
            &mut encoder,
            &gui.primitives,
            &screen,
        );
        let measure_gpu = self.trace.is_some()
            && self
                .gpu_timing
                .as_ref()
                .is_some_and(|timing| !timing.pending());
        let hdr_requested = self.wants_hdr_capture();
        if hdr_requested {
            let (dimensions, settings) = if gui.preview.is_some() {
                (self.preview.size, game_render)
            } else {
                (size, camera.render)
            };
            let target = self.hdr_capture.get_or_insert_with(||
                hdr::Target::new(&self.device, &self.pipeline_layout, dimensions));
            target.prepare(&self.device, &self.queue, dimensions, settings);
        }
        let timing = self.gpu_timing.as_ref().filter(|_| measure_gpu);
        let mut draw = |color: &wgpu::TextureView,
                        depth: &wgpu::TextureView,
                        bindings: &wgpu::BindGroup,
                        count: u32,
                        draw_limit: usize,
                        timer: Option<u32>| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: color,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.018,
                            g: 0.027,
                            b: 0.045,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timing.zip(timer).map(|(timing, slot)| timing.pass(slot)),
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, bindings, &[]);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            let mut previous = None;
            for batch in batches.iter().take(draw_limit) {
                if batch.vertices.start >= count {
                    break;
                }
                if previous != Some(batch.shader) {
                    let pipeline = batch
                        .shader
                        .and_then(|key| self.materials.get(&(key, timer.is_none())))
                        .and_then(|pipeline| pipeline.as_ref())
                        .unwrap_or_else(|| if timer.is_some() {
                            &self.pipeline
                        } else {
                            &self.hdr_capture.as_ref().unwrap().pipeline
                        });
                    pass.set_pipeline(pipeline);
                    previous = Some(batch.shader);
                }
                pass.set_bind_group(1, self.texture_binding(batch.texture), &[]);
                let normal = batch
                    .normal
                    .and_then(|key| self.normal_uploads.get(&key))
                    .and_then(|upload| upload.binding.as_ref())
                    .unwrap_or(&self.flat_normal);
                pass.set_bind_group(2, normal, &[]);
                pass.draw(batch.vertices.start..batch.vertices.end.min(count), 0..1);
            }
        };
        if gui.preview.is_some() {
            draw(
                self.bloom.input(1).unwrap_or(&self.preview.view),
                &self.preview.depth,
                &self.preview_bindings,
                game_vertices,
                batches.len(),
                Some(0),
            );
        }
        let (color, depth) = if gui.viewport_size.is_some() {
            (&self.viewport.view, &self.viewport.depth)
        } else {
            (&view, &self.depth)
        };
        draw(
            self.bloom.input(0).unwrap_or(color),
            depth,
            &self.bindings,
            vertices.len() as u32,
            scene_draws,
            Some(if gui.preview.is_some() { 2 } else { 0 }),
        );
        if hdr_requested {
            let target = self.hdr_capture.as_ref().unwrap();
            let input = target.bloom.input(0).unwrap_or(&target.view);
            if gui.preview.is_some() {
                draw(input, &self.preview.depth, &self.preview_bindings, game_vertices, batches.len(), None);
            } else {
                draw(input, depth, &self.bindings, vertices.len() as u32, scene_draws, None);
            }
            target.bloom.composite(&mut encoder, 0, &target.view);
        }
        self.bloom.composite(&mut encoder, 0, color);
        self.bloom.composite(&mut encoder, 1, &self.preview.view);
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Editor UI"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &gui_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: if gui.viewport_size.is_some() {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: timing
                    .map(|timing| timing.pass(if gui.preview.is_some() { 4 } else { 2 })),
                occlusion_query_set: None,
            });
            self.gui
                .render(&mut pass.forget_lifetime(), &gui.primitives, &screen);
        }
        if let Some(timing) = timing {
            timing.resolve(&mut encoder, gui.preview.is_some());
        }
        if self.capture_pending.is_none() {
            if let Some(path) = self.capture_requests.pop_front() {
                let target = if hdr_requested {
                    self.hdr_capture.as_ref().map(|t| &t.texture)
                } else if gui.preview.is_some() {
                    Some(&self.preview.texture)
                } else if gui.viewport_size.is_some() {
                    Some(&self.viewport.texture)
                } else {
                    None
                };
                if let Some(target) = target {
                    match capture::ImageReadback::start(
                        &self.device,
                        &mut encoder,
                        target,
                        path,
                    ) {
                        Ok(capture) => self.capture_pending = Some(capture),
                        Err(error) => log::warn!("Frame capture: {error:#}"),
                    }
                }
            }
        }
        self.queue
            .submit(extra_commands.into_iter().chain(Some(encoder.finish())));
        if measure_gpu {
            if let Some(timing) = &mut self.gpu_timing {
                timing.read(gui.preview.is_some());
            }
        }
        if let Some(capture) = &mut self.capture_pending {
            capture.read();
        }
        frame.present();
        Ok(())
    }
}

fn sprite_pipeline(
    device: &wgpu::Device,
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
    shader: &wgpu::ShaderModule,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("Sprites and meshes"),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &ATTRIBUTES,
            }],
        },
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: None,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
            depth_write_enabled: true,
            depth_compare: wgpu::CompareFunction::LessEqual,
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        multiview: None,
        cache: None,
    })
}

const DEFAULT_SPRITE_SHADER: &str =
    "fn sprite_graph(texel: vec4<f32>) -> vec4<f32> { return texel; }";

fn with_sprite_shader(source: &str) -> String {
    include_str!("shader.wgsl").replacen(DEFAULT_SPRITE_SHADER, source, 1)
}

const SOLID_COLLIDER_COLOR: [f32; 4] = [0.2, 1.0, 0.6, 1.0];
const TRIGGER_COLOR: [f32; 4] = [0.82, 0.52, 1.0, 1.0];

fn collider_gizmo_color(
    effector: Option<&crate::components::PlatformEffector2D>,
    trigger: bool,
) -> [f32; 4] {
    if trigger {
        TRIGGER_COLOR
    } else if effector.is_some_and(|effector| effector.one_way) {
        [0.3, 0.8, 1.0, 1.0]
    } else {
        SOLID_COLLIDER_COLOR
    }
}

fn box_collider_outline(
    vertices: &mut Vec<Vertex>,
    position: Vec3,
    collider: crate::components::Collider2D,
    color: [f32; 4],
) {
    let h = collider.half_extents;
    path_collider_outline(
        vertices,
        Transform::at(position),
        &[-h, Vec2::new(h.x, -h.y), h, Vec2::new(-h.x, h.y)],
        true,
        color,
    );
}

fn rounded_collider_outline(
    vertices: &mut Vec<Vertex>,
    transform: Transform,
    shape: crate::physics::CollisionShape2D,
    color: [f32; 4],
) {
    const ARC_STEPS: usize = 10;
    let center = transform.position + Vec3::Z * 2.0 + transform.rotation * shape.offset.extend(0.0);
    let mut points = [Vec2::ZERO; 4 * (ARC_STEPS + 1)];
    for (quadrant, corner) in [
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
    ]
    .into_iter()
    .enumerate()
    {
        for step in 0..=ARC_STEPS {
            let angle =
                (quadrant as f32 + step as f32 / ARC_STEPS as f32) * std::f32::consts::FRAC_PI_2;
            points[quadrant * (ARC_STEPS + 1) + step] =
                corner * shape.half_extents + Vec2::from_angle(angle) * shape.radius;
        }
    }
    for (from, to) in points.into_iter().zip(points.into_iter().cycle().skip(1)) {
        collider_gizmo_line(
            vertices,
            center + transform.rotation * from.extend(0.0),
            center + transform.rotation * to.extend(0.0),
            color,
        );
    }
}

fn append_spline(
    vertices: &mut Vec<Vertex>,
    spline: &crate::spline::Spline2D,
    transform: Transform,
    style: crate::spline::SpriteShapeStyle2D,
    steps:usize,
    fill_offset:f32,
    mut section: impl FnMut(i32, i32, bool, usize),
) {
    let start = vertices.len();
    let path = spline.curve_with_detail(transform,steps);
    if spline.closed && style.filled && path.points.len() > 3 {
        let step = (path.points.len() / 64).max(1);
        let points: Vec<_> = path.points[..path.points.len() - 1]
            .iter()
            .step_by(step)
            .map(|point| point.truncate())
            .collect();
        let points = crate::spline::profile::offset_fill(points,fill_offset);
        if let Some(parts) = crate::polygon::decompose(&points) {
            let (min, max) = points.iter().fold(
                (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY)),
                |(min, max), &point| (min.min(point), max.max(point)),
            );
            let mut triangle = |points: [Vec2; 3]| {
                vertices.extend(points.map(|point| {
                    let (uv, lit) = style.fill_uv.map_or(([0.0; 2], -1.0), |[u0, v0, u1, v1]| {
                        let p = (point - min) / (max - min).max(Vec2::splat(0.0001));
                        ([u0 + (u1 - u0) * p.x, v1 + (v0 - v1) * p.y], 0.0)
                    });
                    Vertex {
                        position: point.extend(transform.position.z).to_array(),
                        uv,
                        color: style.color,
                        lit,
                        blend_uv: [0.0; 3],
                        light_mask: u32::MAX,
                        shader_user_value: style.shader_user_value,
                        third_uv: [0.0; 3],
                    }
                }));
            };
            match parts {
                crate::polygon::ConvexParts::Contour(points) => {
                    for edge in points[1..].windows(2) {
                        triangle([points[0], edge[0], edge[1]]);
                    }
                }
                crate::polygon::ConvexParts::Triangles(triangles) => {
                    for points in triangles {
                        triangle(points);
                    }
                }
            }
        }
    }
    let fill_count = vertices.len() - start;
    if fill_count > 0 {
        section(0, -1, style.fill_uv.is_some(), fill_count);
    }
    append_spline_edge(vertices, &path.points, spline, style, steps, section);
    for v in &mut vertices[start..] {
        v.shader_user_value = style.shader_user_value;
    }
}
pub(crate) fn bake_spline_channels(
    spline: &crate::spline::Spline2D,
    style: crate::spline::SpriteShapeStyle2D,
) -> anyhow::Result<crate::spline::mesh::SpriteShapeMesh2D> {
    bake_spline_detail(spline,style,crate::spline::Spline2D::SAMPLES_PER_SEGMENT)
}
pub(crate) fn bake_spline_detail(
    spline:&crate::spline::Spline2D,
    style:crate::spline::SpriteShapeStyle2D,
    steps:usize,
)->anyhow::Result<crate::spline::mesh::SpriteShapeMesh2D>{
    bake_spline_with_offset(spline,style,steps,0.)
}

pub(crate) fn bake_spline_with_offset(
    spline:&crate::spline::Spline2D,
    style:crate::spline::SpriteShapeStyle2D,
    steps:usize,
    fill_offset:f32,
)->anyhow::Result<crate::spline::mesh::SpriteShapeMesh2D>{
    use crate::spline::mesh::*;
    anyhow::ensure!(steps>0 && spline.valid() && style.valid() && fill_offset.is_finite(), "Invalid sprite shape");
    let mut vertices = Vec::new();
    let mut mesh = SpriteShapeMesh2D::default();
    append_spline(
        &mut vertices,
        spline,
        Default::default(),
        style,
        steps,
        fill_offset,
        |geometry_index, sprite_index, textured, count| {
            mesh.segments.push(ShapeSegment2D {
                geometry_index,
                sprite_index,
                vertex_count: count,
                index_count: count,
            });
            mesh.textured.push(textured);
        },
    );
    let buffers = mesh.channels(
        vertices.len(),
        ShapeChannels2D {
            colors: true,
            ..Default::default()
        },
    );
    let colors = buffers.colors.unwrap();
    for (i, v) in vertices.iter().enumerate() {
        buffers.positions[i] = Vec3::from_array(v.position);
        buffers.uv[i] = Vec2::from_array(v.uv);
        colors[i] = v.color.map(|x| (255. * x.clamp(0., 1.)).round() as u8);
    }
    let mut start = 0;
    for section in &mesh.segments {
        let end = start + section.index_count;
        for (i, index) in mesh.indices[start..end].iter_mut().enumerate() {
            *index = u16::try_from(i)?;
        }
        start = end;
    }
    let bounds = mesh.bounds();
    *mesh.bounds_buffer() = bounds;
    Ok(mesh)
}

fn append_spline_channels(
    vertices:&mut Vec<Vertex>, mesh:&crate::spline::mesh::SpriteShapeMesh2D,
    transform:Transform, style:crate::spline::SpriteShapeStyle2D,
    mut submit:impl FnMut(Option<&SpriteTexture>,Range<u32>),
){
    if mesh.validate().is_err(){mesh.set_mesh_count(0);return;}
    let mut groups=Vec::<(bool, DrawTexture, Option<&SpriteTexture>, Vec<(usize,usize,Range<usize>)>)>::new();
    let mut offset=0;
    let mut first=0;
    for (n,segment) in mesh.segments.iter().enumerate(){
        let end=first+segment.index_count;
        if first!=end {
            let fill=segment.sprite_index==-1;
            let image=if fill {mesh.fill_texture.as_ref()} else {
                usize::try_from(segment.sprite_index).ok().and_then(|i|mesh.sprite_textures.get(i))
            };
            let key=DrawTexture::from(image);
            let group=groups.iter().position(|g|g.0==fill && g.1==key).unwrap_or_else(||{
                groups.push((fill,key,image,Vec::new()));
                groups.len()-1
            });
            groups[group].3.push((n,offset,first..end));
        }
        first=end;
        offset+=segment.vertex_count;
    }
    let count=groups.len();
    let matrix=transform.matrix();
    for (_,_,texture,sections) in groups {
        let start=vertices.len() as u32;
        for (n,offset,range) in sections {
            for &idx in &mesh.indices[range] {
                let i=offset+usize::from(idx);
                vertices.push(Vertex{
                    position:matrix.transform_point3(mesh.positions[i]).to_array(),uv:mesh.uv[i].to_array(),
                    color:if mesh.layout.colors{mesh.colors[i].map(|v|f32::from(v)/255.)}else{style.color},
                    lit:if texture.is_some() || mesh.textured.get(n).copied().unwrap_or(true){0.}else{-1.},
                    light_mask:u32::MAX,shader_user_value:style.shader_user_value,..Vertex::zeroed()
                });
            }
        }
        submit(texture,start..vertices.len() as u32);
    }
    mesh.set_mesh_count(count);
}
fn collider_pose(world: &hecs::World, entity: hecs::Entity, transform: Transform) -> Transform {
    let angle = world
        .get::<&crate::physics::CollisionSettings2D>(entity)
        .ok()
        .filter(|settings| settings.follow_rotation)
        .map_or(0.0, |_| transform.rotation.to_euler(glam::EulerRot::XYZ).2);
    Transform {
        position: transform.position,
        rotation: glam::Quat::from_rotation_z(angle),
        ..Default::default()
    }
}

fn path_collider_outline(
    vertices: &mut Vec<Vertex>,
    transform: Transform,
    points: &[Vec2],
    closed: bool,
    color: [f32; 4],
) {
    let matrix = transform.matrix();
    let world = |point: Vec2| matrix.transform_point3(point.extend(0.0)) + Vec3::Z * 2.0;
    let draw = |vertices: &mut Vec<Vertex>, a: Vec2, b: Vec2| {
        collider_gizmo_line(vertices, world(a), world(b), color)
    };
    for pair in points.windows(2) {
        draw(vertices, pair[0], pair[1]);
    }
    if closed {
        if let (Some(&first), Some(&last)) = (points.first(), points.last()) {
            draw(vertices, last, first);
        }
    }
}

fn collider_gizmo_line(vertices: &mut Vec<Vertex>, from: Vec3, to: Vec3, color: [f32; 4]) {
    let edge = (to - from).truncate();
    let length = edge.length();
    if length <= 0.00001 {
        return;
    }
    let transform = Transform {
        position: (from + to) * 0.5,
        rotation: glam::Quat::from_rotation_z(edge.y.atan2(edge.x)),
        ..Default::default()
    };
    quad(
        vertices,
        transform,
        Sprite::solid(Vec2::new(length, 0.035), color),
        false,
    );
}

fn solid_segment(output: &mut Vec<Vertex>, from: Vec3, to: Vec3, width: f32, color: [f32; 4]) {
    let direction = (to - from).truncate();
    let length = direction.length();
    if length <= 1e-5 {
        return;
    }
    let transform = Transform {
        position: (from + to) * 0.5,
        rotation: glam::Quat::from_rotation_z(direction.y.atan2(direction.x)),
        ..Default::default()
    };
    solid_quad(output, transform, Vec2::new(length, width), color);
}

fn append_spline_edge(
    output: &mut Vec<Vertex>,
    points: &[Vec3],
    spline: &crate::spline::Spline2D,
    style: crate::spline::SpriteShapeStyle2D,
    steps:usize,
    mut section: impl FnMut(i32, i32, bool, usize),
) {
    if points.len() < 2 {
        return;
    }
    let segment = |from: usize, to: usize| {
        (points[to] - points[from])
            .truncate()
            .try_normalize()
            .unwrap_or(Vec2::X)
    };
    let offset = |index: usize| {
        let last = points.len() - 1;
        let previous = if index > 0 {
            segment(index - 1, index)
        } else if spline.closed {
            segment(last - 1, last)
        } else {
            segment(0, 1)
        };
        let next = if index < last {
            segment(index, index + 1)
        } else if spline.closed {
            segment(0, 1)
        } else {
            previous
        };
        let normal = (previous + next).try_normalize().unwrap_or(next).perp();
        normal
            * (spline.sample_height(index,steps) * style.width * 0.5
                / normal.dot(next.perp()).abs().max(0.5))
    };
    let mut distance = 0.0;

    for (knot, first) in (0..points.len() - 1).step_by(steps).enumerate() {
        let section_start = output.len();
        let sprite = spline.node(knot).unwrap().sprite_index;
        let uv = usize::try_from(sprite)
            .ok()
            .and_then(|i| spline.edge_sprites.get(i).copied())
            .or(style.edge_uv);
        let [u0, v0, u1, v1] = uv.unwrap_or([0.; 4]);
        for index in first..(first + steps).min(points.len() - 1) {
            let points = &points[index..=index + 1];
            let length = points[0].distance(points[1]);
            if length <= 1e-6 {
                continue;
            }
            let left = offset(index);
            let right = offset(index + 1);
            let mut start = 0.0;
            for section in 0..64 {
                let phase = ((distance + start) / style.edge_repeat).fract();
                let remaining = length - start;
                let end = if uv.is_none() || section == 63 {
                    length
                } else {
                    start + remaining.min(((1.0 - phase) * style.edge_repeat).max(1e-5))
                };
                let vertex = |local: f32, along: f32, side: f32, v: f32| Vertex {
                    blend_uv: [0.0; 3],
                    light_mask: u32::MAX,
                    shader_user_value: 0,
                    third_uv: [0.0; 3],
                    position: (points[0].lerp(points[1], local / length)
                        + left.lerp(right, local / length).extend(0.0) * side)
                        .to_array(),
                    uv: [u0 + (u1 - u0) * along, v],
                    color: style.color,
                    lit: if uv.is_some() { 0. } else { -1. },
                };
                let finish = (phase + (end - start) / style.edge_repeat).min(1.0);
                let a = vertex(start, phase, -1.0, v1);
                let b = vertex(end, finish, -1.0, v1);
                let c = vertex(end, finish, 1.0, v0);
                let d = vertex(start, phase, 1.0, v0);
                output.extend([a, b, c, a, c, d]);
                start = end;
                if length - start <= 1e-5 {
                    break;
                }
            }
            distance += length;
        }
        if output.len() > section_start {
            section(
                knot as i32 + 1,
                sprite,
                uv.is_some(),
                output.len() - section_start,
            );
        }
    }
}

fn solid_quad(output: &mut Vec<Vertex>, transform: Transform, size: Vec2, color: [f32; 4]) {
    let start = output.len();
    quad(output, transform, Sprite::solid(size, color), false);
    for vertex in &mut output[start..] {
        vertex.lit = -1.0;
    }
}

fn clipped_triangles(output: &mut Vec<Vertex>, original: &[Vertex], masks: &[(glam::Mat4, Vec2)]) {
    for triangle in original.as_chunks::<3>().0 {
        let mut polygon = triangle.to_vec();
        let mut clipped = Vec::with_capacity(8);
        for &(inverse, half) in masks {
            for (axis, sign) in [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0)] {
                let distance = |vertex: Vertex| {
                    half[axis]
                        - sign * inverse.transform_point3(Vec3::from_array(vertex.position))[axis]
                };
                clipped.clear();
                if let Some(&last) = polygon.last() {
                    let mut previous = last;
                    let mut before = distance(previous);
                    for &vertex in &polygon {
                        let after = distance(vertex);
                        if (before >= 0.0) != (after >= 0.0) {
                            let t = before / (before - after);
                            clipped.push(Vertex {
                                light_mask: vertex.light_mask,
                                shader_user_value: vertex.shader_user_value,
                                third_uv: Vec3::from_array(previous.third_uv)
                                    .lerp(Vec3::from_array(vertex.third_uv), t)
                                    .to_array(),
                                blend_uv: Vec3::from_array(previous.blend_uv)
                                    .lerp(Vec3::from_array(vertex.blend_uv), t)
                                    .to_array(),
                                position: Vec3::from_array(previous.position)
                                    .lerp(Vec3::from_array(vertex.position), t)
                                    .to_array(),
                                uv: Vec2::from_array(previous.uv)
                                    .lerp(Vec2::from_array(vertex.uv), t)
                                    .to_array(),
                                ..vertex
                            });
                        }
                        if after >= 0.0 {
                            clipped.push(vertex);
                        }
                        previous = vertex;
                        before = after;
                    }
                }
                std::mem::swap(&mut clipped, &mut polygon);
            }
        }
        for edge in polygon.get(1..).unwrap_or_default().windows(2) {
            output.extend([polygon[0], edge[0], edge[1]]);
        }
    }
}

fn skinned_sprite(
    output: &mut Vec<Vertex>,
    transform: Transform,
    sprite: Sprite,
    rig: &crate::rig2d::Rig,
    matrices: &[glam::Affine2],
) {
    let transform = transform.matrix();
    let [u0, v0, u1, v1] = sprite.uv;
    let vertex = |index| {
        let rest = rig.vertex_uv(index);
        let point = rig.vertex(index, matrices);
        let local = Vec3::new(
            (point.x - sprite.pivot.x) * sprite.size.x,
            (1.0 - sprite.pivot.y - point.y) * sprite.size.y,
            rig.blend_depth(index),
        );
        let rel_u = if sprite.flip_x { 1.0 - rest.x } else { rest.x };
        Vertex {
            blend_uv: [0.0; 3],
            light_mask: u32::MAX,
            shader_user_value: 0,
            third_uv: [0.0; 3],
            position: transform.transform_point3(local).to_array(),
            uv: [u0 + (u1 - u0) * rel_u, v0 + (v1 - v0) * rest.y],
            color: rig.mesh.as_ref().and_then(|m|m.colors.get(index)).map_or(sprite.tint, |c|std::array::from_fn(|i|sprite.tint[i]*f32::from(c[i])/255.)),
            lit: 1.0,
        }
    };
    let mesh: Vec<_> = (0..rig.vertex_count()).map(vertex).collect();
    rig.for_each_triangle(|triangle| output.extend(triangle.map(|i| mesh[i])));
}

fn quad(output: &mut Vec<Vertex>, transform: Transform, sprite: Sprite, lit: bool) {
    quad_matrix(output, transform.matrix(), sprite, lit);
}

fn quad_matrix(output: &mut Vec<Vertex>, matrix: Mat4, sprite: Sprite, lit: bool) {
    let [mut u0, v0, mut u1, v1] = sprite.uv;
    if sprite.flip_x {
        std::mem::swap(&mut u0, &mut u1);
    }
    let (min, max) = sprite.local_bounds();
    let mut emit = |x: [f32; 2], y: [f32; 2], u: [f32; 2], v: [f32; 2]| {
        if x[0] >= x[1] || y[0] >= y[1] {
            return;
        }
        quad_region(output, matrix, sprite.tint, lit, [x, y], [u, v]);
    };
    if let Some([xs, ys, us, vs]) = sprite.slice_grid() {
        for y in 0..3 {
            for x in 0..3 {
                emit(
                    [xs[x], xs[x + 1]],
                    [ys[y], ys[y + 1]],
                    [us[x], us[x + 1]],
                    [vs[y], vs[y + 1]],
                );
            }
        }
    } else {
        emit([min.x, max.x], [min.y, max.y], [u0, u1], [v1, v0]);
    }
}

fn quad_region(
    output: &mut Vec<Vertex>,
    matrix: glam::Mat4,
    color: [f32; 4],
    lit: bool,
    [[left, right], [bottom, top]]: [[f32; 2]; 2],
    [[u0, u1], [v1, v0]]: [[f32; 2]; 2],
) {
    let corners = [
        (left, bottom, u0, v1),
        (right, bottom, u1, v1),
        (right, top, u1, v0),
        (left, top, u0, v0),
    ];
    for i in [0, 1, 2, 0, 2, 3] {
        let (x, y, u, v) = corners[i];
        output.push(Vertex {
            blend_uv: [0.0; 3],
            light_mask: u32::MAX,
            shader_user_value: 0,
            third_uv: [0.0; 3],
            position: matrix.transform_point3(Vec3::new(x, y, 0.0)).to_array(),
            uv: [u, v],
            color,
            lit: if lit { 1. } else { 0. },
        });
    }
}
pub(crate) fn intersects_clip_rect(matrix: Mat4, min: Vec2, max: Vec2) -> bool {
    let mut outside_all_corners = 0b11_1111;
    for corner in [min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)] {
        let clip = matrix * corner.extend(0.0).extend(1.0);
        outside_all_corners &= visibility::plane_mask(clip);
        if outside_all_corners == 0 {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod batch_tests {
    use super::*;
    #[test]
    fn tile_triangles_cover_the_same_pixel_centers_as_unity_camera() -> anyhow::Result<()> {
        use crate::tiles::{Tile2D, Tilemap2D};
        let mut world = hecs::World::new();
        let owner = world.spawn(());
        let mut map = Tilemap2D::default();
        map.set_tile([0, 0], Some(Tile2D::default()))?;
        let matrix = Mat4::from_cols(
            glam::Vec4::new(1., 0., 0.2, 0.25), glam::Vec4::new(0.5, 1., 0., 0.),
            glam::Vec4::Z, glam::Vec4::new(2., 0., 3., 2.));
        assert!(map.set_tile_matrix4([0, 0], matrix)?);
        assert_eq!(map.cell_visual_matrix4(Default::default(), [0,0]), matrix);
        let (pose, sprite, matrix) = map.sprite_draws(Default::default(), Default::default()).next().unwrap();
        let mut draw = SpriteDraw::new(&world, pose, sprite, DrawTexture::Atlas, owner, None);
        draw.tile_matrix = matrix;
        let mut vertices = Vec::new();
        draw.geometry(&mut vertices, &world);
        assert_eq!(vertices.len(), 6);
        assert!((vertices[0].position[2] - 2.9).abs() < 1e-6);
        // 64x64 Direct3D 11 readback, orthographic size 2, camera at (1.5, 0.5).
        let reference = include_bytes!("tiles/testdata/unity_sheared_tile_mask.bin");
        for y in 0..64 {
            for x in 0..64 {
                let point = Vec2::new(-0.5, -1.5) + (Vec2::new(x as f32, y as f32) + 0.5) / 16.;
                let covered = vertices.chunks_exact(3).any(|tri| (0..3).all(|i| {
                    let a = Vec3::from_array(tri[i].position).truncate();
                    let b = Vec3::from_array(tri[(i+1)%3].position).truncate();
                    (b-a).perp_dot(point-a) >= 0.
                }));
                assert_eq!(covered, reference[y*8+x/8] & (1 << (x%8)) != 0, "pixel {x},{y}");
            }
        }
        Ok(())
    }

    #[test]
    fn nested_sort_order_overrides_depth_only_inside_the_common_group() {
        use crate::components::SceneParent;
        let mut world = hecs::World::new();
        let root = world.spawn((Transform::default(),SortGroup2D::default()));
        let nested = world.spawn((Transform::default(), SortGroup2D { layer:0,order:-1 },SceneParent(root)));
        let deep = world.spawn((Transform::at(Vec3::Z*5.),SceneParent(nested)));
        let front = world.spawn((Transform::at(-Vec3::Z*5.),SceneParent(root)));
        crate::sorting_layers::update_all_sorting_groups(&mut world);
        let draw = |e| SpriteDraw::new(&world,*world.get::<&Transform>(e).unwrap(),
            Sprite::solid(Vec2::ONE,[1.;4]),DrawTexture::Atlas,e,world.get::<&SpriteRenderContext>(e).ok().as_deref());
        assert!(draw(deep).compare_order(&draw(front)).is_lt());
        world.get::<&mut SortGroup2D>(nested).unwrap().order=1;
        assert!(draw(deep).compare_order(&draw(front)).is_gt());
    }

    #[test]
    fn clip_culling_keeps_sprites_crossing_the_frame_or_visible_in_the_other_camera() {
        let near = Camera::default();
        let far = Camera {
            target: Vec2::new(150.0, 0.0),
            ..near.clone()
        };
        let moved = Mat4::from_translation(Vec3::new(150.0, 0.0, 0.0));
        let named = [Vec2::splat(-0.5), Vec2::splat(0.5)];
        assert!(!intersects_clip_rect(
            near.view_projection(1.0) * moved,
            named[0],
            named[1]
        ));
        assert!(intersects_clip_rect(
            far.view_projection(1.0) * moved,
            named[0],
            named[1]
        ));
        let width = near.height * 0.5;
        assert!(intersects_clip_rect(
            near.view_projection(1.0),
            Vec2::new(width - 0.1, -0.5),
            Vec2::new(width + 0.9, 0.5)
        ));
        assert!(!intersects_clip_rect(
            near.view_projection(1.0) * Mat4::from_translation(Vec3::Z * 300.0),
            named[0],
            named[1]
        ));
    }

    #[test]
    fn restricted_global_lights_keep_their_layer_mask_and_transformed_polygon() -> anyhow::Result<()>
    {
        let mut world = hecs::World::new();
        let mut options = crate::components::LightTargets2D::default();
        options.add_target_sorting_layer(3);
        options.freeform_falloff = Some(0.75);
        options.set_shape_path(vec![Vec2::ZERO, Vec2::X, Vec2::Y])?;
        world.spawn((
            Transform::at(Vec3::new(4., 5., 0.)),
            Light2D {
                global: true,
                ..Default::default()
            },
            options,
        ));
        let (lights, targets, paths) = Lighting2D::from_world(&world);
        assert_eq!(lights.ambient_count, [0., 0., 0., 1.]);
        assert_eq!(lights.points[0].color[3], 1.);
        assert_eq!(lights.points[0].freeform[0], 0.75);
        assert_eq!(paths[..2], [[4., 5.], [5., 5.]]);
        assert_eq!(targets[0].1.iter().copied().collect::<Vec<_>>(), [3]);
        Ok(())
    }

    #[test]
    fn scene_shader_parses_and_validates() {
        use wgpu::naga::{front::wgsl, valid};

        for source in [
            include_str!("shader.wgsl"),
            include_str!("renderer/bloom.wgsl"),
        ] {
            let module = wgsl::parse_str(source)
                .unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)));
            valid::Validator::new(
                valid::ValidationFlags::all(),
                valid::Capabilities::default(),
            )
            .validate(&module)
            .unwrap();
        }
    }

    #[test]
    fn spline_submeshes_follow_native_camera_texture_groups() -> anyhow::Result<()> {
        use crate::spline::mesh::{ShapeSegment2D,SpriteShapeMesh2D};
        let image=||SpriteTexture::Image(Arc::new(crate::assets::TextureAsset{
            width:1,height:1,rgba:vec![255;4],
        }));
        let a=image();
        let textures=vec![a.clone(),a,image(),image()];
        for (ids,expected) in [
            (vec![0],1),(vec![0,0],1),(vec![0,1],1),(vec![0,2],2),
            (vec![0,2,0],2),(vec![-1,0,1],2),(vec![0,1,2],2),
            (vec![0,2,3],3),(vec![-1,-1,0],2),(vec![-1,2,3,1],4)
        ] {
            let mut world=hecs::World::new();
            let owner=world.spawn(());
            let mut mesh=SpriteShapeMesh2D::default();
            let channels=mesh.channels(ids.len()*3,Default::default());
            for (i,index) in channels.indices.iter_mut().enumerate(){*index=(i%3) as u16;}
            for (n,&sprite_index) in ids.iter().enumerate(){
                mesh.segments(ids.len())[n]=ShapeSegment2D{sprite_index,geometry_index:n as i32,index_count:3,vertex_count:3};
            }
            assert_eq!(mesh.spline_mesh_count(),0);
            mesh.prepare_with_textures(&mut world,owner,Some(image()),textures.clone())?;
            let mesh=world.get::<&SpriteShapeMesh2D>(owner)?;
            assert_eq!(mesh.spline_mesh_count(),0);
            let mut vertices=Vec::new();
            let mut submitted=Vec::new();
            append_spline_channels(&mut vertices,&mesh,Default::default(),Default::default(),|texture,range|{
                submitted.push((DrawTexture::from(texture),range));
            });
            assert_eq!(vertices.len(),3*ids.len());
            assert_eq!(submitted.len(),expected);
            assert_eq!(mesh.spline_mesh_count(),expected);
            if ids==[0,2,0] {
                assert_eq!(submitted[0],(DrawTexture::from(Some(&textures[0])),0..6));
                assert_eq!(submitted[1],(DrawTexture::from(Some(&textures[2])),6..9));
            }
        }
        Ok(())
    }
    #[test]
    fn texture_batches_merge_adjacent_draws_without_reordering_layers() {
        let mut batches = Vec::new();
        record_batch(&mut batches, DrawTexture::Atlas, None, None, 0..6);
        record_batch(&mut batches, DrawTexture::Image(1), None, None, 6..12);
        record_batch(&mut batches, DrawTexture::Image(1), None, None, 12..18);
        record_batch(&mut batches, DrawTexture::Image(2), None, None, 18..24);
        record_batch(&mut batches, DrawTexture::Image(1), None, None, 24..30);
        record_batch(&mut batches, DrawTexture::Atlas, None, None, 30..30);
        assert_eq!(
            batches,
            vec![
                SpriteBatch {
                    texture: DrawTexture::Atlas,
                    shader: None,
                    normal: None,
                    vertices: 0..6
                },
                SpriteBatch {
                    texture: DrawTexture::Image(1),
                    shader: None,
                    normal: None,
                    vertices: 6..18
                },
                SpriteBatch {
                    texture: DrawTexture::Image(2),
                    shader: None,
                    normal: None,
                    vertices: 18..24
                },
                SpriteBatch {
                    texture: DrawTexture::Image(1),
                    shader: None,
                    normal: None,
                    vertices: 24..30
                },
            ]
        );
    }
}

#[cfg(test)]
mod mip_upload_tests {
    use super::*;
    #[test]
    #[ignore = "requires a GPU adapter"]
    fn shader_reads_authored_nonbase_mip() -> anyhow::Result<()> {
        use anyhow::Context;
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
            .context("GPU adapter unavailable")?;
        let features = adapter.features() & wgpu::Features::FLOAT32_FILTERABLE;
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor { required_features: features, ..Default::default() }, None))?;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Mip readback test"),
            source: wgpu::ShaderSource::Wgsl(
                r#"
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var tex_sampler: sampler;
@group(1) @binding(0) var<storage,read_write> result: array<u32>;
@compute @workgroup_size(1) fn main() {
    let color = textureSampleLevel(tex,tex_sampler,vec2f(0.5),1.0);
    result[0] = select(pack4x8unorm(color), bitcast<u32>(color.r), color.r > 1.0 || color.r < 0.0);
}"#
                .into(),
            ),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let base = TextureAsset {
            width: 2,
            height: 2,
            rgba: vec![0; 16],
        };
        let mip = TextureAsset {
            width: 1,
            height: 1,
            rgba: vec![29, 55, 77, 255],
        };
        let expected = u32::from_le_bytes([29, 55, 77, 255]);
        let bind = Renderer::upload_texture(
            &device,
            &queue,
            &pipeline.get_bind_group_layout(0),
            &device.create_sampler(&Default::default()),
            &base,
            &[mip],
            wgpu::TextureFormat::Rgba8Unorm,
            None,
        )?;
        use crate::assets::editable_texture::{EditablePixelFormat, EditableTexture2D};
        let mut editable = EditableTexture2D::new(2, 2, EditablePixelFormat::RgbaHalf, true)?;
        editable.set_all_pixels(1, &[glam::Vec4::new(32., 0.125, 64., 1.)])?;
        let mut sprite = SpriteTexture::Missing;
        editable.apply(&mut sprite, false, true)?;
        let hdr_bind = Renderer::upload_texture(
            &device, &queue, &pipeline.get_bind_group_layout(0),
            &device.create_sampler(&Default::default()), sprite.image().unwrap(),
            sprite.mip_levels(), wgpu::TextureFormat::Rgba8UnormSrgb, sprite.hdr_levels(),
        )?;
        let mut cases = vec![(bind, expected), (hdr_bind, 32f32.to_bits())];
        for (format, value) in [
            (EditablePixelFormat::RgbaFloat, 32.000_03_f32),
            (EditablePixelFormat::RFloat, -1.000_03_f32),
            (EditablePixelFormat::Rgba64Signed, -0.75),
            (EditablePixelFormat::Rg16Signed, -0.5),
        ] {
            let mut editable = EditableTexture2D::new(2, 2, format, true)?;
            editable.set_all_pixels(1, &[glam::Vec4::splat(value)])?;
            let cpu = editable.get_pixel(1, glam::IVec2::ZERO)?.x;
            editable.apply(&mut sprite, false, true)?;
            let levels = sprite.hdr_levels().unwrap();
            let expected = if levels.full_precision && !features.is_empty() {
                cpu
            } else {
                half::f16::from_f32(cpu).to_f32()
            };
            let binding = Renderer::upload_texture(
                &device, &queue, &pipeline.get_bind_group_layout(0),
                &device.create_sampler(&Default::default()), sprite.image().unwrap(),
                sprite.mip_levels(), wgpu::TextureFormat::Rgba8UnormSrgb, Some(levels),
            )?;
            cases.push((binding, expected.to_bits()));
        }
        for (bind, expected) in cases {
            let make = |usage| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: 4,
                    usage,
                    mapped_at_creation: false,
                })
            };
            let storage = make(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
            let stage = make(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
            let out = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(1),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: storage.as_entire_binding(),
                }],
            });
            let mut encoder = device.create_command_encoder(&Default::default());
            {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &bind, &[]);
                pass.set_bind_group(1, &out, &[]);
                pass.dispatch_workgroups(1, 1, 1);
            }
            encoder.copy_buffer_to_buffer(&storage, 0, &stage, 0, 4);
            queue.submit([encoder.finish()]);
            let (tx, rx) = std::sync::mpsc::channel();
            stage.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let _ = tx.send(r);
            });
            let _ = device.poll(wgpu::Maintain::Wait);
            rx.recv()??;
            assert_eq!(
                u32::from_le_bytes(stage.slice(..).get_mapped_range()[..4].try_into()?),
                expected
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod freeform_tests;
