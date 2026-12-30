//! The statements of task and mesh shaders, and the variables they write.

use alloc::vec::Vec;

use spirv::Word;

use super::{
    f16_polyfill::F16IoPolyfill, helpers::BindingDecorations, Error, Instruction, NumericType,
    Writer, WriterFlags,
};
use crate::{proc::IndexableLength, Handle};

/// The output variables of a mesh shader.
///
/// Built-ins share an array of structures for all vertices, and another one for
/// all primitives. The primitive indices and each location have an array of
/// their own. Some drivers can't handle other layouts, even if they are valid.
pub(super) struct MeshOutputs {
    vertex: Vec<OutputMember>,
    /// Vulkan requires a size for points, which WGSL has no name for.
    point_size: Option<OutputPlace>,
    /// `None` if the shader has no primitive type.
    primitive: Option<Vec<OutputMember>>,
    indices: OutputPlace,
}

/// Where a value is stored for each vertex or primitive.
struct OutputPlace {
    /// A variable with an array.
    array_id: Word,
    /// The constant for the member, if the array's elements are structures.
    member_id: Option<Word>,
    /// The type of the stored value.
    type_id: Word,
}

/// Where a member of the shader's vertex or primitive type is stored.
struct OutputMember {
    place: OutputPlace,
    /// The type of the member itself.
    type_id: Word,
    conversion: Conversion,
}

enum Conversion {
    None,
    FlipY,
    F16ToF32,
    /// The type of the member has an `ArrayStride`, which outputs must not have.
    /// So the two types differ, and each element is stored on its own.
    Array {
        element_type_id: Word,
        length: u32,
    },
}

impl Writer {
    /// Declare the output variables of a mesh shader, and add them to
    /// `varying_ids`.
    pub(super) fn write_mesh_outputs(
        &mut self,
        ir_module: &crate::Module,
        info: &crate::MeshStageInfo,
        varying_ids: &mut Vec<Word>,
    ) -> Result<MeshOutputs, Error> {
        let has_point_size = info.topology == crate::MeshOutputTopology::Points;
        let (vertex, point_size) = self.write_mesh_output_members(
            ir_module,
            info.vertex_output_type,
            info.max_vertices,
            has_point_size,
            "naga_vertex_builtin_outputs",
            varying_ids,
        )?;

        let u32_type_id = self.get_u32_type_id();
        let (indices_type_id, built_in) = match info.topology {
            crate::MeshOutputTopology::Points => {
                (u32_type_id, spirv::BuiltIn::PrimitivePointIndicesEXT)
            }
            crate::MeshOutputTopology::Lines => (
                self.get_vec2u_type_id(),
                spirv::BuiltIn::PrimitiveLineIndicesEXT,
            ),
            crate::MeshOutputTopology::Triangles => (
                self.get_numeric_type_id(NumericType::Vector {
                    size: crate::VectorSize::Tri,
                    scalar: crate::Scalar::U32,
                }),
                spirv::BuiltIn::PrimitiveTriangleIndicesEXT,
            ),
        };
        let indices_id = self.write_mesh_output_array(
            indices_type_id,
            info.max_primitives,
            Some("naga_primitive_indices_outputs"),
            varying_ids,
        );
        self.decorate(indices_id, spirv::Decoration::BuiltIn, &[built_in as Word]);

        let primitive = match info.primitive_output_type {
            Some(ty) => {
                let (members, _) = self.write_mesh_output_members(
                    ir_module,
                    ty,
                    info.max_primitives,
                    false,
                    "naga_primitive_builtin_outputs",
                    varying_ids,
                )?;
                if let Some(built_in) = members.iter().find(|m| m.place.member_id.is_some()) {
                    self.decorate(
                        built_in.place.array_id,
                        spirv::Decoration::PerPrimitiveEXT,
                        &[],
                    );
                }
                Some(members)
            }
            None => None,
        };

        Ok(MeshOutputs {
            vertex,
            point_size,
            primitive,
            indices: OutputPlace {
                array_id: indices_id,
                member_id: None,
                type_id: indices_type_id,
            },
        })
    }

    fn write_mesh_output_array(
        &mut self,
        element_type_id: Word,
        length: u32,
        debug_name: Option<&str>,
        varying_ids: &mut Vec<Word>,
    ) -> Word {
        let length_id = self.get_index_constant(length);
        let array_type_id = self.id_gen.next();
        Instruction::type_array(array_type_id, element_type_id, length_id)
            .to_words(&mut self.logical_layout.declarations);
        let class = spirv::StorageClass::Output;
        let pointer_type_id = self.get_pointer_type_id(array_type_id, class);
        let id = self.id_gen.next();
        Instruction::variable(pointer_type_id, id, class, None)
            .to_words(&mut self.logical_layout.declarations);
        if let Some(name) = debug_name {
            if self.flags.contains(WriterFlags::DEBUG) {
                self.debugs.push(Instruction::name(id, name));
            }
        }
        varying_ids.push(id);
        id
    }

    /// Declare the variables for the members of `ty`, a vertex or primitive type,
    /// and for the size of points if `has_point_size` is set.
    fn write_mesh_output_members(
        &mut self,
        ir_module: &crate::Module,
        ty: Handle<crate::Type>,
        length: u32,
        has_point_size: bool,
        built_ins_name: &str,
        varying_ids: &mut Vec<Word>,
    ) -> Result<(Vec<OutputMember>, Option<OutputPlace>), Error> {
        let crate::TypeInner::Struct { ref members, .. } = ir_module.types[ty].inner else {
            return Err(Error::Validation("mesh shader outputs must be structures"));
        };

        // The variable for the block isn't known yet, so its members get 0.
        let block_type_id = self.id_gen.next();
        let mut block_member_type_ids = Vec::new();
        let mut outputs = Vec::with_capacity(members.len());
        for member in members {
            let Some(ref binding) = member.binding else {
                return Err(Error::Validation(
                    "a member of a mesh shader output has no binding",
                ));
            };
            let type_id = self.get_handle_type_id(member.ty);
            let (stored_type_id, conversion) =
                self.mesh_output_conversion(ir_module, member.ty, binding)?;
            let decorations = self.map_binding(
                ir_module,
                crate::ShaderStage::Mesh,
                spirv::StorageClass::Output,
                member.ty,
                binding,
            )?;
            let (array_id, member_id) = if let BindingDecorations::BuiltIn(..) = decorations {
                let index = block_member_type_ids.len() as u32;
                block_member_type_ids.push(stored_type_id);
                self.write_binding_struct_member(block_type_id, index, decorations);
                (0, Some(self.get_index_constant(index)))
            } else {
                let name = member
                    .name
                    .as_deref()
                    .filter(|_| self.flags.contains(WriterFlags::LABEL_VARYINGS));
                let id = self.write_mesh_output_array(stored_type_id, length, name, varying_ids);
                self.write_binding(id, decorations);
                (id, None)
            };
            outputs.push(OutputMember {
                place: OutputPlace {
                    array_id,
                    member_id,
                    type_id: stored_type_id,
                },
                type_id,
                conversion,
            });
        }

        let mut point_size = None;
        if has_point_size {
            let index = block_member_type_ids.len() as u32;
            let type_id = self.get_f32_type_id();
            block_member_type_ids.push(type_id);
            self.write_binding_struct_member(
                block_type_id,
                index,
                BindingDecorations::BuiltIn(spirv::BuiltIn::PointSize, Default::default()),
            );
            point_size = Some(OutputPlace {
                array_id: 0,
                member_id: Some(self.get_index_constant(index)),
                type_id,
            });
        }

        if !block_member_type_ids.is_empty() {
            Instruction::type_struct(block_type_id, &block_member_type_ids)
                .to_words(&mut self.logical_layout.declarations);
            self.decorate(block_type_id, spirv::Decoration::Block, &[]);
            let block_id = self.write_mesh_output_array(
                block_type_id,
                length,
                Some(built_ins_name),
                varying_ids,
            );
            outputs
                .iter_mut()
                .map(|output| &mut output.place)
                .chain(&mut point_size)
                .filter(|place| place.member_id.is_some())
                .for_each(|place| place.array_id = block_id);
        }
        Ok((outputs, point_size))
    }

    /// Return the type that a member of type `ty` has in the output variable, and
    /// how to convert to it.
    fn mesh_output_conversion(
        &mut self,
        ir_module: &crate::Module,
        ty: Handle<crate::Type>,
        binding: &crate::Binding,
    ) -> Result<(Word, Conversion), Error> {
        let inner = &ir_module.types[ty].inner;
        if let crate::TypeInner::Array { base, size, .. } = *inner {
            let IndexableLength::Known(length) = size.resolve(ir_module.to_ctx())? else {
                return Err(Error::Validation(
                    "mesh shader outputs can't have a runtime-sized array",
                ));
            };
            let element_type_id = self.get_handle_type_id(base);
            let length_id = self.get_index_constant(length);
            let type_id = self.id_gen.next();
            Instruction::type_array(type_id, element_type_id, length_id)
                .to_words(&mut self.logical_layout.declarations);
            let conversion = Conversion::Array {
                element_type_id,
                length,
            };
            return Ok((type_id, conversion));
        }
        if self.needs_f16_polyfill(inner) {
            if let Some(f32_type) = F16IoPolyfill::create_polyfill_type(inner) {
                return Ok((self.get_localtype_id(f32_type), Conversion::F16ToF32));
            }
        }
        let is_position = matches!(
            *binding,
            crate::Binding::BuiltIn(crate::BuiltIn::Position { .. })
        );
        let conversion = if is_position && self.flags.contains(WriterFlags::ADJUST_COORDINATE_SPACE)
        {
            Conversion::FlipY
        } else {
            Conversion::None
        };
        Ok((self.get_handle_type_id(ty), conversion))
    }

    /// Store `value_id`, or an element of it, to the vertex or primitive
    /// `index_id`.
    fn write_mesh_output_store(
        &mut self,
        place: &OutputPlace,
        index_id: Word,
        value_id: Word,
        body: &mut Vec<Instruction>,
    ) {
        let pointer_type_id = self.get_pointer_type_id(place.type_id, spirv::StorageClass::Output);
        let pointer_id = self.id_gen.next();
        let mut access =
            Instruction::access_chain(pointer_type_id, pointer_id, place.array_id, &[index_id]);
        if let Some(member_id) = place.member_id {
            access.add_operand(member_id);
        }
        body.push(access);
        body.push(Instruction::store(pointer_id, value_id, None));
    }

    /// Store each member of `value_id` to the vertex or primitive `index_id`.
    fn write_mesh_output_members_store(
        &mut self,
        members: &[OutputMember],
        index_id: Word,
        value_id: Word,
        body: &mut Vec<Instruction>,
    ) {
        for (index, member) in members.iter().enumerate() {
            let extract = |writer: &mut Self, body: &mut Vec<_>, type_id, base_id, index| {
                let id = writer.id_gen.next();
                body.push(Instruction::composite_extract(
                    type_id,
                    id,
                    base_id,
                    &[index],
                ));
                id
            };
            let member_id = extract(self, body, member.type_id, value_id, index as u32);
            let stored_type_id = member.place.type_id;
            let stored_id = match member.conversion {
                Conversion::None => member_id,
                Conversion::FlipY => {
                    let float_type_id = self.get_f32_type_id();
                    let y_id = extract(self, body, float_type_id, member_id, 1);
                    let negated_id = self.id_gen.next();
                    body.push(Instruction::unary(
                        spirv::Op::FNegate,
                        float_type_id,
                        negated_id,
                        y_id,
                    ));
                    let id = self.id_gen.next();
                    body.push(Instruction::composite_insert(
                        stored_type_id,
                        id,
                        negated_id,
                        member_id,
                        &[1],
                    ));
                    id
                }
                Conversion::F16ToF32 => {
                    let id = self.id_gen.next();
                    F16IoPolyfill::emit_f16_to_f32_conversion(member_id, stored_type_id, id, body);
                    id
                }
                Conversion::Array {
                    element_type_id,
                    length,
                } => {
                    let element_ids = (0..length)
                        .map(|i| extract(self, body, element_type_id, member_id, i))
                        .collect::<Vec<_>>();
                    let id = self.id_gen.next();
                    body.push(Instruction::composite_construct(
                        stored_type_id,
                        id,
                        &element_ids,
                    ));
                    id
                }
            };
            self.write_mesh_output_store(&member.place, index_id, stored_id, body);
        }
    }

    pub(super) fn write_set_mesh_vertex(
        &mut self,
        outputs: Option<&MeshOutputs>,
        index_id: Word,
        value_id: Word,
        body: &mut Vec<Instruction>,
    ) -> Result<(), Error> {
        let outputs = outputs.ok_or(NO_OUTPUTS)?;
        self.write_mesh_output_members_store(&outputs.vertex, index_id, value_id, body);
        if let Some(ref place) = outputs.point_size {
            let one_id = self.get_constant_scalar(crate::Literal::F32(1.0));
            self.write_mesh_output_store(place, index_id, one_id, body);
        }
        Ok(())
    }

    pub(super) fn write_set_mesh_primitive(
        &mut self,
        outputs: Option<&MeshOutputs>,
        index_id: Word,
        value_id: Word,
        body: &mut Vec<Instruction>,
    ) -> Result<(), Error> {
        let members = outputs.ok_or(NO_OUTPUTS)?.primitive.as_ref();
        let members = members.ok_or(Error::Validation("the mesh shader has no primitive type"))?;
        self.write_mesh_output_members_store(members, index_id, value_id, body);
        Ok(())
    }

    pub(super) fn write_set_mesh_primitive_indices(
        &mut self,
        outputs: Option<&MeshOutputs>,
        index_id: Word,
        value_id: Word,
        body: &mut Vec<Instruction>,
    ) -> Result<(), Error> {
        let outputs = outputs.ok_or(NO_OUTPUTS)?;
        self.write_mesh_output_store(&outputs.indices, index_id, value_id, body);
        Ok(())
    }

    pub(super) fn write_set_mesh_outputs(
        &mut self,
        outputs: Option<&MeshOutputs>,
        vertex_count_id: Word,
        primitive_count_id: Word,
        body: &mut Vec<Instruction>,
    ) -> Result<(), Error> {
        outputs.ok_or(NO_OUTPUTS)?;
        body.push(Instruction::set_mesh_outputs(
            vertex_count_id,
            primitive_count_id,
        ));
        Ok(())
    }

    /// Return the instruction that ends a task shader.
    ///
    /// If the grid is above the limits, make it empty. There must be no branch,
    /// because all invocations have to run the instruction in uniform control flow.
    pub(super) fn write_emit_mesh_tasks(
        &mut self,
        payload_id: Option<Word>,
        mut group_count_ids: [Word; 3],
        body: &mut Vec<Instruction>,
    ) -> Result<Instruction, Error> {
        let payload_id = payload_id.ok_or(Error::Validation(
            "`emitMeshTasks` outside of a task shader entry point",
        ))?;
        if let Some(limits) = self.task_dispatch_limits {
            let u32_type_id = self.get_u32_type_id();
            let zero_id = self.get_index_constant(0);
            let exceeds_id = self.write_exceeds_task_limits(limits, group_count_ids, body);
            for count_id in &mut group_count_ids {
                let id = self.id_gen.next();
                body.push(Instruction::select(
                    u32_type_id,
                    id,
                    exceeds_id,
                    zero_id,
                    *count_id,
                ));
                *count_id = id;
            }
        }
        Ok(Instruction::emit_mesh_tasks(group_count_ids, payload_id))
    }

    /// Return a `bool` for whether a grid is above `limits`.
    fn write_exceeds_task_limits(
        &mut self,
        limits: crate::back::TaskDispatchLimits,
        group_count_ids: [Word; 3],
        body: &mut Vec<Instruction>,
    ) -> Word {
        let u32_type_id = self.get_u32_type_id();
        let bool_type_id = self.get_bool_type_id();
        let zero_id = self.get_index_constant(0);
        let max_per_dimension_id = self.get_index_constant(limits.max_mesh_workgroups_per_dim);
        let max_total_id = self.get_index_constant(limits.max_mesh_workgroups_total);
        // The low and high half of a product.
        let product_type_id = self.id_gen.next();
        Instruction::type_struct(product_type_id, &[u32_type_id, u32_type_id])
            .to_words(&mut self.logical_layout.declarations);

        // The first value of each pair must be at most the second.
        let mut comparisons = Vec::with_capacity(6);
        for count_id in group_count_ids {
            comparisons.push((count_id, max_per_dimension_id));
        }
        let [mut total_id, y_id, z_id] = group_count_ids;
        for count_id in [y_id, z_id] {
            let product_id = self.id_gen.next();
            body.push(Instruction::binary(
                spirv::Op::UMulExtended,
                product_type_id,
                product_id,
                total_id,
                count_id,
            ));
            let [low_id, high_id] = [0, 1].map(|index| {
                let id = self.id_gen.next();
                body.push(Instruction::composite_extract(
                    u32_type_id,
                    id,
                    product_id,
                    &[index],
                ));
                id
            });
            comparisons.push((high_id, zero_id));
            total_id = low_id;
        }
        comparisons.push((total_id, max_total_id));

        let mut exceeds_id = None;
        for (value_id, max_id) in comparisons {
            let above_id = self.id_gen.next();
            body.push(Instruction::binary(
                spirv::Op::UGreaterThan,
                bool_type_id,
                above_id,
                value_id,
                max_id,
            ));
            exceeds_id = Some(match exceeds_id {
                Some(other_id) => {
                    let id = self.id_gen.next();
                    body.push(Instruction::binary(
                        spirv::Op::LogicalOr,
                        bool_type_id,
                        id,
                        other_id,
                        above_id,
                    ));
                    id
                }
                None => above_id,
            });
        }
        exceeds_id.unwrap()
    }
}

const NO_OUTPUTS: Error =
    Error::Validation("mesh shader outputs are set outside of a mesh shader entry point");

#[cfg(all(test, feature = "wgsl-in"))]
mod tests {
    use alloc::{format, string::ToString};

    use super::*;

    /// I10, without the shared passes, which find such setters first.
    #[test]
    fn setters_outside_of_mesh_shaders() {
        for setter in [
            "setMeshOutputs(1, 1);",
            "setVertex(0, V());",
            "setPrimitive(0, P());",
            "setPrimitiveIndices(0, vec3(0));",
        ] {
            let source = format!(
                "enable wgpu_mesh_shader;
                struct V {{ @builtin(position) position: vec4<f32> }}
                struct P {{ @builtin(cull_primitive) cull: bool }}
                fn helper() {{ {setter} }}
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
                fn main() {{ helper(); }}"
            );
            let module = crate::front::wgsl::parse_str(&source).unwrap();
            let info = crate::valid::Validator::new(
                crate::valid::ValidationFlags::empty(),
                crate::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap();
            let options = crate::back::spv::Options {
                lang_version: (1, 4),
                ..Default::default()
            };
            let mut writer = Writer::new(&options).unwrap();
            writer.reset();
            let error = writer
                .write_logical_layout(&module, &info, None, &None)
                .unwrap_err();
            assert_eq!(error.to_string(), NO_OUTPUTS.to_string(), "{setter}");
        }
    }
}
