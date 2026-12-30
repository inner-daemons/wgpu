//! Capturing pipelines for later precompilation with [`wgpu_shaders`].

use alloc::{sync::Arc, vec::Vec};

use wgpu_shaders::{RecordedLayout, RecordedPipeline, RecordedStage, RecordedState, Recording};

use crate::{
    binding_model::PipelineLayout,
    device::Device,
    pipeline::{ProgrammableStageDescriptor, ShaderModuleState},
};

impl Device {
    /// Start recording every pipeline that is created successfully.
    pub fn start_pipeline_recording(&self) {
        *self.pipeline_recording.lock() = Some(Recording::default());
    }

    pub fn finish_pipeline_recording(&self) -> Recording {
        self.pipeline_recording.lock().take().unwrap_or_default()
    }

    /// `stages` pairs each stage with its resolved entry point name.
    /// Passthrough stages have nothing to compile and are left out.
    pub(super) fn record_pipeline(
        &self,
        label: Option<&str>,
        layout: &PipelineLayout,
        stages: &[(naga::ShaderStage, &ProgrammableStageDescriptor<'_>, &str)],
        state: impl FnOnce() -> RecordedState,
    ) {
        let mut recording = self.pipeline_recording.lock();
        let Some(recording) = recording.as_mut() else {
            return;
        };
        recording.pipelines.push(RecordedPipeline {
            label: label.map(Into::into),
            layout: RecordedLayout {
                bind_groups: layout
                    .bind_group_layouts
                    .iter()
                    .map(|bgl| {
                        bgl.as_ref()
                            .map(|bgl| bgl.entries.values().copied().collect())
                    })
                    .collect(),
                immediate_size: layout.immediate_size,
            },
            stages: stages
                .iter()
                .filter_map(|&(stage, desc, entry_point)| {
                    let Ok(&ShaderModuleState::NagaModule {
                        ref shader,
                        runtime_checks,
                    }) = desc.module.state()
                    else {
                        return None;
                    };
                    Some(RecordedStage {
                        shader: Arc::clone(shader),
                        stage,
                        entry_point: entry_point.into(),
                        constants: desc.constants.clone(),
                        runtime_checks,
                        zero_initialize_workgroup_memory: desc.zero_initialize_workgroup_memory,
                    })
                })
                .collect::<Vec<_>>(),
            state: state(),
        });
    }
}
