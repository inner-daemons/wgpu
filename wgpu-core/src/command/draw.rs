use alloc::{boxed::Box, sync::Arc};

use thiserror::Error;

use wgt::error::{ErrorType, WebGpuError};

use super::bind::BinderError;
use crate::command::pass;
use crate::resource::InvalidResourceError;
use crate::validation::{InvalidWorkgroupSizeError, WorkgroupSizeCheck};
use crate::{
    binding_model::{BindingError, ImmediateUploadError},
    resource::{
        DestroyedResourceError, MissingBufferUsageError, MissingTextureUsageError, QuerySet,
        ResourceErrorIdent,
    },
    track::ResourceUsageCompatibilityError,
};

/// Error validating a draw call.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum DrawError {
    #[error("Blend constant needs to be set")]
    MissingBlendConstant,
    #[error("Render pipeline must be set")]
    MissingPipeline(#[from] pass::MissingPipeline),
    #[error("Currently set {pipeline} requires vertex buffer {index} to be set")]
    MissingVertexBuffer {
        pipeline: ResourceErrorIdent,
        index: usize,
    },
    #[error("Index buffer must be set")]
    MissingIndexBuffer,
    #[error(transparent)]
    IncompatibleBindGroup(#[from] Box<BinderError>),
    #[error("Vertex {last_vertex} extends beyond limit {vertex_limit} imposed by the buffer in slot {slot}. Did you bind the correct `Vertex` step-rate vertex buffer?")]
    VertexBeyondLimit {
        last_vertex: u64,
        vertex_limit: u64,
        slot: u32,
    },
    #[error("Instance {last_instance} extends beyond limit {instance_limit} imposed by the buffer in slot {slot}. Did you bind the correct `Instance` step-rate vertex buffer?")]
    InstanceBeyondLimit {
        last_instance: u64,
        instance_limit: u64,
        slot: u32,
    },
    #[error("Index {last_index} extends beyond limit {index_limit}. Did you bind the correct index buffer?")]
    IndexBeyondLimit { last_index: u64, index_limit: u64 },
    #[error("For indexed drawing with strip topology, {pipeline}'s strip index format {strip_index_format:?} must match index buffer format {buffer_format:?}")]
    UnmatchedStripIndexFormat {
        pipeline: ResourceErrorIdent,
        strip_index_format: Option<wgt::IndexFormat>,
        buffer_format: wgt::IndexFormat,
    },

    #[error(
        "Wrong pipeline type for this draw command. Attempted to call {} draw command on {} pipeline",
        if *wanted_mesh_pipeline {"mesh shader"} else {"standard"},
        if *wanted_mesh_pipeline {"standard"} else {"mesh shader"},
    )]
    WrongPipelineType { wanted_mesh_pipeline: bool },
    #[error(transparent)]
    InvalidGroupSize(#[from] InvalidWorkgroupSizeError),
    #[error(
        "Mesh shader draws are not allowed while a pipeline statistics query with {0:?} is active"
    )]
    MeshDrawDuringPipelineStatisticsQuery(wgt::PipelineStatisticsTypes),
    #[error("Not all immediate data required by the pipeline has been set via set_immediates (missing byte ranges: {missing})")]
    MissingImmediateData {
        missing: naga::valid::ImmediateSlots,
    },
    #[error("The number of bind groups + vertex buffers {given} exceeds the limit {limit}")]
    TooManyBindGroupsPlusVertexBuffers { given: u32, limit: u32 },
}

impl WebGpuError for DrawError {
    fn webgpu_error_type(&self) -> ErrorType {
        ErrorType::Validation
    }
}

/// Error encountered when encoding a render command.
/// This is the shared error set between render bundles and passes.
#[derive(Clone, Debug, Error)]
#[non_exhaustive]
pub enum RenderCommandError {
    #[error(transparent)]
    BindGroupIndexOutOfRange(#[from] pass::BindGroupIndexOutOfRange),
    #[error("Vertex buffer index {index} is greater than the device's requested `max_vertex_buffers` limit {max}")]
    VertexBufferIndexOutOfRange { index: u32, max: u32 },
    #[error(
        "Offset {offset} for vertex buffer in slot {slot} is not a multiple of `VERTEX_ALIGNMENT`"
    )]
    UnalignedVertexBuffer { slot: u32, offset: u64 },
    #[error("Offset {offset} for index buffer is not a multiple of {alignment}")]
    UnalignedIndexBuffer { offset: u64, alignment: usize },
    #[error("Render pipeline targets are incompatible with render pass")]
    IncompatiblePipelineTargets(#[from] crate::device::RenderPassCompatibilityError),
    #[error("{0} writes to depth, while the pass has read-only depth access")]
    IncompatibleDepthAccess(ResourceErrorIdent),
    #[error("{0} writes to stencil, while the pass has read-only stencil access")]
    IncompatibleStencilAccess(ResourceErrorIdent),
    #[error(transparent)]
    ResourceUsageCompatibility(#[from] ResourceUsageCompatibilityError),
    #[error(transparent)]
    DestroyedResource(#[from] DestroyedResourceError),
    #[error(transparent)]
    InvalidResource(#[from] InvalidResourceError),
    #[error(transparent)]
    MissingBufferUsage(#[from] MissingBufferUsageError),
    #[error(transparent)]
    MissingTextureUsage(#[from] MissingTextureUsageError),
    #[error(transparent)]
    ImmediateData(#[from] ImmediateUploadError),
    #[error(transparent)]
    BindingError(#[from] BindingError),
    #[error("Viewport size {{ w: {w}, h: {h} }} greater than device's requested `max_texture_dimension_2d` limit {max}, or less than zero")]
    InvalidViewportRectSize { w: f32, h: f32, max: u32 },
    #[error("Viewport has invalid rect {rect:?} for device's requested `max_texture_dimension_2d` limit; Origin less than -2 * `max_texture_dimension_2d` ({min}), or rect extends past 2 * `max_texture_dimension_2d` - 1 ({max})")]
    InvalidViewportRectPosition { rect: Rect<f32>, min: f32, max: f32 },
    #[error("Viewport minDepth {0} and/or maxDepth {1} are not in [0, 1]")]
    InvalidViewportDepth(f32, f32),
    #[error("Scissor {0:?} is not contained in the render target {1:?}")]
    InvalidScissorRect(Rect<u32>, wgt::Extent3d),
    #[error("Indirect buffer offset {0:?} is not a multiple of 4")]
    UnalignedIndirectBufferOffset(wgt::BufferAddress),
    #[error("Indirect draw arguments of {args_size} bytes (count = {count}) starting at {offset} would overrun buffer size of {buffer_size}")]
    IndirectBufferOverrun {
        count: u32,
        offset: u64,
        args_size: u64,
        buffer_size: u64,
    },
    #[error("Support for {0} is not implemented yet")]
    Unimplemented(&'static str),
}

impl WebGpuError for RenderCommandError {
    fn webgpu_error_type(&self) -> ErrorType {
        match self {
            Self::IncompatiblePipelineTargets(e) => e.webgpu_error_type(),
            Self::ResourceUsageCompatibility(e) => e.webgpu_error_type(),
            Self::DestroyedResource(e) => e.webgpu_error_type(),
            Self::InvalidResource(e) => e.webgpu_error_type(),
            Self::MissingBufferUsage(e) => e.webgpu_error_type(),
            Self::MissingTextureUsage(e) => e.webgpu_error_type(),
            Self::ImmediateData(e) => e.webgpu_error_type(),
            Self::BindingError(e) => e.webgpu_error_type(),

            Self::BindGroupIndexOutOfRange { .. }
            | Self::VertexBufferIndexOutOfRange { .. }
            | Self::UnalignedIndexBuffer { .. }
            | Self::UnalignedVertexBuffer { .. }
            | Self::IncompatibleDepthAccess(..)
            | Self::IncompatibleStencilAccess(..)
            | Self::InvalidViewportRectSize { .. }
            | Self::InvalidViewportRectPosition { .. }
            | Self::InvalidViewportDepth(..)
            | Self::InvalidScissorRect(..)
            | Self::UnalignedIndirectBufferOffset(..)
            | Self::IndirectBufferOverrun { .. }
            | Self::Unimplemented(..) => ErrorType::Validation,
        }
    }
}

pub use wgt::Rect;

/// Validates the grid of a direct mesh shader draw, and returns the total number of workgroups.
pub(crate) fn validate_mesh_draw_grid(
    limits: &wgt::Limits,
    has_task_shader: bool,
    grid: &[u32; 3],
) -> Result<u32, DrawError> {
    let check = if has_task_shader {
        WorkgroupSizeCheck {
            dimensions: grid,
            per_dimension_limits: &[wgt::MAX_TASK_WORKGROUPS_PER_DIMENSION; 3],
            per_dimension_limits_desc: "MAX_TASK_WORKGROUPS_PER_DIMENSION",

            total_limit: wgt::MAX_TASK_WORKGROUP_TOTAL_COUNT,
            total_limit_desc: "MAX_TASK_WORKGROUP_TOTAL_COUNT",
        }
    } else {
        WorkgroupSizeCheck {
            dimensions: grid,
            per_dimension_limits: &[wgt::MAX_MESH_WORKGROUPS_PER_DIMENSION; 3],
            per_dimension_limits_desc: "MAX_MESH_WORKGROUPS_PER_DIMENSION",

            total_limit: limits.max_mesh_workgroup_total_count,
            total_limit_desc: "Limits::max_mesh_workgroup_total_count",
        }
    };
    Ok(check.check_and_compute_total_invocations()?)
}

/// The pipeline statistics that must not be counted during a mesh shader draw.
///
/// See VUID-vkCmdDrawMeshTasksEXT-pipelineStatistics-07076.
const STATISTICS_WITHOUT_MESH_DRAWS: wgt::PipelineStatisticsTypes =
    wgt::PipelineStatisticsTypes::VERTEX_SHADER_INVOCATIONS
        .union(wgt::PipelineStatisticsTypes::CLIPPER_INVOCATIONS)
        .union(wgt::PipelineStatisticsTypes::CLIPPER_PRIMITIVES_OUT);

/// Validates a mesh shader draw against the active pipeline statistics query, if there is one.
pub(crate) fn validate_mesh_draw_query(
    active_query: Option<&(Arc<QuerySet>, u32)>,
) -> Result<(), DrawError> {
    let Some(wgt::QueryType::PipelineStatistics(types)) = active_query.map(|(set, _)| set.desc.ty)
    else {
        return Ok(());
    };
    let forbidden = types & STATISTICS_WITHOUT_MESH_DRAWS;
    if forbidden.is_empty() {
        Ok(())
    } else {
        Err(DrawError::MeshDrawDuringPipelineStatisticsQuery(forbidden))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The total must not stop at the highest value that the limit can have.
    #[test]
    fn mesh_draw_grid_with_highest_limit() {
        let limits = wgt::Limits {
            max_mesh_workgroup_total_count: u32::MAX,
            ..Default::default()
        };
        let check = |grid| validate_mesh_draw_grid(&limits, false, &grid);
        assert_eq!(check([65535, 257, 255]).unwrap(), 65535 * 65535);
        assert!(check([32768, 32768, 4]).is_err());
        assert!(check([65535; 3]).is_err());
    }
}
