//! Shader compilation shared by `wgpu-hal` and offline precompilation.
//!
//! A backend's device is described by a plain-data profile. Compiling for the
//! local device and precompiling for any other device both go through the
//! compiler built from that profile.

#![no_std]

extern crate alloc;

use alloc::{borrow::Cow, string::String};
use core::fmt;

mod recording;
#[cfg(feature = "vulkan")]
pub mod vulkan;

pub use recording::*;

#[derive(Debug, Clone)]
pub struct DebugSource {
    pub file_name: Cow<'static, str>,
    pub source_code: Cow<'static, str>,
}

/// Naga shader module.
#[derive(Default, Clone)]
pub struct NagaShader {
    /// Shader module IR.
    pub module: Cow<'static, naga::Module>,
    /// Analysis information of the module.
    pub info: naga::valid::ModuleInfo,
    /// Source codes for debug
    pub debug_source: Option<DebugSource>,
}

// Custom implementation avoids the need to generate Debug impl code
// for the whole Naga module and info.
impl fmt::Debug for NagaShader {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "Naga shader")
    }
}

/// One entry point to compile, with everything about it that is independent of
/// the device.
#[derive(Clone, Copy, Debug)]
pub struct StageInput<'a> {
    pub shader: &'a NagaShader,
    pub stage: naga::ShaderStage,
    pub entry_point: &'a str,
    pub constants: &'a naga::back::PipelineConstants,
    pub runtime_checks: wgpu_types::ShaderRuntimeChecks,
    pub zero_initialize_workgroup_memory: bool,
}

#[derive(Clone, Debug, thiserror::Error)]
pub enum CompileError {
    #[error("{0}")]
    PipelineConstants(String),
    #[error("{0}")]
    Backend(String),
    #[error("Not supported by the profile: {0}")]
    Unsupported(String),
}
