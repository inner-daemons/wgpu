//! SPIR-V compilation for the Vulkan backend.

use alloc::{collections::BTreeMap, format, vec, vec::Vec};
use core::num::NonZeroU32;

use naga::{back::spv, proc::BoundsCheckPolicy};
use wgpu_types as wgt;

use crate::{CompileError, NagaShader, StageInput};

/// Everything about a Vulkan device that affects the SPIR-V compiled for it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VulkanProfile {
    /// Highest SPIR-V version the device accepts.
    pub spirv_version: (u8, u8),
    /// Features enabled on the device, not all those the adapter supports.
    pub features: wgt::Features,
    pub downlevel_flags: wgt::DownlevelFlags,
    pub shader_integer_dot_product: bool,
    pub shader_int8: bool,
    /// Only used when `features` contains [`wgt::Features::SHADER_F16`].
    pub storage_input_output_16: bool,
    pub robust_buffer_access_2: bool,
    pub robust_image_access: bool,
    /// The device zero-initializes workgroup memory natively.
    pub zero_initialize_workgroup_memory: bool,
    pub max_mesh_workgroups_per_dimension: u32,
    pub max_mesh_workgroup_total_count: u32,
    pub workarounds: ShaderWorkarounds,
    /// Emit names and other debug instructions.
    pub debug: bool,
    /// Print a message from the shader when a ray query or ray trace is invalid.
    pub debug_printf: bool,
}

/// Driver bugs that need different SPIR-V.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ShaderWorkarounds {
    pub no_varying_names: bool,
    pub copy_matrix_parameters: bool,
    /// Overrides native zero initialization for task and mesh shaders.
    pub polyfill_mesh_task_workgroup_zero_init: bool,
}

/// The native slot of one binding within its descriptor set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub binding: u32,
    pub binding_array_size: Option<NonZeroU32>,
    /// Takes four consecutive slots, starting at `binding`.
    pub external_texture: bool,
}

/// Assign native slots to the entries of a bind group layout, in order.
///
/// Returns pairs of the original binding index and its slot.
pub fn assign_slots(entries: &[wgt::BindGroupLayoutEntry]) -> Vec<(u32, Slot)> {
    let mut next_binding = 0;
    entries
        .iter()
        .map(|entry| {
            let external_texture = matches!(entry.ty, wgt::BindingType::ExternalTexture);
            let slot = Slot {
                binding: next_binding,
                binding_array_size: entry.count,
                external_texture,
            };
            next_binding += if external_texture { 4 } else { 1 };
            (entry.binding, slot)
        })
        .collect()
}

/// Combine the slots of a pipeline layout's groups.
pub fn binding_map<'a>(
    groups: impl IntoIterator<Item = Option<&'a [(u32, Slot)]>>,
) -> spv::BindingMap {
    let mut map = BTreeMap::new();
    for (group, slots) in groups.into_iter().enumerate() {
        for &(binding, slot) in slots.unwrap_or_default() {
            map.insert(
                naga::ResourceBinding {
                    group: group as u32,
                    binding,
                },
                spv::BindingInfo {
                    descriptor_set: group as u32,
                    binding: slot.binding,
                    binding_array_size: slot.binding_array_size.map(NonZeroU32::get),
                    external_texture: slot.external_texture,
                },
            );
        }
    }
    map
}

/// Compiles shaders for one [`VulkanProfile`].
#[derive(Debug)]
pub struct VulkanCompiler {
    profile: VulkanProfile,
    options: spv::Options<'static>,
}

impl VulkanCompiler {
    pub fn new(profile: VulkanProfile) -> Self {
        let options = profile.options();
        Self { profile, options }
    }

    pub fn profile(&self) -> &VulkanProfile {
        &self.profile
    }

    /// Check that the profile has the features a module needs.
    ///
    /// `wgpu-core` does this for the local device. Compilation does not: the
    /// SPIR-V backend uses capabilities such as `Float16` without checking
    /// that they are available when a type only occurs inside functions.
    pub fn check_supported(&self, shader: &NagaShader) -> Result<(), CompileError> {
        wgpu_naga_bridge::create_validator(
            self.profile.features,
            self.profile.downlevel_flags,
            naga::valid::ValidationFlags::all(),
        )
        .validate(&shader.module)
        .map(drop)
        .map_err(|e| {
            let mut message = format!("{e}");
            let mut source = core::error::Error::source(e.as_inner());
            while let Some(inner) = source {
                message.push_str(&format!(": {inner}"));
                source = inner.source();
            }
            CompileError::Unsupported(message)
        })
    }

    /// Compile one entry point for a pipeline.
    pub fn compile_stage(
        &self,
        input: &StageInput<'_>,
        binding_map: &spv::BindingMap,
    ) -> Result<Vec<u32>, CompileError> {
        let checks = input.runtime_checks;
        let mut options = self.options_for(input.shader);
        if !checks.bounds_checks {
            options.bounds_check_policies = UNCHECKED;
        }
        options.binding_map = binding_map.clone();
        options.force_loop_bounding = checks.force_loop_bounding;
        options.ray_query_initialization_tracking = checks.ray_query_initialization_tracking;
        if !checks.task_shader_dispatch_tracking {
            options.task_dispatch_limits = None;
        }
        options.mesh_shader_primitive_indices_clamp = checks.mesh_shader_primitive_indices_clamp;
        options.emit_int_div_checks = checks.int_div_checks;

        let is_mesh_or_task = matches!(
            input.stage,
            naga::ShaderStage::Task | naga::ShaderStage::Mesh
        );
        if !input.zero_initialize_workgroup_memory {
            options.zero_initialize_workgroup_memory = spv::ZeroInitializeWorkgroupMemoryMode::None;
        } else if is_mesh_or_task
            && self
                .profile
                .workarounds
                .polyfill_mesh_task_workgroup_zero_init
        {
            options.zero_initialize_workgroup_memory =
                spv::ZeroInitializeWorkgroupMemoryMode::Polyfill;
        }

        let (module, info) = naga::back::pipeline_constants::process_overrides(
            &input.shader.module,
            &input.shader.info,
            Some((input.stage, input.entry_point)),
            input.constants,
        )
        .map_err(|e| CompileError::PipelineConstants(format!("{e}")))?;

        let pipeline_options = spv::PipelineOptions {
            entry_point: input.entry_point.into(),
            shader_stage: input.stage,
        };
        spv::write_vec(&module, &info, &options, Some(&pipeline_options))
            .map_err(|e| CompileError::Backend(format!("{e}")))
    }

    /// Compile all entry points of a module without overrides, before the
    /// pipelines that will use it are known.
    pub fn compile_module(
        &self,
        shader: &NagaShader,
        runtime_checks: wgt::ShaderRuntimeChecks,
    ) -> Result<Vec<u32>, CompileError> {
        let mut options = self.options_for(shader);
        if !runtime_checks.bounds_checks {
            options.bounds_check_policies = UNCHECKED;
        }
        spv::write_vec(&shader.module, &shader.info, &options, None)
            .map_err(|e| CompileError::Backend(format!("{e}")))
    }

    fn options_for<'a>(&self, shader: &'a NagaShader) -> spv::Options<'a> {
        let mut options: spv::Options<'a> = self.options.clone();
        options.debug_info = shader.debug_source.as_ref().map(|d| spv::DebugInfo {
            source_code: d.source_code.as_ref(),
            file_name: d.file_name.as_ref(),
            language: spv::SourceLanguage::WGSL,
        });
        options
    }
}

const UNCHECKED: naga::proc::BoundsCheckPolicies = naga::proc::BoundsCheckPolicies {
    index: BoundsCheckPolicy::Unchecked,
    buffer: BoundsCheckPolicy::Unchecked,
    image_load: BoundsCheckPolicy::Unchecked,
    binding_array: BoundsCheckPolicy::Unchecked,
};

impl VulkanProfile {
    fn options(&self) -> spv::Options<'static> {
        let features = self.features;

        // The following capabilities are always available
        // see https://registry.khronos.org/vulkan/specs/1.3-extensions/html/chap52.html#spirvenv-capabilities
        let mut capabilities = vec![
            spv::Capability::Shader,
            spv::Capability::Matrix,
            spv::Capability::Sampled1D,
            spv::Capability::Image1D,
            spv::Capability::ImageQuery,
            spv::Capability::DerivativeControl,
            spv::Capability::StorageImageExtendedFormats,
        ];

        if self
            .downlevel_flags
            .contains(wgt::DownlevelFlags::CUBE_ARRAY_TEXTURES)
        {
            capabilities.push(spv::Capability::SampledCubeArray);
        }

        if self
            .downlevel_flags
            .contains(wgt::DownlevelFlags::MULTISAMPLED_SHADING)
        {
            capabilities.push(spv::Capability::SampleRateShading);
        }

        if features.contains(wgt::Features::MULTIVIEW) {
            capabilities.push(spv::Capability::MultiView);
        }

        if features.contains(wgt::Features::PRIMITIVE_INDEX) {
            capabilities.push(spv::Capability::Geometry);
        }

        if features.intersects(wgt::Features::SUBGROUP | wgt::Features::SUBGROUP_VERTEX) {
            capabilities.push(spv::Capability::GroupNonUniform);
            capabilities.push(spv::Capability::GroupNonUniformVote);
            capabilities.push(spv::Capability::GroupNonUniformArithmetic);
            capabilities.push(spv::Capability::GroupNonUniformBallot);
            capabilities.push(spv::Capability::GroupNonUniformShuffle);
            capabilities.push(spv::Capability::GroupNonUniformShuffleRelative);
            capabilities.push(spv::Capability::GroupNonUniformQuad);
        }

        if features.intersects(
            wgt::Features::SAMPLED_TEXTURE_AND_STORAGE_BUFFER_ARRAY_NON_UNIFORM_INDEXING
                | wgt::Features::STORAGE_TEXTURE_ARRAY_NON_UNIFORM_INDEXING
                | wgt::Features::UNIFORM_BUFFER_BINDING_ARRAYS,
        ) {
            capabilities.push(spv::Capability::ShaderNonUniform);
        }
        if features.contains(wgt::Features::BGRA8UNORM_STORAGE) {
            capabilities.push(spv::Capability::StorageImageWriteWithoutFormat);
        }

        if features.contains(wgt::Features::EXPERIMENTAL_RAY_QUERY) {
            capabilities.push(spv::Capability::RayQueryKHR);
        }

        if features.contains(wgt::Features::SHADER_INT64) {
            capabilities.push(spv::Capability::Int64);
        }

        if features.contains(wgt::Features::SHADER_F16) {
            capabilities.push(spv::Capability::Float16);
        }

        if features.contains(wgt::Features::SHADER_F64) {
            capabilities.push(spv::Capability::Float64);
        }

        if features.contains(wgt::Features::SHADER_I16) {
            capabilities.push(spv::Capability::Int16);
        }

        if features.intersects(
            wgt::Features::SHADER_INT64_ATOMIC_ALL_OPS
                | wgt::Features::SHADER_INT64_ATOMIC_MIN_MAX
                | wgt::Features::TEXTURE_INT64_ATOMIC,
        ) {
            capabilities.push(spv::Capability::Int64Atomics);
        }

        if features.intersects(wgt::Features::TEXTURE_INT64_ATOMIC) {
            capabilities.push(spv::Capability::Int64ImageEXT);
        }

        if features.contains(wgt::Features::SHADER_FLOAT32_ATOMIC) {
            capabilities.push(spv::Capability::AtomicFloat32AddEXT);
        }

        if features.contains(wgt::Features::CLIP_DISTANCES) {
            capabilities.push(spv::Capability::ClipDistance);
        }

        // Vulkan bundles both barycentrics and per-vertex attributes under the same feature.
        if features
            .intersects(wgt::Features::SHADER_BARYCENTRICS | wgt::Features::SHADER_PER_VERTEX)
        {
            capabilities.push(spv::Capability::FragmentBarycentricKHR);
        }

        if features.contains(wgt::Features::SHADER_DRAW_INDEX) {
            capabilities.push(spv::Capability::DrawParameters);
        }

        if features.contains(wgt::Features::EXPERIMENTAL_RAY_QUERY) {
            capabilities.push(spv::Capability::RayQueryKHR);
        }
        if features.contains(wgt::Features::EXPERIMENTAL_RAY_TRACING_PIPELINES) {
            capabilities.push(spv::Capability::RayTracingKHR);
        }
        if features.contains(wgt::Features::EXPERIMENTAL_RAY_HIT_VERTEX_RETURN) {
            capabilities.push(spv::Capability::RayQueryPositionFetchKHR)
        }
        if features.contains(wgt::Features::EXPERIMENTAL_RAY_TRACING_INVOCATION_REORDER) {
            capabilities.push(spv::Capability::ShaderInvocationReorderEXT);
        }
        if features.contains(wgt::Features::EXPERIMENTAL_MESH_SHADER) {
            capabilities.push(spv::Capability::MeshShadingEXT);
        }
        if features.contains(wgt::Features::EXPERIMENTAL_COOPERATIVE_MATRIX) {
            capabilities.push(spv::Capability::CooperativeMatrixKHR);
            // TODO: expose this more generally
            capabilities.push(spv::Capability::VulkanMemoryModel);
        }
        if self.shader_integer_dot_product {
            // See <https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_KHR_shader_integer_dot_product.html#_new_spir_v_capabilities>.
            capabilities.extend(&[
                spv::Capability::DotProductInputAllKHR,
                spv::Capability::DotProductInput4x8BitKHR,
                spv::Capability::DotProductInput4x8BitPackedKHR,
                spv::Capability::DotProductKHR,
            ]);
        }
        if self.shader_int8 {
            // See <https://registry.khronos.org/vulkan/specs/latest/man/html/VkPhysicalDeviceShaderFloat16Int8Features.html#extension-features-shaderInt8>.
            capabilities.extend(&[spv::Capability::Int8]);
        }

        let mut flags = spv::WriterFlags::empty();
        flags.set(spv::WriterFlags::DEBUG, self.debug);
        flags.set(
            spv::WriterFlags::LABEL_VARYINGS,
            !self.workarounds.no_varying_names,
        );
        flags.set(
            spv::WriterFlags::COPY_MATRIX_PARAMETERS,
            self.workarounds.copy_matrix_parameters,
        );
        // This could depend on the primitive topology.
        flags.set(spv::WriterFlags::FORCE_POINT_SIZE, true);
        flags.set(
            spv::WriterFlags::PRINT_ON_RAY_QUERY_INITIALIZATION_FAIL
                | spv::WriterFlags::PRINT_ON_TRACE_RAYS_FAIL,
            self.debug_printf,
        );

        spv::Options {
            lang_version: self.spirv_version,
            flags,
            capabilities: Some(capabilities.iter().cloned().collect()),
            bounds_check_policies: naga::proc::BoundsCheckPolicies {
                index: BoundsCheckPolicy::Restrict,
                buffer: if self.robust_buffer_access_2 {
                    BoundsCheckPolicy::Unchecked
                } else {
                    BoundsCheckPolicy::Restrict
                },
                image_load: if self.robust_image_access {
                    BoundsCheckPolicy::Unchecked
                } else {
                    BoundsCheckPolicy::Restrict
                },
                // TODO: support bounds checks on binding arrays
                binding_array: BoundsCheckPolicy::Unchecked,
            },
            zero_initialize_workgroup_memory: if self.zero_initialize_workgroup_memory {
                spv::ZeroInitializeWorkgroupMemoryMode::Native
            } else {
                spv::ZeroInitializeWorkgroupMemoryMode::Polyfill
            },
            force_loop_bounding: true,
            ray_query_initialization_tracking: true,
            use_storage_input_output_16: features.contains(wgt::Features::SHADER_F16)
                && self.storage_input_output_16,
            fake_missing_bindings: false,
            binding_map: BTreeMap::default(),
            debug_info: None,
            task_dispatch_limits: Some(naga::back::TaskDispatchLimits {
                max_mesh_workgroups_per_dim: self.max_mesh_workgroups_per_dimension,
                max_mesh_workgroups_total: self.max_mesh_workgroup_total_count,
            }),
            mesh_shader_primitive_indices_clamp: true,
            trace_ray_argument_validation: true,
            emit_int_div_checks: true,
        }
    }
}
