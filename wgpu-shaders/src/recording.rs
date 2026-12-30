#[cfg(feature = "vulkan")]
use alloc::{borrow::Cow, format};
use alloc::{string::String, sync::Arc, vec::Vec};
use core::num::NonZeroU32;

use wgpu_types as wgt;

use crate::NagaShader;
#[cfg(feature = "vulkan")]
use crate::{CompileError, StageInput};

/// Pipelines captured from an application, without anything specific to the
/// device they were captured on.
#[derive(Clone, Debug, Default)]
pub struct Recording {
    pub pipelines: Vec<RecordedPipeline>,
}

#[derive(Clone, Debug)]
pub struct RecordedPipeline {
    pub label: Option<String>,
    pub layout: RecordedLayout,
    pub stages: Vec<RecordedStage>,
    pub state: RecordedState,
}

/// A resolved pipeline layout. Derived layouts are recorded as if they had
/// been given explicitly.
#[derive(Clone, Debug, Default)]
pub struct RecordedLayout {
    /// Entries of each group, sorted by binding.
    pub bind_groups: Vec<Option<Vec<wgt::BindGroupLayoutEntry>>>,
    pub immediate_size: u32,
}

#[derive(Clone, Debug)]
pub struct RecordedStage {
    /// The module before overrides are applied, shared by the stages using it.
    pub shader: Arc<NagaShader>,
    pub stage: naga::ShaderStage,
    pub entry_point: String,
    pub constants: naga::back::PipelineConstants,
    pub runtime_checks: wgt::ShaderRuntimeChecks,
    pub zero_initialize_workgroup_memory: bool,
}

/// Fixed-function state. Vulkan's SPIR-V does not depend on it, but the output
/// of other backends does.
#[derive(Clone, Debug)]
pub enum RecordedState {
    Compute,
    Render {
        /// `None` for mesh pipelines.
        vertex_buffers: Option<Vec<Option<RecordedVertexBuffer>>>,
        primitive: wgt::PrimitiveState,
        depth_stencil: Option<wgt::DepthStencilState>,
        multisample: wgt::MultisampleState,
        color_targets: Vec<Option<wgt::ColorTargetState>>,
        multiview_mask: Option<NonZeroU32>,
    },
}

#[derive(Clone, Debug)]
pub struct RecordedVertexBuffer {
    pub array_stride: wgt::BufferAddress,
    pub step_mode: wgt::VertexStepMode,
    pub attributes: Vec<wgt::VertexAttribute>,
}

/// A device to precompile for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Profile {
    #[cfg(feature = "vulkan")]
    Vulkan(crate::vulkan::VulkanProfile),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blob {
    #[cfg(feature = "vulkan")]
    SpirV(Vec<u32>),
}

#[cfg(feature = "vulkan")]
#[derive(Clone, Debug)]
pub struct PrecompiledStage {
    /// Index into [`Recording::pipelines`].
    pub pipeline: usize,
    /// Index into the profiles given to [`precompile`].
    pub profile: usize,
    pub stage: naga::ShaderStage,
    pub entry_point: String,
    /// A pipeline may need features that a profile lacks, so each stage fails
    /// on its own.
    pub blob: Result<Blob, CompileError>,
}

/// Compile every recorded pipeline for every profile.
#[cfg(feature = "vulkan")]
pub fn precompile(recording: &Recording, profiles: &[Profile]) -> Vec<PrecompiledStage> {
    let mut blobs = Vec::new();
    for (profile_index, profile) in profiles.iter().enumerate() {
        match *profile {
            Profile::Vulkan(ref profile) => {
                let compiler = crate::vulkan::VulkanCompiler::new(profile.clone());
                for (pipeline_index, pipeline) in recording.pipelines.iter().enumerate() {
                    let slots = pipeline
                        .layout
                        .bind_groups
                        .iter()
                        .map(|entries| entries.as_deref().map(crate::vulkan::assign_slots))
                        .collect::<Vec<_>>();
                    let binding_map =
                        crate::vulkan::binding_map(slots.iter().map(Option::as_deref));
                    for stage in &pipeline.stages {
                        blobs.push(PrecompiledStage {
                            pipeline: pipeline_index,
                            profile: profile_index,
                            stage: stage.stage,
                            entry_point: stage.entry_point.clone(),
                            blob: compiler
                                .check_supported(&stage.shader)
                                .and_then(|()| stage.resolve_overrides())
                                .and_then(|shader| {
                                    compiler.compile_stage(
                                        &stage.as_input(&shader, &Default::default()),
                                        &binding_map,
                                    )
                                })
                                .map(Blob::SpirV),
                        });
                    }
                }
            }
        }
    }
    blobs
}

#[cfg(feature = "vulkan")]
impl RecordedStage {
    /// Apply the constants, as `wgpu-core` does before it calls `wgpu-hal`.
    ///
    /// Compilation runs `process_overrides` again. Running it once instead
    /// gives different SPIR-V if the module has overrides.
    fn resolve_overrides(&self) -> Result<NagaShader, CompileError> {
        let (module, info) = naga::back::pipeline_constants::process_overrides(
            &self.shader.module,
            &self.shader.info,
            Some((self.stage, &self.entry_point)),
            &self.constants,
        )
        .map_err(|e| CompileError::PipelineConstants(format!("{e}")))?;
        Ok(NagaShader {
            module: Cow::Owned(module.into_owned()),
            info: info.into_owned(),
            debug_source: self.shader.debug_source.clone(),
        })
    }

    fn as_input<'a>(
        &'a self,
        resolved: &'a NagaShader,
        no_constants: &'a naga::back::PipelineConstants,
    ) -> StageInput<'a> {
        StageInput {
            shader: resolved,
            stage: self.stage,
            entry_point: &self.entry_point,
            constants: no_constants,
            runtime_checks: self.runtime_checks,
            zero_initialize_workgroup_memory: self.zero_initialize_workgroup_memory,
        }
    }
}
