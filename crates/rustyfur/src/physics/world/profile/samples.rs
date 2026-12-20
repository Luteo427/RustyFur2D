use super::{WorldCounters2D, WorldProfile2D};
use std::time::Duration;

// Native samples can also come from a recorded session. Keep signed 32-bit
// counters and millisecond floats separate from the engine's usize/Duration.
macro_rules! sample {
    ($(#[$meta:meta])* $name:ident, $ty:ty, $add:expr, [$($field:ident),+], {$($buffer:ident:$buffer_ty:ty),*}) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
        #[repr(C)]
        pub struct $name {
            $(pub $field:$ty,)+
            $(pub $buffer:$buffer_ty,)*
        }

        impl $name {
            /// Equal or unordered values select the second operand, including signed zero.
            pub fn maximum(self, other:Self) -> Self {
                Self {
                    $($field: if self.$field > other.$field {self.$field} else {other.$field},)+
                    $($buffer: Default::default(),)*
                }
            }
        }

        impl std::ops::Add for $name {
            type Output=Self;
            fn add(self, other:Self)->Self{
                Self{
                    $($field: ($add)(self.$field,other.$field),)+
                    $($buffer: Default::default(),)*
                }
            }
        }
    }
}

sample!(
    /// World counters in Unity 6000.5.11f1 field order. Both aggregation
    /// operations clear the fixed color buffer, even for nonzero inputs.
    WorldCounterSample2D,i32,i32::wrapping_add,
    [body_count,shape_count,contact_count,awake_contact_count,recycled_contact_count,
     joint_count,island_count,stack_used,static_broadphase_height,broadphase_height,
     memory_used,task_count],{color_counts:[i32;24]}
);

sample!(
    /// Per-stage simulation times in milliseconds, in Unity 6000.5.11f1 field order.
    WorldProfileSample2D,f32, <f32 as std::ops::Add>::add,
    [simulation_step,contact_pairs,contact_updates,solving,prepare_stages,solve_constraints,
     prepare_constraints,integrate_velocities,warm_starting,solve_impulses,integrate_transforms,
     relax_impulses,apply_bounciness,store_impulses,split_islands,body_transforms,fast_triggers,
     joint_events,hit_events,broadphase_updates,solve_continuous,sleep_islands,update_triggers,
     write_transforms],{}
);

impl WorldCounters2D {
    /// Export the counts measured by RustyFur2D. Unmeasured allocator, task,
    /// island and tree metrics are zero. Trigger pairs are engine-specific.
    pub fn sample(self) -> WorldCounterSample2D {
        WorldCounterSample2D {
            body_count: self.bodies as i32,
            shape_count: self.shapes as i32,
            contact_count: self.contacts as i32,
            awake_contact_count: self.awake_contacts as i32,
            recycled_contact_count: self.recycled_contacts as i32,
            joint_count: self.joints as i32,
            ..Default::default()
        }
    }
}

impl WorldProfile2D {
    /// Export measured stages. Substages without their own timer remain zero.
    pub fn sample(self) -> WorldProfileSample2D {
        let ms = |time: Duration| (time.as_secs_f64() * 1000.) as f32;
        WorldProfileSample2D {
            simulation_step: ms(self.step),
            prepare_stages: ms(self.prepare),
            solving: ms(self.solving),
            contact_updates: ms(self.contacts),
            update_triggers: ms(self.triggers),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::{Pod, bytes_of, cast_slice, pod_read_unaligned};

    fn verify<T: Pod + std::ops::Add<Output = T>>(words: &[i32], maximum: fn(T, T) -> T) {
        let n = std::mem::size_of::<T>() / 4;
        assert_eq!(words.len(), 4 * n);
        let record = |i: usize| cast_slice::<i32, u8>(&words[i * n..(i + 1) * n]);
        let a: T = pod_read_unaligned(record(0));
        let b: T = pod_read_unaligned(record(1));
        assert_eq!(bytes_of(&(a + b)), record(2));
        assert_eq!(bytes_of(&maximum(a, b)), record(3));
    }

    #[test]
    fn native_metric_arithmetic_matches_all_fields() {
        // Each row stores A, B, Add(A,B), Maximum(A,B) as signed 32-bit words.
        let mut cases = [0, 0];
        for row in include_str!("../testdata/unity_metric_ops.txt").lines() {
            let mut fields = row.split_whitespace();
            let kind = fields.next().unwrap();
            let index = fields.next().unwrap().parse::<usize>().unwrap();
            let words: Vec<i32> = fields.map(|v| v.parse().unwrap()).collect();
            let slot = match kind {
                "WorldCounters" => {
                    verify(&words, WorldCounterSample2D::maximum);
                    0
                }
                "WorldProfile" => {
                    verify(&words, WorldProfileSample2D::maximum);
                    1
                }
                _ => panic!("Unknown metric type {kind}"),
            };
            assert_eq!(index, cases[slot]);
            cases[slot] += 1;
        }
        assert_eq!(cases, [20, 20]);
    }

    #[test]
    fn sample_fields_map_to_world_measurements() {
        let counters = WorldCounters2D {
            bodies: 1,
            shapes: 2,
            contacts: 3,
            awake_contacts: 4,
            recycled_contacts: 5,
            joints: 6,
            triggers: 7,
        }
        .sample();
        assert_eq!(&cast_slice::<_, i32>(&[counters])[..6], &[1, 2, 3, 4, 5, 6]);
        let profile = WorldProfile2D {
            step: Duration::from_micros(1750),
            solving: Duration::from_micros(250),
            ..Default::default()
        }
        .sample();
        assert_eq!(profile.simulation_step, 1.75);
        assert_eq!(profile.solving, 0.25);
    }
}
