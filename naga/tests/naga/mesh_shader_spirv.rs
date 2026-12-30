//! The SPIR-V code of task and mesh shaders.

#![cfg(all(spv_out, feature = "wgsl-in"))]

use alloc::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

use naga::{
    back::{
        spv::{Options, WriterFlags, ZeroInitializeWorkgroupMemoryMode},
        MeshOutputOptions, TaskDispatchLimits,
    },
    valid::{Capabilities, ValidationFlags, Validator},
};
use rspirv::{
    dr::{Function, Instruction, Module, Operand},
    spirv::{BuiltIn, Capability, Decoration, Op, StorageClass, Word},
};

const LIMITS: TaskDispatchLimits = TaskDispatchLimits {
    max_mesh_workgroups_per_dim: 65535,
    max_mesh_workgroups_total: (1 << 20) - 1,
};

/// Every check is on, and the code has nothing that isn't about mesh shaders.
fn options() -> Options<'static> {
    Options {
        lang_version: (1, 4),
        flags: WriterFlags::ADJUST_COORDINATE_SPACE,
        force_loop_bounding: false,
        zero_initialize_workgroup_memory: ZeroInitializeWorkgroupMemoryMode::None,
        task_dispatch_limits: Some(LIMITS),
        ..Default::default()
    }
}

fn write(source: &str, options: &Options) -> Module {
    let module = naga::front::wgsl::Frontend::new_with_options(naga::front::wgsl::Options {
        parse_doc_comments: false,
        capabilities: Capabilities::all(),
    })
    .parse(source)
    .unwrap_or_else(|error| panic!("{}", error.emit_to_string(source)));
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .unwrap();
    let (module, info) = naga::back::pipeline_constants::process_overrides(
        &module,
        &info,
        None,
        &Default::default(),
    )
    .unwrap();
    let words = naga::back::spv::write_vec(Cow::Borrowed(&*module), &info, options, None).unwrap();
    rspirv::dr::load_words(words).unwrap()
}

fn id(operand: &Operand) -> Word {
    operand.id_ref_any().unwrap()
}

fn function<'a>(module: &'a Module, name: &str) -> &'a Function {
    let entry_point = module
        .entry_points
        .iter()
        .find(|entry_point| entry_point.operands[2] == Operand::LiteralString(name.into()))
        .unwrap();
    let id = id(&entry_point.operands[1]);
    let mut functions = module.functions.iter();
    functions
        .find(|function| function.def_id() == Some(id))
        .unwrap()
}

fn ops(module: &Module, name: &str) -> Vec<Op> {
    function(module, name)
        .all_inst_iter()
        .map(|instruction| instruction.class.opcode)
        .collect()
}

fn count(ops: &[Op], op: Op) -> usize {
    ops.iter().filter(|&&other| other == op).count()
}

/// All instructions with a result.
fn definitions(module: &Module) -> BTreeMap<Word, &Instruction> {
    module
        .all_inst_iter()
        .filter_map(|instruction| Some((instruction.result_id?, instruction)))
        .collect()
}

/// The variables in `class` that are decorated with a built-in.
fn built_in_variables(module: &Module, class: StorageClass) -> Vec<(Word, BuiltIn)> {
    let definitions = definitions(module);
    module
        .annotations
        .iter()
        .filter_map(|instruction| match *instruction.operands {
            [Operand::IdRef(id), Operand::Decoration(Decoration::BuiltIn), Operand::BuiltIn(built_in)]
                if definitions[&id].operands.first() == Some(&Operand::StorageClass(class)) =>
            {
                Some((id, built_in))
            }
            _ => None,
        })
        .collect()
}

const FLAGS_SOURCE: &str = "
    enable wgpu_mesh_shader;
    struct Payload { value: u32 }
    struct V { @builtin(position) position: vec4<f32> }
    struct P { @location(0) @interpolate(per_primitive) color: vec4<f32> }
    @group(0) @binding(0) var<uniform> grid: vec3<u32>;
    var<task_payload> payload: Payload;
    var<workgroup> shared_value: u32;
    @task @payload(payload) @workgroup_size(1)
    fn ts() {
        shared_value = 1;
        payload.value = 1;
        emitMeshTasks(grid.x, grid.y, grid.z);
    }
    @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(1)
    fn ms() {
        shared_value = 1;
        let i = grid.x;
        setMeshOutputs(grid.y, grid.z);
        setVertex(i, V());
        setPrimitiveIndices(i, grid);
        setPrimitive(i, P());
    }";

/// I06
#[test]
fn flags() {
    let write_ops = |task_dispatch_limits, mesh_output| {
        let options = Options {
            task_dispatch_limits,
            mesh_output,
            ..options()
        };
        let module = write(FLAGS_SOURCE, &options);
        (ops(&module, "ts"), ops(&module, "ms"))
    };
    let mesh_output = |checks, zero_init| MeshOutputOptions { checks, zero_init };
    let (task, mesh) = write_ops(Some(LIMITS), mesh_output(true, true));
    let (task_no_limits, mesh_no_limits) = write_ops(None, mesh_output(true, true));
    let (task_no_checks, mesh_no_checks) = write_ops(Some(LIMITS), mesh_output(false, true));
    let (task_no_zero, mesh_no_zero) = write_ops(Some(LIMITS), mesh_output(true, false));
    let (task_none, mesh_none) = write_ops(None, mesh_output(false, false));

    assert_eq!(mesh_no_limits, mesh);
    assert_eq!(task_no_checks, task);
    assert_eq!(task_no_zero, task);
    assert_eq!(task_none, task_no_limits);

    // The check comes right before the last instruction.
    assert_eq!(count(&task, Op::UMulExtended), 2);
    assert_eq!(count(&task, Op::Select), 3);
    let (user, check) = task[..task.len() - 2].split_at(task_no_limits.len() - 2);
    assert_eq!(user, &task_no_limits[..task_no_limits.len() - 2]);
    let check_ops = [
        Op::UMulExtended,
        Op::CompositeExtract,
        Op::UGreaterThan,
        Op::LogicalOr,
        Op::Select,
    ];
    assert!(check.iter().all(|op| check_ops.contains(op)), "{check:?}");

    // Three setters, the indices and both counts.
    assert_eq!(count(&mesh_no_zero, Op::BranchConditional), 3);
    assert_eq!(count(&mesh_no_zero, Op::ExtInst), 3);
    assert_eq!(count(&mesh_no_zero, Op::LoopMerge), 0);
    assert_eq!(count(&mesh_no_zero, Op::ControlBarrier), 0);
    // Zeroing limits the counts itself.
    assert_eq!(count(&mesh_no_checks, Op::ExtInst), 2);
    assert_eq!(count(&mesh_no_checks, Op::Select), 0);
    assert_eq!(count(&mesh_no_checks, Op::ControlBarrier), 1);
    assert_eq!(count(&mesh, Op::ControlBarrier), 1);
    assert_eq!(count(&mesh, Op::ExtInst), 3);

    let load = [Op::AccessChain, Op::Load];
    let store = [Op::AccessChain, Op::Store];
    let position = [
        Op::CompositeExtract,
        Op::CompositeExtract,
        Op::FNegate,
        Op::CompositeInsert,
    ];
    let color = [Op::CompositeExtract];
    let statements: Vec<Op> = [
        &[Op::Store][..],
        &load,
        &load,
        &load,
        &[Op::SetMeshOutputsEXT],
        &position,
        &store,
        &[Op::Load],
        &store,
        &color,
        &store,
        &[Op::Return, Op::FunctionEnd],
    ]
    .concat();
    let start = mesh_none.iter().position(|&op| op == Op::Store).unwrap();
    assert_eq!(mesh_none[start..], statements);
    assert_eq!(count(&mesh_none[..start], Op::BranchConditional), 0);
}

/// I09, and the payload, which is part of the workgroup's memory.
#[test]
fn workgroup_memory() {
    use ZeroInitializeWorkgroupMemoryMode as Mode;

    // The task shader doesn't use the payload, but the mesh shader can read it.
    let unused = FLAGS_SOURCE.replace("payload.value = 1;", "");
    for source in [FLAGS_SOURCE, &unused] {
        for mode in [Mode::None, Mode::Native, Mode::Polyfill] {
            let options = Options {
                zero_initialize_workgroup_memory: mode,
                ..options()
            };
            let module = write(source, &options);
            let definitions = definitions(&module);

            let variables = module
                .types_global_values
                .iter()
                .filter(|global| global.class.opcode == Op::Variable);
            for variable in variables {
                let is_workgroup =
                    variable.operands[0] == Operand::StorageClass(StorageClass::Workgroup);
                let has_initializer = variable.operands.len() > 1;
                assert_eq!(has_initializer, is_workgroup && mode == Mode::Native);
            }

            // The storage classes of all variables that a shader sets to zero as a whole
            let zeroed = |name| -> Vec<StorageClass> {
                function(&module, name)
                    .all_inst_iter()
                    .filter(|instruction| {
                        instruction.class.opcode == Op::Store
                            && definitions[&id(&instruction.operands[1])].class.opcode
                                == Op::ConstantNull
                    })
                    .filter_map(|store| {
                        let target = definitions[&id(&store.operands[0])];
                        match target.operands[0] {
                            Operand::StorageClass(class) if class != StorageClass::Function => {
                                Some(class)
                            }
                            _ => None,
                        }
                    })
                    .collect()
            };
            let (task, mesh) = match mode {
                Mode::None => (vec![], vec![]),
                Mode::Native => (vec![StorageClass::TaskPayloadWorkgroupEXT], vec![]),
                Mode::Polyfill => (
                    vec![
                        StorageClass::TaskPayloadWorkgroupEXT,
                        StorageClass::Workgroup,
                    ],
                    vec![StorageClass::Workgroup],
                ),
            };
            assert_eq!(zeroed("ts"), task, "{mode:?}");
            assert_eq!(zeroed("ms"), mesh, "{mode:?}");
            assert_eq!(count(&ops(&module, "ms"), Op::LoopMerge), 1, "{mode:?}");
        }
    }
}

/// The value of `id` if the uniform `grid` has these values.
fn evaluate(definitions: &BTreeMap<Word, &Instruction>, grid: [u32; 3], value: Word) -> Vec<u32> {
    let instruction = definitions[&value];
    let operand = |index: usize| {
        let id = id(&instruction.operands[index]);
        evaluate(definitions, grid, id)
    };
    let bool = |value| vec![u32::from(value)];
    match instruction.class.opcode {
        Op::Constant => match instruction.operands[0] {
            Operand::LiteralBit32(value) => vec![value],
            ref other => panic!("{other:?}"),
        },
        Op::Load => {
            let access = definitions[&id(&instruction.operands[0])];
            assert_eq!(access.class.opcode, Op::AccessChain);
            let component = access.operands.last().unwrap();
            vec![grid[evaluate(definitions, grid, id(component))[0] as usize]]
        }
        Op::UMulExtended => {
            let product = u64::from(operand(0)[0]) * u64::from(operand(1)[0]);
            vec![product as u32, (product >> 32) as u32]
        }
        Op::CompositeExtract => match instruction.operands[1] {
            Operand::LiteralBit32(index) => vec![operand(0)[index as usize]],
            ref other => panic!("{other:?}"),
        },
        Op::UGreaterThan => bool(operand(0)[0] > operand(1)[0]),
        Op::LogicalOr => bool(operand(0)[0] | operand(1)[0] != 0),
        Op::Select => operand(if operand(0)[0] != 0 { 1 } else { 2 }),
        other => panic!("{other:?}"),
    }
}

/// I13
#[test]
fn task_grid_limits() {
    let interesting = [
        0,
        1,
        2,
        3,
        15,
        16,
        1023,
        1024,
        2048,
        4096,
        65535,
        65536,
        65537,
        (1 << 20) - 1,
        1 << 20,
        1 << 31,
        u32::MAX,
    ];
    let small = TaskDispatchLimits {
        max_mesh_workgroups_per_dim: 1024,
        max_mesh_workgroups_total: 1024,
    };
    let largest = TaskDispatchLimits {
        max_mesh_workgroups_per_dim: u32::MAX,
        max_mesh_workgroups_total: u32::MAX,
    };
    for limits in [LIMITS, small, largest] {
        let options = Options {
            task_dispatch_limits: Some(limits),
            ..options()
        };
        let module = write(FLAGS_SOURCE, &options);
        let definitions = definitions(&module);
        let emit = function(&module, "ts")
            .all_inst_iter()
            .find(|instruction| instruction.class.opcode == Op::EmitMeshTasksEXT)
            .unwrap();

        let mut accepted = 0;
        let mut check = |grid: [u32; 3]| {
            let is_allowed = grid
                .iter()
                .all(|&count| count <= limits.max_mesh_workgroups_per_dim)
                && grid
                    .iter()
                    .map(|&count| u128::from(count))
                    .product::<u128>()
                    <= u128::from(limits.max_mesh_workgroups_total);
            let result =
                [0, 1, 2].map(|index| evaluate(&definitions, grid, id(&emit.operands[index]))[0]);
            if grid.contains(&0) {
                // The grid is empty either way.
                assert!(result == [0; 3] || result == grid, "{grid:?}");
            } else if is_allowed {
                assert_eq!(result, grid);
                accepted += 1;
            } else {
                assert_eq!(result, [0; 3], "{grid:?}");
            }
        };
        for x in interesting {
            for y in interesting {
                for z in interesting {
                    check([x, y, z]);
                }
            }
        }
        // The product is 2^32.
        check([2048, 2048, 1024]);
        assert!(accepted > 0);
    }
}

/// The value of each store to an output, by the location or built-in it's for.
fn output_stores(module: &Module, name: &str) -> BTreeMap<String, Vec<Word>> {
    let definitions = definitions(module);
    let mut names = BTreeMap::new();
    for annotation in &module.annotations {
        match *annotation.operands {
            [Operand::IdRef(id), Operand::Decoration(Decoration::Location), Operand::LiteralBit32(location)] =>
            {
                names.insert((id, None), format!("location {location}"));
            }
            [Operand::IdRef(id), Operand::LiteralBit32(member), Operand::Decoration(Decoration::BuiltIn), Operand::BuiltIn(built_in)] =>
            {
                names.insert((id, Some(member)), format!("{built_in:?}"));
            }
            _ => {}
        }
    }
    let mut stores = BTreeMap::<_, Vec<_>>::new();
    for instruction in function(module, name).all_inst_iter() {
        if instruction.class.opcode != Op::Store {
            continue;
        }
        let access = definitions[&id(&instruction.operands[0])];
        if access.class.opcode != Op::AccessChain {
            continue;
        }
        let variable = definitions[&id(&access.operands[0])];
        if variable.operands[0] != Operand::StorageClass(StorageClass::Output) {
            continue;
        }
        let key = if let Some(member) = access.operands.get(2) {
            let pointer = definitions[&variable.result_type.unwrap()];
            let array = definitions[&id(&pointer.operands[1])];
            let Operand::LiteralBit32(member) = definitions[&id(member)].operands[0] else {
                panic!("the member isn't a constant");
            };
            (id(&array.operands[0]), Some(member))
        } else {
            (variable.result_id.unwrap(), None)
        };
        if let Some(name) = names.get(&key) {
            let stores = stores.entry(name.clone()).or_default();
            stores.push(id(&instruction.operands[1]));
        }
    }
    stores
}

const CONVERSIONS_SOURCE: &str = "
    enable wgpu_mesh_shader;
    enable f16;
    struct V {
        @location(0) half: f16,
        @builtin(position) position: vec4<f32>,
        @location(1) @interpolate(flat) id: u32,
    }
    struct P { @location(2) @interpolate(per_primitive) halves: vec3<f16> }
    @mesh(points) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
    fn ms() {
        setMeshOutputs(3, 1);
        setVertex(0, V(1h, vec4(1.0), 2));
        setPrimitiveIndices(0, 0);
        setPrimitive(0, P(vec3(1h)));
    }";

/// S23, `ADJUST_COORDINATE_SPACE` and the point size. Zeroing has to convert the values as well.
#[test]
fn conversions() {
    for (native_f16, flip) in [(false, false), (false, true), (true, false), (true, true)] {
        let options = Options {
            use_storage_input_output_16: native_f16,
            flags: if flip {
                WriterFlags::ADJUST_COORDINATE_SPACE
            } else {
                WriterFlags::empty()
            },
            ..options()
        };
        let module = write(CONVERSIONS_SOURCE, &options);
        let definitions = definitions(&module);
        let has_capability = module.capabilities.iter().any(|instruction| {
            instruction.operands[0] == Operand::Capability(Capability::StorageInputOutput16)
        });
        assert_eq!(has_capability, native_f16);

        let stores = output_stores(&module, "ms");
        let names: Vec<_> = stores.keys().map(String::as_str).collect();
        let expected = [
            "PointSize",
            "Position",
            "location 0",
            "location 1",
            "location 2",
        ];
        assert_eq!(names, expected);
        for (name, values) in stores {
            // The zeroing and the setter
            assert_eq!(values.len(), 2, "{name}");
            for value in values {
                let value = definitions[&value];
                let op = value.class.opcode;
                match &*name {
                    "PointSize" => {
                        assert_eq!(op, Op::Constant);
                        assert_eq!(value.operands, [Operand::LiteralBit32(1f32.to_bits())]);
                    }
                    "Position" => {
                        assert_eq!(op == Op::CompositeInsert, flip);
                        if flip {
                            let y = definitions[&id(&value.operands[0])];
                            assert_eq!(y.class.opcode, Op::FNegate);
                            assert_eq!(value.operands[2], Operand::LiteralBit32(1));
                        }
                    }
                    "location 0" | "location 2" => {
                        let mut ty = definitions[&value.result_type.unwrap()];
                        if ty.class.opcode == Op::TypeVector {
                            ty = definitions[&id(&ty.operands[0])];
                        }
                        let width = if native_f16 { 16 } else { 32 };
                        assert_eq!(ty.operands[0], Operand::LiteralBit32(width));
                        assert_eq!(op == Op::FConvert, !native_f16);
                    }
                    _ => assert_eq!(op, Op::CompositeExtract),
                }
            }
        }
    }
}

/// R03. The checks, the zeroing of outputs and of workgroup variables all need inputs.
#[test]
fn inputs_are_declared_once() {
    let directory = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/in/wgsl");
    let options = Options {
        zero_initialize_workgroup_memory: ZeroInitializeWorkgroupMemoryMode::Polyfill,
        ..options()
    };
    let mut shared_indices = 0;
    for entry in std::fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if !name.starts_with("mesh-") || !name.ends_with(".wgsl") {
            continue;
        }
        let module = write(&std::fs::read_to_string(&path).unwrap(), &options);
        let built_ins: BTreeMap<_, _> = built_in_variables(&module, StorageClass::Input)
            .into_iter()
            .collect();
        for entry_point in &module.entry_points {
            let mut seen = BTreeSet::new();
            for variable in &entry_point.operands[3..] {
                if let Some(&built_in) = built_ins.get(&id(variable)) {
                    let is_new = seen.insert(built_in as u32);
                    assert!(is_new, "{name}: {:?} {built_in:?}", entry_point.operands[2]);
                }
            }
            shared_indices += usize::from(seen.contains(&(BuiltIn::LocalInvocationIndex as u32)));
        }
    }
    assert!(shared_indices > 0);
}
