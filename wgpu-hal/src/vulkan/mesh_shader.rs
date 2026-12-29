//! Translates the limits of `VK_EXT_mesh_shader` to wgpu's.

use ash::vk;

/// Returns the features for mesh shaders that a device supports, next to its other `features`.
///
/// `subgroup_stages` are the stages with subgroup operations, if the device has any. The features for
/// subgroups allow them in task and mesh shaders, but Vulkan does not require that.
pub(super) fn mesh_shader_features(
    supported: &vk::PhysicalDeviceMeshShaderFeaturesEXT,
    properties: &vk::PhysicalDeviceMeshShaderPropertiesEXT,
    features: wgt::Features,
    subgroup_stages: Option<vk::ShaderStageFlags>,
) -> wgt::Features {
    use wgt::Features as F;

    let has_subgroups = features.intersects(F::SUBGROUP | F::SUBGROUP_VERTEX);
    let mesh_stages = vk::ShaderStageFlags::TASK_EXT | vk::ShaderStageFlags::MESH_EXT;
    if supported.mesh_shader == 0
        || supported.task_shader == 0
        || mesh_shader_limits(properties, false).is_none()
        || has_subgroups && !subgroup_stages.is_some_and(|stages| stages.contains(mesh_stages))
    {
        return F::empty();
    }

    let mut features = F::EXPERIMENTAL_MESH_SHADER | F::EXPERIMENTAL_MESH_SHADER_POINTS;
    features.set(
        F::EXPERIMENTAL_MESH_SHADER_MULTIVIEW,
        supported.multiview_mesh_shader != 0,
    );
    features
}

/// Returns limits in which only those for mesh shaders are set, or `None` if the device misses part
/// of the baseline that every adapter with [`wgt::Features::EXPERIMENTAL_MESH_SHADER`] supports.
pub(super) fn mesh_shader_limits(
    properties: &vk::PhysicalDeviceMeshShaderPropertiesEXT,
    multiview: bool,
) -> Option<wgt::Limits> {
    let p = properties;
    let at_least = |values: &[u32], min: u32| values.iter().all(|&value| value >= min);

    let supports_fixed_limits = p.max_task_work_group_total_count
        >= wgt::MAX_TASK_WORKGROUP_TOTAL_COUNT
        && at_least(
            &p.max_task_work_group_count,
            wgt::MAX_TASK_WORKGROUPS_PER_DIMENSION,
        )
        && at_least(
            &p.max_mesh_work_group_count,
            wgt::MAX_MESH_WORKGROUPS_PER_DIMENSION,
        )
        && p.max_task_work_group_invocations >= wgt::MAX_TASK_INVOCATIONS_PER_WORKGROUP
        && at_least(
            &p.max_task_work_group_size,
            wgt::MAX_TASK_INVOCATIONS_PER_DIMENSION,
        )
        && p.max_mesh_work_group_invocations >= wgt::MAX_MESH_INVOCATIONS_PER_WORKGROUP
        && at_least(
            &p.max_mesh_work_group_size,
            wgt::MAX_MESH_INVOCATIONS_PER_DIMENSION,
        )
        && p.max_mesh_output_vertices >= wgt::MAX_MESH_OUTPUT_VERTICES
        && p.max_mesh_output_primitives >= wgt::MAX_MESH_OUTPUT_PRIMITIVES
        // This also bounds the numbers in `@location`, not only how many there are.
        && p.max_mesh_output_components >= 4 * wgt::MAX_MESH_OUTPUT_LOCATIONS;
    if !supports_fixed_limits {
        return None;
    }

    let baseline = wgt::Limits::defaults().using_recommended_minimum_mesh_shader_values();
    let limits = wgt::Limits {
        max_mesh_workgroup_total_count: p.max_mesh_work_group_total_count,
        // Leaves room for the largest output, so that nobody has to check the combined limit.
        max_task_payload_size: p.max_task_payload_size.min(
            p.max_mesh_payload_and_output_memory_size
                .saturating_sub(p.max_mesh_output_memory_size),
        ),
        max_task_workgroup_storage_size: p
            .max_task_shared_memory_size
            .min(p.max_task_payload_and_shared_memory_size),
        max_mesh_workgroup_storage_size: p
            .max_mesh_shared_memory_size
            .min(p.max_mesh_payload_and_shared_memory_size),
        max_mesh_output_locations: max_mesh_output_locations(
            p.mesh_output_per_vertex_granularity,
            p.mesh_output_per_primitive_granularity,
            p.max_mesh_output_memory_size,
        )?,
        max_mesh_multiview_view_count: if multiview {
            // The view mask has 32 bits.
            p.max_mesh_multiview_view_count.min(32)
        } else {
            0
        },
        ..wgt::Limits::defaults()
    };
    baseline.check_limits(&limits).then_some(limits)
}

pub(super) fn mesh_shader_preferences(
    properties: &vk::PhysicalDeviceMeshShaderPropertiesEXT,
) -> wgt::MeshShaderPreferences {
    let p = properties;
    wgt::MeshShaderPreferences {
        max_preferred_task_invocations_per_workgroup: p.max_preferred_task_work_group_invocations,
        max_preferred_mesh_invocations_per_workgroup: p.max_preferred_mesh_work_group_invocations,
        prefers_local_invocation_vertex_output: p.prefers_local_invocation_vertex_output != 0,
        prefers_local_invocation_primitive_output: p.prefers_local_invocation_primitive_output != 0,
        prefers_compact_vertex_output: p.prefers_compact_vertex_output != 0,
        prefers_compact_primitive_output: p.prefers_compact_primitive_output != 0,
    }
}

/// Returns the highest `max_mesh_output_locations` for which every shader that meets
/// `roundUp(32, vertices) * vertex_locations + roundUp(32, primitives) * primitive_locations <= 2048`
/// also fits into the driver's output memory, or `None` if that isn't even true for 8.
///
/// See [Mesh Shader Output](https://docs.vulkan.org/spec/latest/chapters/VK_NV_mesh_shader/mesh.html#mesh-output).
fn max_mesh_output_locations(
    vertex_granularity: u32,
    primitive_granularity: u32,
    output_memory: u32,
) -> Option<u32> {
    const MIN_LOCATIONS: u32 = 8;

    let supported = 1..=256;
    if !supported.contains(&vertex_granularity) || !supported.contains(&primitive_granularity) {
        return None;
    }

    // The rule rounds counts up to a multiple of 32, and rounding up to the granularity never makes a
    // higher count smaller, so no other counts can be worse.
    let counts = || (32..=256).step_by(32);
    let always_fits = |vertex_locations: u32, primitive_locations: u32| {
        counts().all(|vertices: u32| {
            counts().all(|primitives: u32| {
                let meets_rule =
                    vertices * vertex_locations + primitives * primitive_locations <= 2048;
                let size = 16
                    * (vertices.next_multiple_of(vertex_granularity) * vertex_locations
                        + primitives.next_multiple_of(primitive_granularity) * primitive_locations);
                !meets_rule || size <= output_memory
            })
        })
    };
    (MIN_LOCATIONS..=wgt::MAX_MESH_OUTPUT_LOCATIONS)
        .rev()
        .find(|&limit| {
            (1..=limit).all(|vertex_locations| {
                (0..=limit - vertex_locations)
                    .all(|primitive_locations| always_fits(vertex_locations, primitive_locations))
            })
        })
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    type Properties = vk::PhysicalDeviceMeshShaderPropertiesEXT<'static>;

    /// Exactly the baseline.
    fn baseline() -> Properties {
        Properties::default()
            .max_task_work_group_total_count(1 << 22)
            .max_task_work_group_count([65535; 3])
            .max_task_work_group_invocations(128)
            .max_task_work_group_size([128; 3])
            .max_task_payload_size(15344)
            .max_task_shared_memory_size(32752)
            .max_task_payload_and_shared_memory_size(32752)
            .max_mesh_work_group_total_count((1 << 20) - 1)
            .max_mesh_work_group_count([65535; 3])
            .max_mesh_work_group_invocations(128)
            .max_mesh_work_group_size([128; 3])
            .max_mesh_shared_memory_size(28656)
            .max_mesh_payload_and_shared_memory_size(28656)
            .max_mesh_output_memory_size(32768)
            .max_mesh_payload_and_output_memory_size(32768 + 15344)
            .max_mesh_output_components(124)
            .max_mesh_output_vertices(256)
            .max_mesh_output_primitives(256)
            .mesh_output_per_vertex_granularity(256)
            .mesh_output_per_primitive_granularity(256)
    }

    /// The limits that Vulkan requires.
    fn vulkan_minimum() -> Properties {
        baseline()
            .max_task_payload_size(16384)
            .max_task_shared_memory_size(32768)
            .max_task_payload_and_shared_memory_size(32768)
            .max_mesh_work_group_total_count(1 << 22)
            .max_mesh_shared_memory_size(28672)
            .max_mesh_payload_and_shared_memory_size(28672)
            .max_mesh_payload_and_output_memory_size(48128)
            .max_mesh_output_components(128)
            .max_mesh_output_layers(8)
            .max_mesh_multiview_view_count(1)
            .mesh_output_per_vertex_granularity(32)
            .mesh_output_per_primitive_granularity(32)
    }

    fn output_size(
        granularity: (u32, u32),
        vertices: u32,
        vertex_locations: u32,
        primitives: u32,
        primitive_locations: u32,
    ) -> u32 {
        16 * (vertices.next_multiple_of(granularity.0) * vertex_locations
            + primitives.next_multiple_of(granularity.1) * primitive_locations)
    }

    /// Returns whether a shader with exactly `locations` locations meets wgpu's rule, but not the
    /// driver's formula.
    fn has_counterexample(
        granularity: (u32, u32),
        memory: u32,
        locations: u32,
        counts: &[u32],
    ) -> bool {
        (1..=locations).any(|vertex_locations| {
            let primitive_locations = locations - vertex_locations;
            counts.iter().any(|&vertices| {
                counts.iter().any(|&primitives| {
                    vertices.next_multiple_of(32) * vertex_locations
                        + primitives.next_multiple_of(32) * primitive_locations
                        <= 2048
                        && output_size(
                            granularity,
                            vertices,
                            vertex_locations,
                            primitives,
                            primitive_locations,
                        ) > memory
                })
            })
        })
    }

    /// Vertex granularity, primitive granularity, output memory, and the expected limit.
    const LOCATIONS: &[(u32, u32, u32, Option<u32>)] = &[
        (1, 1, 32768, Some(31)),
        (8, 8, 32768, Some(31)),
        (32, 32, 32768, Some(31)),
        (128, 128, 65536, Some(22)),
        (128, 128, 32768, Some(8)),
        (256, 256, 32768, Some(8)),
        (64, 64, 32768, Some(8)),
        (256, 256, 65536, Some(16)),
        (128, 128, 131072, Some(31)),
        (1024, 1024, 65536, None),
        (24, 24, 32768, None),
        (48, 48, 32768, None),
        (192, 192, 32768, None),
        (24, 24, 65536, Some(31)),
        (48, 48, 65536, Some(31)),
        (192, 192, 65536, Some(13)),
        // Different granularities.
        (32, 128, 32768, Some(8)),
        (128, 32, 32768, Some(8)),
        (32, 128, 65536, Some(27)),
        (128, 32, 65536, Some(27)),
        (48, 64, 32768, None),
        (64, 48, 32768, None),
        (33, 256, 65536, Some(15)),
        // Nonsense.
        (0, 0, 0, None),
        (0, 32, 32768, None),
        (32, 0, 32768, None),
        (32, 32, 0, None),
        (128, 128, 12284, None),
        (257, 1, u32::MAX, None),
        (u32::MAX, u32::MAX, u32::MAX, None),
        (1, 1, u32::MAX, Some(31)),
        (255, 251, u32::MAX, Some(31)),
    ];

    #[test]
    fn location_limits() {
        for &(vertex, primitive, memory, expected) in LOCATIONS {
            assert_eq!(
                max_mesh_output_locations(vertex, primitive, memory),
                expected,
                "granularity {vertex}/{primitive}, memory {memory}"
            );
        }
    }

    #[test]
    fn location_limits_are_safe_and_tight() {
        let counts = (32..=256).step_by(32).collect::<Vec<_>>();
        for &(vertex, primitive, memory, limit) in LOCATIONS {
            if !(1..=256).contains(&vertex) || !(1..=256).contains(&primitive) {
                continue;
            }
            let granularity = (vertex, primitive);
            for locations in 1..=limit.unwrap_or(0) {
                assert!(
                    !has_counterexample(granularity, memory, locations, &counts),
                    "{granularity:?}, {memory}, {locations}"
                );
            }
            let next = limit.map_or(8, |limit| limit + 1);
            if next <= 31 {
                assert!(
                    (1..=next).any(|locations| has_counterexample(
                        granularity,
                        memory,
                        locations,
                        &counts
                    )),
                    "{granularity:?}, {memory}, {next}"
                );
            }
        }

        assert!(output_size((128, 128), 160, 10, 32, 13) > 65536);
        assert!(output_size((128, 128), 32, 1, 160, 8) > 32768);
    }

    /// `max_mesh_output_locations` only looks at multiples of 32.
    #[test]
    fn other_counts_do_not_change_location_limits() {
        let counts = (1..=256).collect::<Vec<_>>();
        let limit = |granularity, memory| {
            let first_bad = (1..=31)
                .find(|&locations| has_counterexample(granularity, memory, locations, &counts))
                .unwrap_or(32);
            Some(first_bad - 1).filter(|&limit| limit >= 8)
        };
        for (granularity, memory) in [
            ((3, 7), 32768),
            ((3, 7), 34000),
            ((24, 24), 34000),
            ((33, 100), 40000),
            ((48, 64), 40000),
            ((100, 64), 65536),
            ((192, 192), 65536),
            ((255, 1), 65536),
        ] {
            assert_eq!(
                max_mesh_output_locations(granularity.0, granularity.1, memory),
                limit(granularity, memory),
                "{granularity:?}, {memory}"
            );
        }
    }

    #[test]
    fn payload_limits() {
        for (payload, payload_and_output, output, expected) in [
            (16384, 48128, 32768, 15360),
            (16384, 49152, 32768, 16384),
            (65536, 81920, 32768, 49152),
        ] {
            let limits = mesh_shader_limits(
                &vulkan_minimum()
                    .max_task_payload_size(payload)
                    .max_mesh_payload_and_output_memory_size(payload_and_output)
                    .max_mesh_output_memory_size(output),
                false,
            )
            .unwrap();
            assert_eq!(limits.max_task_payload_size, expected);
        }
    }

    #[test]
    fn workgroup_storage_limits() {
        let limits = mesh_shader_limits(
            &vulkan_minimum()
                .max_task_shared_memory_size(65536)
                .max_task_payload_and_shared_memory_size(40000)
                .max_mesh_shared_memory_size(30000)
                .max_mesh_payload_and_shared_memory_size(65536),
            false,
        )
        .unwrap();
        assert_eq!(limits.max_task_workgroup_storage_size, 40000);
        assert_eq!(limits.max_mesh_workgroup_storage_size, 30000);
    }

    #[test]
    fn broken_drivers() {
        let none = |properties: Properties| {
            assert_eq!(
                mesh_shader_limits(&properties, true),
                None,
                "{properties:?}"
            );
        };
        none(Properties::default());
        none(vulkan_minimum().max_mesh_work_group_total_count(65535));
        none(
            vulkan_minimum()
                .max_mesh_output_memory_size(0)
                .mesh_output_per_vertex_granularity(0)
                .mesh_output_per_primitive_granularity(0),
        );
        none(vulkan_minimum().max_mesh_output_memory_size(12284));
        none(vulkan_minimum().max_mesh_payload_and_output_memory_size(32767));
        none(
            vulkan_minimum()
                .mesh_output_per_vertex_granularity(1024)
                .mesh_output_per_primitive_granularity(1024),
        );

        // Nothing overflows with the highest values. No payload fits next to an output of unknown size.
        let max = u32::MAX;
        let highest = Properties::default()
            .max_task_work_group_total_count(max)
            .max_task_work_group_count([max; 3])
            .max_task_work_group_invocations(max)
            .max_task_work_group_size([max; 3])
            .max_task_payload_size(max)
            .max_task_shared_memory_size(max)
            .max_task_payload_and_shared_memory_size(max)
            .max_mesh_work_group_total_count(max)
            .max_mesh_work_group_count([max; 3])
            .max_mesh_work_group_invocations(max)
            .max_mesh_work_group_size([max; 3])
            .max_mesh_shared_memory_size(max)
            .max_mesh_payload_and_shared_memory_size(max)
            .max_mesh_output_memory_size(max)
            .max_mesh_payload_and_output_memory_size(max)
            .max_mesh_output_components(max)
            .max_mesh_output_vertices(max)
            .max_mesh_output_primitives(max)
            .max_mesh_multiview_view_count(max)
            .mesh_output_per_vertex_granularity(1)
            .mesh_output_per_primitive_granularity(1);
        none(highest);
        let limits = mesh_shader_limits(&highest.max_mesh_output_memory_size(32768), true).unwrap();
        assert_eq!(limits.max_mesh_workgroup_total_count, max);
        assert_eq!(limits.max_task_payload_size, max - 32768);
        assert_eq!(limits.max_mesh_output_locations, 31);
        assert_eq!(limits.max_mesh_multiview_view_count, 32);
    }

    #[test]
    fn exactly_the_baseline() {
        let limits = mesh_shader_limits(&baseline(), false).unwrap();
        assert_eq!(
            limits,
            wgt::Limits::defaults().using_recommended_minimum_mesh_shader_values()
        );

        let lowered: &[fn(&mut Properties) -> &mut u32] = &[
            |p| &mut p.max_task_work_group_total_count,
            |p| &mut p.max_task_work_group_count[0],
            |p| &mut p.max_task_work_group_count[1],
            |p| &mut p.max_task_work_group_count[2],
            |p| &mut p.max_task_work_group_invocations,
            |p| &mut p.max_task_work_group_size[0],
            |p| &mut p.max_task_work_group_size[1],
            |p| &mut p.max_task_work_group_size[2],
            |p| &mut p.max_task_payload_size,
            |p| &mut p.max_task_shared_memory_size,
            |p| &mut p.max_task_payload_and_shared_memory_size,
            |p| &mut p.max_mesh_work_group_total_count,
            |p| &mut p.max_mesh_work_group_count[0],
            |p| &mut p.max_mesh_work_group_count[1],
            |p| &mut p.max_mesh_work_group_count[2],
            |p| &mut p.max_mesh_work_group_invocations,
            |p| &mut p.max_mesh_work_group_size[0],
            |p| &mut p.max_mesh_work_group_size[1],
            |p| &mut p.max_mesh_work_group_size[2],
            |p| &mut p.max_mesh_shared_memory_size,
            |p| &mut p.max_mesh_payload_and_shared_memory_size,
            |p| &mut p.max_mesh_output_memory_size,
            |p| &mut p.max_mesh_payload_and_output_memory_size,
            |p| &mut p.max_mesh_output_components,
            |p| &mut p.max_mesh_output_vertices,
            |p| &mut p.max_mesh_output_primitives,
        ];
        for (index, value) in lowered.iter().enumerate() {
            let mut properties = baseline();
            *value(&mut properties) -= 1;
            assert_eq!(mesh_shader_limits(&properties, false), None, "{index}");
        }
        let raised: [fn(&mut Properties) -> &mut u32; 2] = [
            |p| &mut p.mesh_output_per_vertex_granularity,
            |p| &mut p.mesh_output_per_primitive_granularity,
        ];
        for granularity in raised {
            let mut properties = baseline();
            *granularity(&mut properties) += 1;
            assert_eq!(mesh_shader_limits(&properties, false), None);
        }
    }

    /// Values from Mesa's source code, and AMD's 127 components.
    #[test]
    fn real_drivers() {
        let radv = vulkan_minimum()
            .max_task_work_group_invocations(1024)
            .max_task_work_group_size([1024; 3])
            .max_task_shared_memory_size(65536)
            .max_task_payload_and_shared_memory_size(65536)
            .max_mesh_work_group_invocations(256)
            .max_mesh_work_group_size([256; 3])
            .max_mesh_payload_and_shared_memory_size(16384 + 28672)
            .max_mesh_payload_and_output_memory_size(16384 + 32768)
            .max_mesh_multiview_view_count(8)
            .mesh_output_per_vertex_granularity(1)
            .mesh_output_per_primitive_granularity(1);
        let expected = wgt::Limits {
            max_mesh_workgroup_total_count: 1 << 22,
            max_task_payload_size: 16384,
            max_task_workgroup_storage_size: 65536,
            max_mesh_workgroup_storage_size: 28672,
            max_mesh_output_locations: 31,
            max_mesh_multiview_view_count: 8,
            ..wgt::Limits::defaults()
        };
        assert_eq!(mesh_shader_limits(&radv, true), Some(expected.clone()));

        let anv = radv
            .max_task_payload_size(65504)
            .max_task_payload_and_shared_memory_size(65504 + 65536)
            .max_mesh_shared_memory_size(65536)
            .max_mesh_payload_and_shared_memory_size(65504 + 65536)
            .max_mesh_payload_and_output_memory_size(65504 + 32768)
            .max_mesh_multiview_view_count(1)
            .mesh_output_per_vertex_granularity(8)
            .mesh_output_per_primitive_granularity(8);
        assert_eq!(
            mesh_shader_limits(&anv, false),
            Some(wgt::Limits {
                max_task_payload_size: 65504,
                max_mesh_workgroup_storage_size: 65536,
                max_mesh_multiview_view_count: 0,
                ..expected
            })
        );

        let limits =
            mesh_shader_limits(&vulkan_minimum().max_mesh_output_components(127), false).unwrap();
        assert_eq!(limits.max_mesh_output_locations, 31);
    }

    /// The features that `mesh_shader_features` returns for a device with task and mesh shaders.
    fn features(
        properties: &Properties,
        features: wgt::Features,
        subgroup_stages: Option<vk::ShaderStageFlags>,
    ) -> wgt::Features {
        let supported = vk::PhysicalDeviceMeshShaderFeaturesEXT::default()
            .mesh_shader(true)
            .task_shader(true);
        mesh_shader_features(&supported, properties, features, subgroup_stages)
    }

    const MESH: wgt::Features = wgt::Features::EXPERIMENTAL_MESH_SHADER
        .union(wgt::Features::EXPERIMENTAL_MESH_SHADER_POINTS);

    #[test]
    fn needs_task_and_mesh_shaders() {
        for mesh in [false, true] {
            for task in [false, true] {
                for multiview in [false, true] {
                    let supported = vk::PhysicalDeviceMeshShaderFeaturesEXT::default()
                        .mesh_shader(mesh)
                        .task_shader(task)
                        .multiview_mesh_shader(multiview);
                    let expected = match (mesh && task, multiview) {
                        (false, _) => wgt::Features::empty(),
                        (true, false) => MESH,
                        (true, true) => MESH | wgt::Features::EXPERIMENTAL_MESH_SHADER_MULTIVIEW,
                    };
                    let features =
                        mesh_shader_features(&supported, &baseline(), wgt::Features::empty(), None);
                    assert_eq!(features, expected, "{mesh} {task} {multiview}");
                }
            }
        }
    }

    #[test]
    fn no_features_below_the_baseline() {
        let none = wgt::Features::empty();
        assert_eq!(features(&baseline(), none, None), MESH);
        // Some Qualcomm drivers report this size.
        let small = baseline().max_mesh_work_group_size([128, 128, 64]);
        assert_eq!(features(&small, none, None), none);
        assert_eq!(features(&Properties::default(), none, None), none);
    }

    /// H09. The result is added to the other features, so it can't change `SUBGROUP`.
    #[test]
    fn mesh_shaders_need_subgroup_stages_with_subgroups() {
        use vk::ShaderStageFlags as Stages;
        use wgt::Features as F;

        let properties = baseline();
        let base = Stages::COMPUTE | Stages::FRAGMENT;
        for subgroup in [F::SUBGROUP, F::SUBGROUP_VERTEX] {
            for (stages, expected) in [
                (base, F::empty()),
                (base | Stages::TASK_EXT, F::empty()),
                (base | Stages::MESH_EXT, F::empty()),
                (base | Stages::TASK_EXT | Stages::MESH_EXT, MESH),
            ] {
                assert_eq!(features(&properties, subgroup, Some(stages)), expected);
            }
        }
        assert_eq!(features(&properties, F::empty(), Some(base)), MESH);
        assert_eq!(features(&properties, F::empty(), None), MESH);
    }

    #[test]
    fn preferences() {
        let mut properties = vulkan_minimum()
            .max_preferred_task_work_group_invocations(64)
            .max_preferred_mesh_work_group_invocations(256);
        let mut expected = wgt::MeshShaderPreferences {
            max_preferred_task_invocations_per_workgroup: 64,
            max_preferred_mesh_invocations_per_workgroup: 256,
            prefers_local_invocation_vertex_output: false,
            prefers_local_invocation_primitive_output: false,
            prefers_compact_vertex_output: false,
            prefers_compact_primitive_output: false,
        };
        assert_eq!(mesh_shader_preferences(&properties), expected);
        properties.prefers_local_invocation_vertex_output = vk::TRUE;
        expected.prefers_local_invocation_vertex_output = true;
        assert_eq!(mesh_shader_preferences(&properties), expected);
        properties.prefers_local_invocation_primitive_output = vk::TRUE;
        expected.prefers_local_invocation_primitive_output = true;
        assert_eq!(mesh_shader_preferences(&properties), expected);
        properties.prefers_compact_vertex_output = vk::TRUE;
        expected.prefers_compact_vertex_output = true;
        assert_eq!(mesh_shader_preferences(&properties), expected);
        properties.prefers_compact_primitive_output = vk::TRUE;
        expected.prefers_compact_primitive_output = true;
        assert_eq!(mesh_shader_preferences(&properties), expected);
    }

    #[test]
    fn view_counts() {
        for (reported, expected) in [(0, 0), (1, 1), (4, 4), (8, 8), (64, 32)] {
            let properties = vulkan_minimum().max_mesh_multiview_view_count(reported);
            let views = |multiview| {
                mesh_shader_limits(&properties, multiview)
                    .unwrap()
                    .max_mesh_multiview_view_count
            };
            assert_eq!(views(false), 0);
            assert_eq!(views(true), expected);
        }
    }
}
