use super::{DrawFillOptions2D, PhysicsGeometry2D, PhysicsPose2D};
use anyhow::{ensure, Result};
use bytemuck::{Pod, Zeroable};
use glam::Vec2;

/// Packed buffers can be uploaded directly as structured GPU data.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct DrawTransform2D {
    pub position: [f32; 2],
    pub direction: [f32; 2],
}
impl DrawTransform2D {
    fn new(position: Vec2, direction: Vec2) -> Self {
        Self {
            position: position.to_array(),
            direction: direction.to_array(),
        }
    }
}
macro_rules! element {
    ($name:ident { $($field:ident : $ty:ty),* }) => {
        #[repr(C)]
        #[derive(Clone,Copy,Debug,Pod,Zeroable)]
        pub struct $name { $(pub $field: $ty,)* pub depth:f32, pub color:[f32;4] }
        impl $name { pub const SIZE:usize=std::mem::size_of::<Self>(); }
    };
}
// Filled shapes store the flag word between the depth and the color.
macro_rules! filled_element {
    ($name:ident { $($field:ident : $ty:ty),* }) => {
        #[repr(C)]
        #[derive(Clone,Copy,Debug,Pod,Zeroable)]
        pub struct $name { pub transform:DrawTransform2D, $(pub $field: $ty,)* pub depth:f32, pub fill:u32, pub color:[f32;4] }
        impl $name { pub const SIZE:usize=std::mem::size_of::<Self>(); }
    };
}
element!(PointElement2D {
    position: [f32; 2],
    radius: f32
});
element!(LineElement2D {
    transform: DrawTransform2D,
    length: f32
});
filled_element!(CircleElement2D { radius: f32 });
filled_element!(CapsuleElement2D {
    radius: f32,
    length: f32
});
filled_element!(PolygonElement2D {
    vertices: [[f32; 2]; 8],
    count: i32,
    radius: f32
});

#[derive(Default)]
pub struct DrawElementBuffers2D {
    pub points: Vec<PointElement2D>,
    pub lines: Vec<LineElement2D>,
    pub circles: Vec<CircleElement2D>,
    pub capsules: Vec<CapsuleElement2D>,
    pub polygons: Vec<PolygonElement2D>,
}
impl DrawElementBuffers2D {
    /// Append the geometry in its supplied pose. Large convex polygons are split into a fan.
    pub fn push(
        &mut self,
        shape: &PhysicsGeometry2D,
        pose: PhysicsPose2D,
        depth: f32,
        color: [f32; 4],
        options: DrawFillOptions2D,
    ) -> Result<()> {
        ensure!(
            pose.position.is_finite()
                && pose.radians.is_finite()
                && depth.is_finite()
                && color.iter().all(|c| c.is_finite()),
            "Invalid draw element"
        );
        let radius = shape.radius();
        let fill = options.bits();
        let x = pose.vector(Vec2::X);
        match shape.vertices() {
            [p] if radius == 0. => self.points.push(PointElement2D {
                position: pose.point(*p).to_array(),
                radius,
                depth,
                color,
            }),
            [p] => self.circles.push(CircleElement2D {
                transform: DrawTransform2D::new(pose.point(*p), x),
                radius,
                depth,
                fill,
                color,
            }),
            [a, b] => {
                let edge = *b - *a;
                let length = edge.length();
                let transform =
                    DrawTransform2D::new(pose.point((*a + *b) * 0.5), pose.vector(edge / length));
                if radius == 0. {
                    self.lines.push(LineElement2D {
                        transform,
                        length,
                        depth,
                        color,
                    });
                } else {
                    self.capsules.push(CapsuleElement2D {
                        transform,
                        radius,
                        length,
                        depth,
                        fill,
                        color,
                    });
                }
            }
            vertices => {
                let transform = DrawTransform2D::new(pose.position, x);
                let mut append = |points: &[Vec2]| {
                    let mut vertices = [[0.; 2]; 8];
                    for (dst, p) in vertices.iter_mut().zip(points) {
                        *dst = p.to_array();
                    }
                    self.polygons.push(PolygonElement2D {
                        transform,
                        vertices,
                        count: points.len() as i32,
                        radius,
                        depth,
                        fill,
                        color,
                    });
                };
                if vertices.len() <= 8 {
                    append(vertices);
                } else {
                    for edge in vertices[1..].windows(2) {
                        append(&[vertices[0], edge[0], edge[1]]);
                    }
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_strides_and_emitted_shape_records_match_element_layouts() -> Result<()> {
        assert_eq!(
            [
                PointElement2D::SIZE,
                LineElement2D::SIZE,
                CircleElement2D::SIZE,
                CapsuleElement2D::SIZE,
                PolygonElement2D::SIZE
            ],
            [32, 40, 44, 48, 112]
        );
        let mut batch = DrawElementBuffers2D::default();
        let pose = PhysicsPose2D::at(Vec2::splat(2.));
        for g in [
            PhysicsGeometry2D::point(Vec2::X)?,
            PhysicsGeometry2D::segment(Vec2::ZERO, Vec2::Y)?,
            PhysicsGeometry2D::circle(Vec2::X, 2.)?,
            PhysicsGeometry2D::capsule(Vec2::ZERO, Vec2::X, 0.5)?,
            PhysicsGeometry2D::rectangle(Vec2::ONE)?,
        ] {
            batch.push(
                &g,
                pose,
                3.,
                [1.; 4],
                DrawFillOptions2D {
                    outline: true,
                    ..Default::default()
                },
            )?;
        }
        assert_eq!(batch.points[0].position, [3., 2.]);
        assert_eq!(batch.lines[0].transform.direction, [0., 1.]);
        assert_eq!(batch.circles[0].fill, 2);
        assert_eq!(batch.capsules[0].length, 1.);
        assert_eq!(bytemuck::bytes_of(&batch.polygons[0]).len(), 112);
        Ok(())
    }
}
