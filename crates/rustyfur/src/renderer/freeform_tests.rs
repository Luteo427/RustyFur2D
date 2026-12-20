use super::*;
use anyhow::Context;

#[test]
#[ignore = "requires a GPU adapter"]
fn long_freeform_boundary_fades_in_local_units() -> Result<()> {
    let mut world = hecs::World::new();
    let mut target = crate::components::LightTargets2D::default();
    target.freeform_falloff = Some(0.5);
    target.set_shape_path(
        (0..64)
            .map(|i| Vec2::from_angle(i as f32 * std::f32::consts::TAU / 64.))
            .collect(),
    )?;
    let mut transform = Transform::at(Vec3::ZERO);
    transform.scale.x = 2.;
    world.spawn((transform, Light2D::default(), target));
    let (lighting, _, path) = Lighting2D::from_world(&world);
    assert_eq!(path.len(), 64);
    let instance = wgpu::Instance::new(&Default::default());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
        .context("GPU adapter unavailable")?;
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default(), None))?;
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            concat!(
                include_str!("../shader.wgsl"),
                r#"
@group(0) @binding(3) var<storage, read_write> coverage_test: vec4<f32>;
@compute @workgroup_size(1) fn measure_coverage() {
    coverage_test=vec4<f32>(freeform_coverage(0u,vec2f(0.0)),
        freeform_coverage(0u,vec2f(2.5,0.0)),freeform_coverage(0u,vec2f(0.0,1.25)),
        freeform_coverage(0u,vec2f(3.1,0.0)));
}"#
            )
            .into(),
        ),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &shader,
        entry_point: Some("measure_coverage"),
        compilation_options: Default::default(),
        cache: None,
    });
    let buffer = |bytes: &[u8], usage| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytes,
            usage,
        })
    };
    let lights = buffer(bytemuck::bytes_of(&lighting), wgpu::BufferUsages::UNIFORM);
    let paths = buffer(bytemuck::cast_slice(&path), wgpu::BufferUsages::STORAGE);
    let result = buffer(
        &[0; 16],
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    );
    let stage = buffer(
        &[0; 16],
        wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    );
    let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: lights.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: paths.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: result.as_entire_binding(),
            },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bindings, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&result, 0, &stage, 0, 16);
    queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    stage.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    let _ = device.poll(wgpu::Maintain::Wait);
    rx.recv()??;
    let mapped = stage.slice(..).get_mapped_range();
    let values: &[f32] = bytemuck::cast_slice(&mapped);
    for (&actual, expected) in values.iter().zip([1., 0.5, 0.5, 0.]) {
        assert!((actual - expected).abs() < 1e-4, "coverage {values:?}");
    }
    Ok(())
}
