use super::{Spline2D, SpriteShapeStyle2D};
use anyhow::{ensure, Result};
use glam::{Vec2, Vec3, Vec4};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShapeChannels2D {
    pub colors: bool,
    pub tangents: bool,
    pub normals: bool,
}
pub struct ShapeBuffers2D<'a> {
    pub indices: &'a mut [u16],
    pub positions: &'a mut [Vec3],
    pub uv: &'a mut [Vec2],
    pub colors: Option<&'a mut [[u8; 4]]>,
    pub tangents: Option<&'a mut [Vec4]>,
    pub normals: Option<&'a mut [Vec3]>,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ShapeSegment2D {
    pub geometry_index: i32,
    pub vertex_count: usize,
    pub index_count: usize,
    pub sprite_index: i32,
}
#[derive(Clone)]
struct ShapeBoundsBuffer([Vec3; 2]);

impl Default for ShapeBoundsBuffer {
    fn default() -> Self {
        Self([Vec3::splat(-1048576.), Vec3::splat(1048576.)])
    }
}

#[derive(Default)]
struct MeshCount(std::sync::atomic::AtomicUsize);
impl Clone for MeshCount {
    fn clone(&self)->Self{ Self::default() }
}

#[derive(Clone, Default)]
pub struct SpriteShapeMesh2D {
    submitted: MeshCount,
    pub(crate) fill_texture: Option<crate::assets::SpriteTexture>,
    pub(crate) sprite_textures: Vec<crate::assets::SpriteTexture>,
    pub(crate) positions: Vec<Vec3>,
    pub(crate) indices: Vec<u16>,
    pub(crate) uv: Vec<Vec2>,
    pub(crate) colors: Vec<[u8; 4]>,
    tangents: Vec<Vec4>,
    normals: Vec<Vec3>,
    pub(crate) segments: Vec<ShapeSegment2D>,
    pub(crate) layout: ShapeChannels2D,
    pub(crate) count: usize,
    generated_bounds: ShapeBoundsBuffer,
    pub local_bounds: Option<[Vec3; 2]>,
    pub(crate) textured: Vec<bool>,
}
fn stream<T: Clone>(values: &mut Vec<T>, count: usize, initial: T) -> &mut [T] {
    if values.len() < count {
        values.resize(count, initial);
    }
    &mut values[..count]
}
impl SpriteShapeMesh2D {
    pub fn channels(&mut self, count: usize, layout: ShapeChannels2D) -> ShapeBuffers2D<'_> {
        self.set_mesh_count(0);
        self.layout = layout;
        self.count = count;
        ShapeBuffers2D {
            indices: stream(&mut self.indices, count, 0),
            positions: stream(&mut self.positions, count, Vec3::ZERO),
            uv: stream(&mut self.uv, count, Vec2::ZERO),
            colors: layout
                .colors
                .then(|| stream(&mut self.colors, count, [255; 4])),
            tangents: layout
                .tangents
                .then(|| stream(&mut self.tangents, count, Vec4::ZERO)),
            normals: layout
                .normals
                .then(|| stream(&mut self.normals, count, Vec3::ZERO)),
        }
    }
    pub fn segments(&mut self, count: usize) -> &mut [ShapeSegment2D] {
        self.set_mesh_count(0);
        if self.segments.len() < count {
            self.segments.resize(count, Default::default());
        }
        &mut self.segments
    }
    /// Number of material/texture groups built by the most recent renderer submission.
    pub fn spline_mesh_count(&self) -> usize {
        self.submitted.0.load(std::sync::atomic::Ordering::Relaxed)
    }
    pub(crate) fn set_mesh_count(&self, count:usize) {
        self.submitted.0.store(count,std::sync::atomic::Ordering::Relaxed);
    }
    /// Slots are indexed by sprite_index. The fill has a separate material slot (-1).
    pub fn bind_textures(&mut self, fill:Option<crate::assets::SpriteTexture>, sprites:Vec<crate::assets::SpriteTexture>){
        self.fill_texture=fill;
        self.sprite_textures=sprites;
        self.set_mesh_count(0);
    }
    pub fn prepare_with_textures(mut self, world:&mut hecs::World, owner:hecs::Entity,
        fill:Option<crate::assets::SpriteTexture>, sprites:Vec<crate::assets::SpriteTexture>)->Result<()> {
        self.bind_textures(fill,sprites);
        self.prepare(world,owner)
    }
    pub fn section_count(&self)->usize{
        if self.validate().is_err(){return 0;}
        self.segments.iter().filter(|section|section.index_count>0).count()
    }
    /// Writable bounds for a geometry job, independent of the renderer culling override.
    pub fn bounds_buffer(&mut self) -> &mut [Vec3; 2] {
        &mut self.generated_bounds.0
    }

    pub fn set_local_bounds(&mut self, min: Vec3, max: Vec3) -> Result<()> {
        ensure!(
            min.is_finite() && max.is_finite() && min.cmple(max).all(),
            "Invalid sprite shape bounds"
        );
        self.local_bounds = Some([min, max]);
        Ok(())
    }
    pub fn bounds(&self) -> [Vec3; 2] {
        self.local_bounds.unwrap_or_else(|| {
            self.positions[..self.count]
                .iter()
                .copied()
                .fold(None, |acc: Option<[Vec3; 2]>, v| {
                    Some(acc.map_or([v, v], |[min, max]| [min.min(v), max.max(v)]))
                })
                .unwrap_or([Vec3::ZERO; 2])
        })
    }
    pub fn bake(spline: &Spline2D, style: SpriteShapeStyle2D) -> Result<Self> {
        crate::renderer::bake_spline_channels(spline, style)
    }
    pub fn bake_async(
        spline: Spline2D,
        style: SpriteShapeStyle2D,
    ) -> std::thread::JoinHandle<Result<Self>> {
        std::thread::spawn(move || Self::bake(&spline, style))
    }
    pub fn prepare(self, world: &mut hecs::World, owner: hecs::Entity) -> Result<()> {
        self.validate()?;
        world.insert_one(owner, self)?;
        Ok(())
    }
    pub fn refresh(world: &mut hecs::World, owner: hecs::Entity) -> Result<()> {
        let mesh = {
            let spline = world.get::<&Spline2D>(owner)?;
            let style = world.get::<&SpriteShapeStyle2D>(owner)?;
            Self::bake(&spline, *style)?
        };
        let mut mesh=mesh;
        if let Ok(previous)=world.get::<&Self>(owner){
            mesh.bind_textures(previous.fill_texture.clone(),previous.sprite_textures.clone());
        }
        mesh.prepare(world, owner)
    }
    pub fn validate(&self) -> Result<()> {
        let mut index = 0usize;
        let mut vertex = 0usize;
        for segment in &self.segments {
            let end = index
                .checked_add(segment.index_count)
                .filter(|v| *v <= self.count)
                .ok_or_else(|| anyhow::anyhow!("Invalid shape index range"))?;
            let next = vertex
                .checked_add(segment.vertex_count)
                .filter(|v| *v <= self.count)
                .ok_or_else(|| anyhow::anyhow!("Invalid shape vertex range"))?;
            ensure!(
                segment.index_count % 3 == 0
                    && self.indices[index..end]
                        .iter()
                        .all(|i| usize::from(*i) < segment.vertex_count),
                "Invalid shape triangle"
            );
            ensure!(
                self.positions[vertex..next].iter().all(|p| p.is_finite())
                    && self.uv[vertex..next].iter().all(|uv| uv.is_finite()),
                "Invalid shape coordinates"
            );
            index = end;
            vertex = next;
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edge_indices_address_the_atlas_and_baked_indices_are_segment_local() -> Result<()> {
        let mut path = Spline2D::default();
        path.edge_sprites.push([0.6, 0.1, 0.9, 0.4]);
        path.set_node(1, super::super::SplineNode2D {sprite_index: -5, ..Default::default()})?;
        let mesh = SpriteShapeMesh2D::bake(&path, Default::default())?;
        mesh.validate()?;
        assert_eq!(mesh.segments.len(), 2);
        assert_eq!(mesh.section_count(), 2);
        assert_eq!(mesh.spline_mesh_count(),0);
        assert_eq!(mesh.textured, [true,false]);
        let end = mesh.segments[0].vertex_count;
        assert_eq!(mesh.indices[end], 0);
        assert_eq!(mesh.segments[1].sprite_index, -5);
        assert!(mesh.uv[..end].iter().all(|v| v.x >= 0.6 && v.x <= 0.901));
        Ok(())
    }
    #[test]
    fn baked_edges_interpolate_node_height_for_solid_and_textured_styles() -> Result<()> {
        let mut path = Spline2D::default();
        path.clear();
        path.insert_point(0, Vec2::ZERO)?;
        path.insert_point(1, Vec2::X * 8.)?;
        for (index, height) in [(0, 0.), (1, 2.)] {
            path.set_node(index, super::super::SplineNode2D {
                height, mode: super::super::TangentMode2D::Linear, ..Default::default()
            })?;
        }
        for edge_uv in [None, Some([0.,0.,1.,1.])] {
            let mesh = SpriteShapeMesh2D::bake(&path, SpriteShapeStyle2D {
                width: 2., edge_uv, ..Default::default()
            })?;
            mesh.validate()?;
            for point in &mesh.positions[..mesh.count] {
                assert!((point.y.abs() - point.x / 4.).abs() < 1e-5);
            }
            assert!((mesh.bounds()[1].y - 2.).abs() < 1e-5);
        }
        Ok(())
    }
    #[test]
    fn rebaking_collider_keeps_authored_geometry_without_accumulating_edges() -> Result<()> {
        use crate::{components::EdgeCollider2D, object_components::CompoundCollider2D};
        let mut world = hecs::World::new();
        let authored = EdgeCollider2D {
            radius: 0.,
            points: vec![Vec2::ZERO, Vec2::X],
        };
        let body = world.spawn((
            Spline2D::default(),
            SpriteShapeStyle2D {
                generate_collider: true,
                ..Default::default()
            },
            CompoundCollider2D {
                edges: vec![authored.clone()],
                ..Default::default()
            },
        ));
        super::super::bake_sprite_shape_collider(&mut world, body);
        super::super::bake_sprite_shape_collider(&mut world, body);
        assert_eq!(world.get::<&CompoundCollider2D>(body)?.edges.len(), 2);
        world
            .get::<&mut SpriteShapeStyle2D>(body)?
            .generate_collider = false;
        super::super::bake_sprite_shape_collider(&mut world, body);
        assert_eq!(world.get::<&CompoundCollider2D>(body)?.edges, [authored]);
        Ok(())
    }
    #[test]
    fn channels_preserve_prefix_and_segments_keep_capacity_when_shrunk() -> Result<()> {
        let mut mesh = SpriteShapeMesh2D::default();
        mesh.segments(3);
        assert_eq!(mesh.spline_mesh_count(), 0);
        assert_eq!(mesh.bounds_buffer()[1], Vec3::splat(1048576.));
        mesh.set_local_bounds(Vec3::ZERO, Vec3::ONE)?;
        assert_eq!(mesh.bounds_buffer()[0], Vec3::splat(-1048576.));
        *mesh.bounds_buffer() = [-Vec3::X, Vec3::X];
        assert_eq!(mesh.bounds(), [Vec3::ZERO, Vec3::ONE]);
        for n in [3, 12, 2] {
            let channels = mesh.channels(
                n,
                ShapeChannels2D {
                    colors: true,
                    ..Default::default()
                },
            );
            if n == 3 {
                channels.positions[0] = Vec3::X;
            }
            assert_eq!(channels.positions[0], Vec3::X);
            assert_eq!(channels.indices.len(), n);
            assert!(channels.colors.is_some() && channels.tangents.is_none());
            assert_eq!(mesh.segments(n).len(), if n == 2 { 12 } else { n });
        }
        let baked = SpriteShapeMesh2D::bake(&Spline2D::default(), SpriteShapeStyle2D::default())?;
        baked.validate()?;
        assert!(baked.count > 2 && baked.bounds()[1].x > baked.bounds()[0].x);
        Ok(())
    }
}
