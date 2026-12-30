//! Tests for task and mesh shaders, with modules built by hand.

#![cfg(feature = "wgsl-in")]

use alloc::borrow::Cow;

use hashbrown::HashMap;
use naga::{
    back::pipeline_constants::{process_overrides, PipelineConstantError},
    compact::{compact, KeepUnused},
    valid::{
        Capabilities, EntryPointError, FunctionError, MeshStatementError, ModuleInfo,
        ValidationError, ValidationFlags, Validator, VaryingError,
    },
    Expression, Function, Handle, Literal, Module, ShaderStage, Span, Statement, Type, TypeInner,
};

const SOURCE: &str = "
    enable wgpu_mesh_shader;

    struct Unused { x: vec4<i32> }
    struct Payload { count: u32 }
    struct V {
        @builtin(position) position: vec4<f32>,
        @location(0) color: vec4<f32>,
    }
    struct P {
        @builtin(cull_primitive) cull: bool,
        @location(1) @interpolate(per_primitive) tint: vec4<f32>,
        @location(2) @interpolate(per_primitive) id: u32,
    }

    alias Two = vec2<u32>;
    alias Three = vec3<u32>;

    override count: i32 = 0;

    var<task_payload> unused_payload: vec4<u32>;
    var<task_payload> payload: Payload;

    fn unused_helper() -> u32 { return unused_payload.x; }
    fn helper() {}
";

fn ty(module: &Module, name: &str) -> Handle<Type> {
    let (handle, _) = module
        .types
        .iter()
        .find(|&(_, ty)| ty.name.as_deref() == Some(name))
        .unwrap();
    handle
}

fn vector(module: &Module, size: naga::VectorSize) -> Handle<Type> {
    let scalar = naga::Scalar::U32;
    let (handle, _) = module
        .types
        .iter()
        .find(|&(_, ty)| ty.inner == TypeInner::Vector { size, scalar })
        .unwrap();
    handle
}

fn vec3u(module: &Module) -> Handle<Type> {
    vector(module, naga::VectorSize::Tri)
}

fn append(function: &mut Function, expression: Expression) -> Handle<Expression> {
    function.expressions.append(expression, Span::UNDEFINED)
}

fn push(function: &mut Function, statement: Statement) {
    function.body.push(statement, Span::UNDEFINED);
}

/// One of each statement, with operands that `function` doesn't have to emit.
fn statements(module: &Module, function: &mut Function) -> [Statement; 5] {
    let index = append(function, Expression::Literal(Literal::U32(0)));
    let count = append(function, Expression::Literal(Literal::U32(3)));
    let vertex = append(function, Expression::ZeroValue(ty(module, "V")));
    let primitive = append(function, Expression::ZeroValue(ty(module, "P")));
    let indices = append(function, Expression::ZeroValue(vec3u(module)));
    [
        Statement::EmitMeshTasks {
            group_count: [count, count, index],
        },
        Statement::SetMeshOutputs {
            vertex_count: count,
            primitive_count: index,
        },
        Statement::SetMeshVertex {
            index,
            value: vertex,
        },
        Statement::SetMeshPrimitive {
            index,
            value: primitive,
        },
        Statement::SetMeshPrimitiveIndices {
            index,
            value: indices,
        },
    ]
}

fn entry_point(module: &Module, stage: ShaderStage, function: Function) -> naga::EntryPoint {
    let payload = module
        .global_variables
        .iter()
        .find(|&(_, var)| var.name.as_deref() == Some("payload"))
        .map(|(handle, _)| handle);
    naga::EntryPoint {
        name: "main".into(),
        stage,
        early_depth_test: None,
        workgroup_size: [1; 3],
        workgroup_size_overrides: None,
        function,
        mesh_info: (stage == ShaderStage::Mesh).then(|| naga::MeshStageInfo {
            topology: naga::MeshOutputTopology::Triangles,
            max_vertices: 3,
            max_vertices_override: None,
            max_primitives: 1,
            max_primitives_override: None,
            vertex_output_type: ty(module, "V"),
            primitive_output_type: Some(ty(module, "P")),
        }),
        task_payload: (stage != ShaderStage::Compute).then_some(payload).flatten(),
        incoming_ray_payload: None,
    }
}

/// A module with an entry point for `stage`, which has all of its statements.
fn module(stage: ShaderStage) -> Module {
    let mut module = naga::front::wgsl::parse_str(SOURCE).unwrap();
    let mut function = Function::default();
    let [emit_mesh_tasks, setters @ ..] = statements(&module, &mut function);
    match stage {
        ShaderStage::Task => push(&mut function, emit_mesh_tasks),
        ShaderStage::Mesh => {
            for setter in setters {
                push(&mut function, setter);
            }
        }
        _ => {}
    }
    let entry_point = entry_point(&module, stage, function);
    module.entry_points.push(entry_point);
    module
}

#[allow(clippy::result_large_err)]
fn validate(module: &Module) -> Result<ModuleInfo, ValidationError> {
    Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(module)
        .map_err(|error| error.into_inner())
}

/// Validate `module`, which must fail in the only entry point's function.
fn function_error(module: &Module) -> FunctionError {
    match validate(module) {
        Err(ValidationError::EntryPoint {
            source: EntryPointError::Function(error),
            ..
        }) => error,
        result => panic!("{result:?}"),
    }
}

#[test]
fn valid_modules() {
    for stage in [ShaderStage::Task, ShaderStage::Mesh] {
        validate(&module(stage)).unwrap();
    }

    let mut module = module(ShaderStage::Mesh);
    module.entry_points[0]
        .mesh_info
        .as_mut()
        .unwrap()
        .primitive_output_type = None;
    let error = function_error(&module);
    assert!(
        matches!(
            error,
            FunctionError::MeshStatement(MeshStatementError::NoPrimitiveType { .. })
        ),
        "{error:?}"
    );

    let body = &mut module.entry_points[0].function.body;
    assert!(matches!(body[2], Statement::SetMeshPrimitive { .. }));
    body.cull(2..3);
    validate(&module).unwrap();
}

#[test]
fn overridden_maximums() {
    let count = String::from("count");
    for primitives in [false, true] {
        let mut module = module(ShaderStage::Mesh);
        let (r#override, _) = module.overrides.iter().next().unwrap();
        let expression = module
            .global_expressions
            .append(Expression::Override(r#override), Span::UNDEFINED);
        let mesh_info = module.entry_points[0].mesh_info.as_mut().unwrap();
        if primitives {
            mesh_info.max_primitives = 0;
            mesh_info.max_primitives_override = Some(expression);
        } else {
            mesh_info.max_vertices = 0;
            mesh_info.max_vertices_override = Some(expression);
        }
        let info = validate(&module).unwrap();

        for value in [1, 256] {
            let constants = HashMap::from([(count.clone(), f64::from(value))]);
            let (resolved, _) = process_overrides(&module, &info, None, &constants).unwrap();
            let mesh_info = resolved.entry_points[0].mesh_info.as_ref().unwrap();
            assert_eq!(mesh_info.max_vertices_override, None);
            assert_eq!(mesh_info.max_primitives_override, None);
            let expected = if primitives { (3, value) } else { (value, 1) };
            assert_eq!((mesh_info.max_vertices, mesh_info.max_primitives), expected);
        }

        // The initializer of `count` is 0.
        for constants in [
            HashMap::new(),
            HashMap::from([(count.clone(), 0.0)]),
            HashMap::from([(count.clone(), -1.0)]),
        ] {
            let error = process_overrides(&module, &info, None, &constants).unwrap_err();
            assert!(
                matches!(error, PipelineConstantError::NegativeMeshOutputMax),
                "{error:?}"
            );
        }
    }
}

#[test]
fn compaction() {
    for stage in [ShaderStage::Task, ShaderStage::Mesh] {
        let mut module = module(stage);
        // Unused expressions, so that the handles of the operands change.
        let mut function = Function::default();
        for _ in 0..3 {
            append(&mut function, Expression::Literal(Literal::I32(7)));
        }
        let [emit_mesh_tasks, setters @ ..] = statements(&module, &mut function);
        if stage == ShaderStage::Task {
            push(&mut function, emit_mesh_tasks);
        } else {
            for setter in setters {
                push(&mut function, setter);
            }
        }
        module.entry_points[0].function = function;

        compact(&mut module, KeepUnused::No);
        validate(&module).unwrap();

        assert!(module.functions.is_empty());
        assert_eq!(module.global_variables.len(), 1);
        assert!(!module
            .types
            .iter()
            .any(|(_, ty)| ty.name.as_deref() == Some("Unused")));

        let entry_point = &module.entry_points[0];
        let expressions = &entry_point.function.expressions;
        let literal = |handle: Handle<Expression>| match expressions[handle] {
            Expression::Literal(Literal::U32(value)) => value,
            ref other => panic!("{other:?}"),
        };
        let zero = |handle: Handle<Expression>| match expressions[handle] {
            Expression::ZeroValue(ty) => ty,
            ref other => panic!("{other:?}"),
        };
        let payload = entry_point.task_payload.unwrap();
        assert_eq!(
            module.global_variables[payload].name.as_deref(),
            Some("payload")
        );
        let statements: Vec<_> = entry_point.function.body.iter().collect();
        match *statements.as_slice() {
            [&Statement::EmitMeshTasks { group_count }] => {
                assert_eq!(stage, ShaderStage::Task);
                assert_eq!(expressions.len(), 2);
                assert_eq!(group_count.map(literal), [3, 3, 0]);
            }
            [&Statement::SetMeshOutputs {
                vertex_count,
                primitive_count,
            }, &Statement::SetMeshVertex {
                index: vertex_index,
                value: vertex,
            }, &Statement::SetMeshPrimitive {
                index: primitive_index,
                value: primitive,
            }, &Statement::SetMeshPrimitiveIndices {
                index: indices_index,
                value: indices,
            }] => {
                assert_eq!(stage, ShaderStage::Mesh);
                assert_eq!(expressions.len(), 5);
                assert_eq!([vertex_count, primitive_count].map(literal), [3, 0]);
                assert_eq!(
                    [vertex_index, primitive_index, indices_index].map(literal),
                    [0; 3]
                );
                let mesh_info = entry_point.mesh_info.as_ref().unwrap();
                assert_eq!(mesh_info.vertex_output_type, ty(&module, "V"));
                assert_eq!(mesh_info.primitive_output_type, Some(ty(&module, "P")));
                assert_eq!(zero(vertex), ty(&module, "V"));
                assert_eq!(zero(primitive), ty(&module, "P"));
                assert_eq!(zero(indices), vec3u(&module));
            }
            ref other => panic!("{other:?}"),
        }
    }
}

#[test]
fn compaction_keeps_what_only_mesh_info_uses() {
    let mut module = module(ShaderStage::Mesh);
    let (r#override, _) = module.overrides.iter().next().unwrap();
    module
        .global_expressions
        .append(Expression::Literal(Literal::I32(7)), Span::UNDEFINED);
    let expression = module
        .global_expressions
        .append(Expression::Override(r#override), Span::UNDEFINED);
    module.entry_points[0].function.body.cull(1..);
    let mesh_info = module.entry_points[0].mesh_info.as_mut().unwrap();
    mesh_info.max_vertices = 0;
    mesh_info.max_vertices_override = Some(expression);
    mesh_info.max_primitives = 0;
    mesh_info.max_primitives_override = Some(expression);

    compact(&mut module, KeepUnused::No);
    validate(&module).unwrap();

    let mesh_info = module.entry_points[0].mesh_info.as_ref().unwrap();
    assert_eq!(mesh_info.vertex_output_type, ty(&module, "V"));
    assert_eq!(mesh_info.primitive_output_type, Some(ty(&module, "P")));
    for expression in [
        mesh_info.max_vertices_override,
        mesh_info.max_primitives_override,
    ] {
        assert!(matches!(
            module.global_expressions[expression.unwrap()],
            Expression::Override(_)
        ));
    }
    // The shared pass needs these types.
    vec3u(&module);
    vector(&module, naga::VectorSize::Bi);
    assert!(module
        .types
        .iter()
        .any(|(_, ty)| ty.inner == TypeInner::Scalar(naga::Scalar::U32)));
}

#[test]
fn missing_capability() {
    let source = "struct V { x: u32 } struct P { x: u32 } alias Three = vec3<u32>;";
    for i in 0..5 {
        let mut module = naga::front::wgsl::parse_str(source).unwrap();
        let mut function = Function::default();
        let statement = statements(&module, &mut function)[i].clone();
        push(&mut function, statement);
        module.functions.append(function, Span::UNDEFINED);
        let error = Validator::new(ValidationFlags::all(), !Capabilities::MESH_SHADER)
            .validate(&module)
            .unwrap_err()
            .into_inner();
        assert!(
            matches!(
                error,
                ValidationError::Function {
                    source: FunctionError::MissingCapability(Capabilities::MESH_SHADER),
                    ..
                }
            ),
            "{error:?}"
        );
    }
}

#[test]
fn statements_in_wrong_stages() {
    for stage in [ShaderStage::Compute, ShaderStage::Task, ShaderStage::Mesh] {
        for i in 0..5 {
            for in_helper in [false, true] {
                let mut module = naga::front::wgsl::parse_str(SOURCE).unwrap();
                let mut function = Function::default();
                let mut statement = statements(&module, &mut function)[i].clone();
                if in_helper {
                    push(&mut function, statement);
                    statement = Statement::Call {
                        function: module.functions.append(function, Span::UNDEFINED),
                        arguments: Vec::new(),
                        result: None,
                    };
                    function = Function::default();
                }

                // What the stage needs besides `statement`.
                let [emit, set, ..] = statements(&module, &mut function);
                if stage == ShaderStage::Mesh && (i != 1 || in_helper) {
                    push(&mut function, set);
                }
                push(&mut function, statement);
                if stage == ShaderStage::Task && (i != 0 || in_helper) {
                    push(&mut function, emit);
                }
                let entry_point = entry_point(&module, stage, function);
                module.entry_points.push(entry_point);

                let result = validate(&module);
                let expected = if i == 0 {
                    ShaderStage::Task
                } else {
                    ShaderStage::Mesh
                };
                if i < 2 && in_helper {
                    assert!(
                        matches!(
                            result,
                            Err(ValidationError::Function {
                                source: FunctionError::MeshStatement(
                                    MeshStatementError::NotInEntryPoint(_)
                                ),
                                ..
                            })
                        ),
                        "{result:?}"
                    );
                } else if stage == expected {
                    result.unwrap();
                } else {
                    let error = function_error(&module);
                    let FunctionError::MeshStatement(MeshStatementError::WrongStage {
                        call,
                        required,
                        stage: found,
                    }) = error
                    else {
                        panic!("{error:?}");
                    };
                    assert_eq!((required, found), (expected, stage));
                    assert_eq!(call.callee.is_some(), in_helper);
                }
            }
        }
    }
}

#[test]
fn wrong_operand_types() {
    let with_statement =
        |stage, statement: &dyn Fn(&Module, &mut Function, Handle<Expression>) -> Statement| {
            let mut module = module(stage);
            let mut function = Function::default();
            let good = append(&mut function, Expression::Literal(Literal::U32(0)));
            let statement = statement(&module, &mut function, good);
            push(&mut function, statement);
            module.entry_points[0].function = function;
            function_error(&module)
        };

    for bad in [
        Literal::I32(0),
        Literal::F32(0.0),
        Literal::Bool(false),
        Literal::U64(0),
    ] {
        for i in 0..3 {
            let error = with_statement(ShaderStage::Task, &|_, function, good| {
                let mut group_count = [good; 3];
                group_count[i] = append(function, Expression::Literal(bad));
                Statement::EmitMeshTasks { group_count }
            });
            assert!(matches!(error, FunctionError::InvalidMeshCountOrIndex(_)));
        }
        for i in 0..5 {
            let error = with_statement(ShaderStage::Mesh, &|module, function, good| {
                let bad = append(function, Expression::Literal(bad));
                let vertex = append(function, Expression::ZeroValue(ty(module, "V")));
                let indices = append(function, Expression::ZeroValue(vec3u(module)));
                match i {
                    0 => Statement::SetMeshOutputs {
                        vertex_count: bad,
                        primitive_count: good,
                    },
                    1 => Statement::SetMeshOutputs {
                        vertex_count: good,
                        primitive_count: bad,
                    },
                    2 => Statement::SetMeshVertex {
                        index: bad,
                        value: vertex,
                    },
                    3 => Statement::SetMeshPrimitive {
                        index: bad,
                        value: vertex,
                    },
                    _ => Statement::SetMeshPrimitiveIndices {
                        index: bad,
                        value: indices,
                    },
                }
            });
            assert!(matches!(error, FunctionError::InvalidMeshCountOrIndex(_)));
        }
    }

    for primitive in [false, true] {
        let error = with_statement(ShaderStage::Mesh, &|_, _, good| {
            if primitive {
                Statement::SetMeshPrimitive {
                    index: good,
                    value: good,
                }
            } else {
                Statement::SetMeshVertex {
                    index: good,
                    value: good,
                }
            }
        });
        assert!(matches!(
            error,
            FunctionError::MeshStatement(MeshStatementError::ValueNotStruct { .. })
        ));
    }

    let error = with_statement(ShaderStage::Mesh, &|module, function, good| {
        Statement::SetMeshPrimitiveIndices {
            index: good,
            value: append(function, Expression::ZeroValue(ty(module, "V"))),
        }
    });
    assert!(matches!(
        error,
        FunctionError::InvalidMeshPrimitiveIndices(_)
    ));
}

/// Operands must be evaluated before the statement.
#[test]
fn operand_not_emitted() {
    let mut module = module(ShaderStage::Task);
    let mut function = Function::default();
    let one = append(&mut function, Expression::Literal(Literal::U32(1)));
    let sum = append(
        &mut function,
        Expression::Binary {
            op: naga::BinaryOperator::Add,
            left: one,
            right: one,
        },
    );
    push(
        &mut function,
        Statement::EmitMeshTasks {
            group_count: [one, one, sum],
        },
    );
    module.entry_points[0].function = function;
    let error = function_error(&module);
    assert!(
        matches!(error, FunctionError::Expression { .. }),
        "{error:?}"
    );
}

#[test]
fn bad_handles() {
    let mut other = Function::default();
    let mut bad = append(&mut other, Expression::Literal(Literal::U32(0)));
    for _ in 0..100 {
        bad = append(&mut other, Expression::Literal(Literal::U32(0)));
    }
    let bad_type = {
        let mut types = naga::UniqueArena::new();
        let mut handle = None;
        for i in 0..100 {
            handle = Some(types.insert(
                Type {
                    name: Some(format!("T{i}")),
                    inner: TypeInner::Scalar(naga::Scalar::U32),
                },
                Span::UNDEFINED,
            ));
        }
        handle.unwrap()
    };

    let mut modules = Vec::new();
    for i in 0..10 {
        let mut module = module(if i < 3 {
            ShaderStage::Task
        } else {
            ShaderStage::Mesh
        });
        let mut function = Function::default();
        let good = append(&mut function, Expression::Literal(Literal::U32(0)));
        let mut operands = [good; 3];
        operands[if i < 3 { i } else { (i - 3) % 2 }] = bad;
        let [index, value, _] = operands;
        let statement = match i {
            0..3 => Statement::EmitMeshTasks {
                group_count: operands,
            },
            3 | 4 => Statement::SetMeshOutputs {
                vertex_count: index,
                primitive_count: value,
            },
            5 | 6 => Statement::SetMeshVertex { index, value },
            7 | 8 => Statement::SetMeshPrimitive { index, value },
            _ => Statement::SetMeshPrimitiveIndices { index, value },
        };
        push(&mut function, statement);
        module.entry_points[0].function = function;
        modules.push(module);
    }
    for i in 0..4 {
        let mut module = module(ShaderStage::Mesh);
        let mesh_info = module.entry_points[0].mesh_info.as_mut().unwrap();
        match i {
            0 => mesh_info.vertex_output_type = bad_type,
            1 => mesh_info.primitive_output_type = Some(bad_type),
            2 => mesh_info.max_vertices_override = Some(bad),
            _ => mesh_info.max_primitives_override = Some(bad),
        }
        modules.push(module);
    }

    for module in modules {
        let result = validate(&module);
        assert!(
            matches!(result, Err(ValidationError::InvalidHandle(_))),
            "{result:?}"
        );
    }
}

#[test]
fn invalid_interfaces() {
    let entry_point_error = |module: &Module| match validate(module) {
        Err(ValidationError::EntryPoint { source, .. }) => source,
        result => panic!("{result:?}"),
    };

    // Neither stage has a result.
    for stage in [ShaderStage::Task, ShaderStage::Mesh] {
        let mut module = module(stage);
        module.entry_points[0].function.result = Some(naga::FunctionResult {
            ty: vec3u(&module),
            binding: Some(naga::Binding::Location {
                location: 0,
                interpolation: Some(naga::Interpolation::Flat),
                sampling: None,
                blend_src: None,
            }),
        });
        let error = entry_point_error(&module);
        assert!(
            matches!(
                error,
                EntryPointError::UnexpectedTaskShaderEntryResult
                    | EntryPointError::UnexpectedMeshShaderEntryResult
            ),
            "{error:?}"
        );
    }

    // The members of `P` belong to a primitive, and those of `V` don't.
    for (vertex, primitive) in [("P", "P"), ("V", "V")] {
        let mut module = module(ShaderStage::Mesh);
        let mesh_info = naga::MeshStageInfo {
            vertex_output_type: ty(&module, vertex),
            primitive_output_type: Some(ty(&module, primitive)),
            ..module.entry_points[0].mesh_info.clone().unwrap()
        };
        module.entry_points[0].mesh_info = Some(mesh_info);
        let error = entry_point_error(&module);
        assert!(matches!(error, EntryPointError::Result(_)), "{error:?}");
    }

    let mut module = module(ShaderStage::Mesh);
    let u32_type = vec3u(&module);
    module.entry_points[0]
        .mesh_info
        .as_mut()
        .unwrap()
        .vertex_output_type = u32_type;
    let error = entry_point_error(&module);
    assert!(
        matches!(
            error,
            EntryPointError::InvalidMeshOutputType {
                output: "vertex",
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn per_primitive_vertex_output() {
    let module = naga::front::wgsl::parse_str(
        "enable wgpu_mesh_shader;
        struct Out {
            @builtin(position) position: vec4<f32>,
            @location(0) @interpolate(per_primitive) color: vec4<f32>,
        }
        @vertex fn main() -> Out { return Out(); }",
    )
    .unwrap();
    let result = validate(&module);
    assert!(
        matches!(
            result,
            Err(ValidationError::EntryPoint {
                source: EntryPointError::Result(VaryingError::InvalidPerPrimitive),
                ..
            })
        ),
        "{result:?}"
    );
}

type BackendResults = Vec<(&'static str, Result<String, String>)>;

#[cfg(spv_out)]
fn spv_options() -> naga::back::spv::Options<'static> {
    naga::back::spv::Options {
        // `SPV_EXT_mesh_shader` needs it.
        lang_version: (1, 4),
        ..Default::default()
    }
}

/// Write `module` with every backend but WGSL, which supports the statements.
fn write(module: &Module, stage: ShaderStage) -> BackendResults {
    write_with_info(module, &validate(module).unwrap(), stage)
}

fn write_with_info(module: &Module, info: &ModuleInfo, stage: ShaderStage) -> BackendResults {
    #[allow(unused_mut)]
    let mut results = BackendResults::new();

    #[cfg(spv_out)]
    results.push((
        "spv",
        naga::back::spv::write_vec(Cow::Borrowed(module), info, &spv_options(), None)
            .map(|words| {
                use rspirv::binary::Disassemble as _;
                rspirv::dr::load_words(words).unwrap().disassemble()
            })
            .map_err(|error| error.to_string()),
    ));

    #[cfg(hlsl_out)]
    {
        let options = naga::back::hlsl::Options {
            shader_model: naga::back::hlsl::ShaderModel::V6_5,
            ..Default::default()
        };
        let pipeline_options = Default::default();
        let mut output = String::new();
        let result = naga::back::hlsl::Writer::new(&mut output, &options, &pipeline_options)
            .write(Cow::Borrowed(module), info, None)
            .map(|_| ());
        results.push((
            "hlsl",
            result.map(|()| output).map_err(|error| error.to_string()),
        ));
    }

    #[cfg(msl_out)]
    results.push((
        "msl",
        naga::back::msl::write_string(
            Cow::Borrowed(module),
            info,
            &naga::back::msl::Options {
                lang_version: (3, 0),
                ..Default::default()
            },
            &Default::default(),
        )
        .map(|(output, _)| output)
        .map_err(|error| error.to_string()),
    ));

    #[cfg(glsl_out)]
    {
        let options = naga::back::glsl::Options {
            version: naga::back::glsl::Version::Desktop(450),
            ..Default::default()
        };
        let pipeline_options = naga::back::glsl::PipelineOptions {
            shader_stage: stage,
            entry_point: "main".into(),
            multiview: None,
        };
        let mut output = String::new();
        let result = naga::back::glsl::Writer::new(
            &mut output,
            &options,
            &pipeline_options,
            Default::default(),
        )
        .write(Cow::Borrowed(module), info)
        .map(|_| ());
        results.push((
            "glsl",
            result.map(|()| output).map_err(|error| error.to_string()),
        ));
    }

    results
}

#[test]
fn backends_write_task_and_mesh_shaders() {
    for (stage, spirv, hlsl, msl) in [
        (
            ShaderStage::Task,
            "OpEmitMeshTasksEXT",
            "DispatchMesh(",
            ".set_threadgroups_per_grid(",
        ),
        (
            ShaderStage::Mesh,
            "OpSetMeshOutputsEXT",
            "SetMeshOutputCounts(",
            ".set_primitive_count(",
        ),
    ] {
        for (backend, result) in write(&module(stage), stage) {
            match backend {
                "spv" => assert!(result.unwrap().contains(spirv)),
                "hlsl" => assert!(result.unwrap().contains(hlsl)),
                "msl" => assert!(result.unwrap().contains(msl)),
                _ => assert!(result.is_err(), "{backend}: {result:?}"),
            }
        }
    }
}

/// A module whose entry point for `stage` calls a function with one of the setters if `is_used`.
fn module_with_setter(setter: usize, stage: ShaderStage, is_used: bool) -> Module {
    let mut module = naga::front::wgsl::parse_str(SOURCE).unwrap();
    let mut helper = Function::default();
    let statement = statements(&module, &mut helper)[setter].clone();
    push(&mut helper, statement);
    let helper = module.functions.append(helper, Span::UNDEFINED);

    let mut function = Function::default();
    if stage == ShaderStage::Mesh {
        let set_outputs = statements(&module, &mut function)[1].clone();
        push(&mut function, set_outputs);
    }
    if is_used {
        push(
            &mut function,
            Statement::Call {
                function: helper,
                arguments: Vec::new(),
                result: None,
            },
        );
    }
    let entry_point = entry_point(&module, stage, function);
    module.entry_points.push(entry_point);
    module
}

#[test]
fn backends_drop_unused_functions_with_setters() {
    for setter in 2..5 {
        let module = module_with_setter(setter, ShaderStage::Compute, false);
        for (backend, result) in write(&module, ShaderStage::Compute) {
            assert!(result.is_ok(), "{backend}: {result:?}");
        }
    }
}

/// I10. Without `ValidationFlags::BLOCKS`, the module info doesn't say which functions have setters,
/// so the backends don't inline them.
#[test]
fn backends_reject_setters_in_functions() {
    for setter in 2..5 {
        for (stage, is_used) in [(ShaderStage::Compute, false), (ShaderStage::Mesh, true)] {
            let module = module_with_setter(setter, stage, is_used);
            let info = Validator::new(!ValidationFlags::BLOCKS, Capabilities::all())
                .validate(&module)
                .unwrap();
            for (backend, result) in write_with_info(&module, &info, stage) {
                let error = result.unwrap_err();
                assert!(
                    error.contains("isn't a mesh shader entry point"),
                    "{backend}: {error}"
                );
            }
        }
    }
}

#[cfg(dot_out)]
#[test]
fn dot_writes_mesh_statements() {
    let mut output = String::new();
    for stage in [ShaderStage::Task, ShaderStage::Mesh] {
        let module = module(stage);
        let info = validate(&module).unwrap();
        output += &naga::back::dot::write(&module, Some(&info), Default::default()).unwrap();
    }
    for name in [
        "EmitMeshTasks",
        "SetMeshOutputs",
        "SetMeshVertex",
        "SetMeshPrimitive",
        "SetMeshPrimitiveIndices",
    ] {
        assert!(output.contains(name), "{name}");
    }
}

const PER_PRIMITIVE_INPUTS: &str = "
    enable wgpu_mesh_shader;
    @fragment
    fn main(
        @location(0) @interpolate(per_primitive) color: vec4<f32>,
        @location(1) @interpolate(per_primitive) id: u32,
    ) -> @location(0) vec4<f32> {
        return color * f32(id);
    }
";

#[test]
fn per_primitive_fragment_inputs() {
    let module = naga::front::wgsl::parse_str(PER_PRIMITIVE_INPUTS).unwrap();
    for (backend, result) in write(&module, ShaderStage::Fragment) {
        match backend {
            "spv" => {
                let output = result.unwrap();
                assert_eq!(output.matches("PerPrimitiveEXT").count(), 2, "{output}");
                assert_eq!(output.matches(" Flat").count(), 1, "{output}");
            }
            "hlsl" => {
                let output = result.unwrap();
                assert!(output.contains("nointerpolation float4 "), "{output}");
                assert!(output.contains("nointerpolation uint "), "{output}");
            }
            "msl" => {
                let output = result.unwrap();
                assert!(output.contains("[[user(loc0), flat]]"), "{output}");
                assert!(output.contains("[[user(loc1), flat]]"), "{output}");
            }
            "glsl" => assert_eq!(
                result.unwrap_err(),
                "per-primitive interpolation is unsupported"
            ),
            "wgsl" => {
                let output = result.unwrap();
                assert_eq!(
                    output.matches("@interpolate(per_primitive)").count(),
                    2,
                    "{output}"
                );
                validate(&naga::front::wgsl::parse_str(&output).unwrap()).unwrap();
            }
            other => panic!("{other}"),
        }
    }
}

/// The frontend doesn't support `SPV_EXT_mesh_shader` yet, so this removes the
/// extension from the module.
#[cfg(all(spv_out, feature = "spv-in"))]
#[test]
fn per_primitive_spirv_inputs() {
    use rspirv::binary::Assemble as _;

    let module = naga::front::wgsl::parse_str(PER_PRIMITIVE_INPUTS).unwrap();
    let info = validate(&module).unwrap();
    let words =
        naga::back::spv::write_vec(Cow::Borrowed(&module), &info, &spv_options(), None).unwrap();
    let mut spirv = rspirv::dr::load_words(words).unwrap();
    spirv.extensions.clear();
    spirv.capabilities.retain(|instruction| {
        instruction.operands
            != [rspirv::dr::Operand::Capability(
                spirv::Capability::MeshShadingEXT,
            )]
    });

    for _ in 0..2 {
        let parsed = naga::front::spv::Frontend::new(
            spirv.assemble().into_iter(),
            &naga::front::spv::Options::default(),
        )
        .parse()
        .unwrap();
        validate(&parsed).unwrap();
        for argument in &parsed.entry_points[0].function.arguments {
            assert!(matches!(
                argument.binding,
                Some(naga::Binding::Location {
                    interpolation: Some(naga::Interpolation::PerPrimitive),
                    ..
                })
            ));
        }
        // `Flat` may come before or after `PerPrimitiveEXT`.
        spirv.annotations.reverse();
    }
}
