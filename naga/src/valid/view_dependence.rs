//! The rules for `view_index` in mesh shaders.
//!
//! With multiview, an implementation may run a mesh shader once for each view,
//! or once for all of them. All views must therefore have the same primitives,
//! made of the same vertices, so some operands can't depend on `view_index`.
//!
//! [`check_entry_point`] builds a graph that covers the entry point and every
//! function that it calls. Its nodes stand for "this value, this variable or
//! this control flow depends on `view_index`", and its edges are implications
//! between them. The nodes that can be reached from [`VIEW_INDEX`] are the ones
//! that depend on it. Each function occurs once, so its callers share its nodes.

use alloc::{collections::VecDeque, format, string::String, vec, vec::Vec};

use super::{uniformity::push_operands, FunctionInfo};
use crate::{
    arena::Handle, span::WithSpan, AddressSpace, Block, Expression, Function, GlobalVariable,
    Module, Span, Statement,
};

/// Something in a mesh shader that must be the same for all views.
#[derive(Clone, Debug, thiserror::Error)]
#[cfg_attr(test, derive(PartialEq))]
pub enum ViewDependenceError {
    #[error("The number of {0} in `setMeshOutputs` can't depend on `view_index`, because it must be the same for all views")]
    OutputCount(&'static str),
    #[error(
        "The index in `{0}` can't depend on `view_index`, because it must be the same for all views"
    )]
    OutputIndex(&'static str),
    #[error("The value in `setPrimitiveIndices` can't depend on `view_index`, because all views must have the same primitives")]
    PrimitiveIndices,
    #[error("Whether `setPrimitiveIndices` runs can't depend on `view_index`, because all views must have the same primitives")]
    PrimitiveIndicesControlFlow,
    #[error("In a mesh shader, an index into {} can't depend on `view_index`. Only `const` values, buffers, immediates and binding arrays can be indexed with it.", describe_indexed(*.0))]
    Index(Option<AddressSpace>),
}

/// Describe what an index accesses: a variable, or a value if there is no address space.
fn describe_indexed(space: Option<AddressSpace>) -> String {
    match space.and_then(|space| crate::common::wgsl::address_space_str(space).0) {
        Some(name) => format!("a variable in the `{name}` address space"),
        None => "a value that isn't constant".into(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NodeId(u32);

impl NodeId {
    const fn index(self) -> usize {
        self.0 as usize
    }

    const fn offset(self, offset: usize) -> Self {
        Self(self.0 + offset as u32)
    }
}

const VIEW_INDEX: NodeId = NodeId(0);

#[derive(Default)]
struct Node {
    /// The nodes that depend on `view_index` if this one does.
    implies: Vec<NodeId>,
    /// What to show in an error if the path to it leads through this node.
    label: Option<(Span, &'static str)>,
}

/// The nodes of a function. Each field is the first node of a range.
#[derive(Clone, Copy)]
struct FunctionNodes {
    expressions: NodeId,
    locals: NodeId,
    params: NodeId,
    /// What the pointer parameters point to.
    pointees: NodeId,
    result: NodeId,
    /// The control flow at the calls of the function.
    entry: NodeId,
}

/// Something that must not depend on `view_index`.
struct Check {
    node: NodeId,
    error: ViewDependenceError,
    span: Span,
    /// The span of the operand, if it differs from `span`.
    operand: Option<Span>,
}

struct Graph<'a> {
    module: &'a Module,
    nodes: Vec<Node>,
    functions: Vec<Option<FunctionNodes>>,
    /// The functions that have nodes, but whose body still needs a visit.
    pending: VecDeque<Handle<Function>>,
    globals: Vec<Option<NodeId>>,
    checks: Vec<Check>,
}

/// Return `true` if the analysis tracks what the variables in `space` hold.
const fn is_tracked(space: AddressSpace) -> bool {
    match space {
        AddressSpace::Function
        | AddressSpace::Private
        | AddressSpace::WorkGroup
        | AddressSpace::RayPayload
        | AddressSpace::IncomingRayPayload => true,
        AddressSpace::Uniform
        | AddressSpace::Storage { .. }
        | AddressSpace::Handle
        | AddressSpace::Immediate
        | AddressSpace::TaskPayload => false,
    }
}

/// Return `true` if an index into the variables in `space` can depend on `view_index`.
const fn allows_dependent_index(space: AddressSpace) -> bool {
    match space {
        AddressSpace::Uniform
        | AddressSpace::Storage { .. }
        | AddressSpace::Handle
        | AddressSpace::Immediate => true,
        AddressSpace::Function
        | AddressSpace::Private
        | AddressSpace::WorkGroup
        | AddressSpace::TaskPayload
        | AddressSpace::RayPayload
        | AddressSpace::IncomingRayPayload => false,
    }
}

const fn is_view_index(binding: Option<&crate::Binding>) -> bool {
    matches!(
        binding,
        Some(&crate::Binding::BuiltIn(crate::BuiltIn::ViewIndex))
    )
}

/// Return the members of an entry point's argument, if it is a structure.
fn members<'a>(
    module: &'a Module,
    argument: &crate::FunctionArgument,
) -> &'a [crate::StructMember] {
    match module.types[argument.ty].inner {
        crate::TypeInner::Struct { ref members, .. } if argument.binding.is_none() => members,
        _ => &[],
    }
}

fn has_view_index(module: &Module, argument: &crate::FunctionArgument) -> bool {
    is_view_index(argument.binding.as_ref())
        || members(module, argument)
            .iter()
            .any(|member| is_view_index(member.binding.as_ref()))
}

/// Check that what must be the same for all views doesn't depend on `view_index`.
///
/// `function` is the function of a mesh shader entry point. `infos` belongs to
/// `module.functions`.
pub(super) fn check_entry_point(
    module: &Module,
    function: &Function,
    info: &FunctionInfo,
    infos: &[FunctionInfo],
) -> Result<(), WithSpan<ViewDependenceError>> {
    if !function
        .arguments
        .iter()
        .any(|argument| has_view_index(module, argument))
    {
        return Ok(());
    }

    let mut graph = Graph {
        module,
        nodes: vec![Node::default()],
        functions: vec![None; module.functions.len()],
        pending: VecDeque::new(),
        globals: vec![None; module.global_variables.len()],
        checks: Vec::new(),
    };
    let nodes = graph.add_function(function);
    Walker::new(&mut graph, function, info, nodes, true).run();
    while let Some(handle) = graph.pending.pop_front() {
        let nodes = graph.function(handle);
        let function = &module.functions[handle];
        Walker::new(&mut graph, function, &infos[handle.index()], nodes, false).run();
    }
    graph.check()
}

impl Graph<'_> {
    fn add_range(&mut self, len: usize) -> NodeId {
        let first = NodeId(self.nodes.len() as u32);
        self.nodes
            .resize_with(first.index() + len, Default::default);
        first
    }

    /// Add a node that depends on `view_index` if one of `sources` does.
    fn add(
        &mut self,
        label: Option<(Span, &'static str)>,
        sources: impl IntoIterator<Item = NodeId>,
    ) -> NodeId {
        let node = self.add_range(1);
        self.nodes[node.index()].label = label;
        for source in sources {
            self.edge(source, node);
        }
        node
    }

    fn edge(&mut self, from: NodeId, to: NodeId) {
        if from != to {
            self.nodes[from.index()].implies.push(to);
        }
    }

    fn add_function(&mut self, function: &Function) -> FunctionNodes {
        FunctionNodes {
            expressions: self.add_range(function.expressions.len()),
            locals: self.add_range(function.local_variables.len()),
            params: self.add_range(function.arguments.len()),
            pointees: self.add_range(function.arguments.len()),
            result: self.add_range(1),
            entry: self.add_range(1),
        }
    }

    fn function(&mut self, handle: Handle<Function>) -> FunctionNodes {
        if let Some(nodes) = self.functions[handle.index()] {
            return nodes;
        }
        let nodes = self.add_function(&self.module.functions[handle]);
        self.functions[handle.index()] = Some(nodes);
        self.pending.push_back(handle);
        nodes
    }

    fn global(&mut self, handle: Handle<GlobalVariable>) -> Option<NodeId> {
        if !is_tracked(self.module.global_variables[handle].space) {
            return None;
        }
        if self.globals[handle.index()].is_none() {
            self.globals[handle.index()] = Some(self.add_range(1));
        }
        self.globals[handle.index()]
    }

    /// Find everything that depends on `view_index`, and report the first of
    /// `self.checks` that does.
    fn check(self) -> Result<(), WithSpan<ViewDependenceError>> {
        let mut parents = vec![None; self.nodes.len()];
        parents[VIEW_INDEX.index()] = Some(VIEW_INDEX);
        let mut queue = VecDeque::from([VIEW_INDEX]);
        while let Some(node) = queue.pop_front() {
            for &next in self.nodes[node.index()].implies.iter() {
                if parents[next.index()].is_none() {
                    parents[next.index()] = Some(node);
                    queue.push_back(next);
                }
            }
        }

        let Some(check) = self
            .checks
            .into_iter()
            .find(|check| parents[check.node.index()].is_some())
        else {
            return Ok(());
        };
        let mut labels = vec![(check.span, "must be the same for all views")];
        labels.extend(
            check
                .operand
                .map(|span| (span, "this depends on `view_index`")),
        );
        // Show the last step that isn't obvious from the operand itself, and
        // where `view_index` comes from.
        let mut node = check.node;
        let mut has_step = false;
        while let Some(parent) = parents[node.index()].filter(|&parent| parent != node) {
            if let Some(label) = self.nodes[node.index()].label {
                if parent == VIEW_INDEX || !has_step {
                    labels.push(label);
                    has_step = true;
                }
            }
            node = parent;
        }
        let mut error = WithSpan::new(check.error);
        for (index, &(span, label)) in labels.iter().enumerate() {
            if labels[..index].iter().all(|&(other, _)| other != span) {
                error = error.with_span(span, label);
            }
        }
        Err(error)
    }
}

/// Adds the nodes and edges for the body of one function.
struct Walker<'a, 'g> {
    graph: &'g mut Graph<'a>,
    function: &'a Function,
    info: &'a FunctionInfo,
    nodes: FunctionNodes,
    is_entry_point: bool,
    /// The variable that each expression points into, if the analysis tracks
    /// that variable.
    roots: Vec<Option<NodeId>>,
    /// Whether each expression is a constant, or a part of one.
    constants: Vec<bool>,
    /// The control flow in each enclosing `Loop` and `Switch`, and whether it
    /// is a `Loop`.
    enclosing: Vec<(NodeId, bool)>,
}

impl<'a, 'g> Walker<'a, 'g> {
    const fn new(
        graph: &'g mut Graph<'a>,
        function: &'a Function,
        info: &'a FunctionInfo,
        nodes: FunctionNodes,
        is_entry_point: bool,
    ) -> Self {
        Self {
            graph,
            function,
            info,
            nodes,
            is_entry_point,
            roots: Vec::new(),
            constants: Vec::new(),
            enclosing: Vec::new(),
        }
    }

    fn run(mut self) {
        // Expressions only refer to earlier ones.
        for (handle, expression) in self.function.expressions.iter() {
            let root = self.find_root(expression);
            self.roots.push(root);
            let is_constant = self.is_constant(expression);
            self.constants.push(is_constant);
            self.expression(handle, expression);
        }
        let function = self.function;
        self.block(&function.body, self.nodes.entry);
    }

    const fn expr(&self, handle: Handle<Expression>) -> NodeId {
        self.nodes.expressions.offset(handle.index())
    }

    fn root(&self, pointer: Handle<Expression>) -> Option<NodeId> {
        self.roots[pointer.index()]
    }

    fn find_root(&mut self, expression: &Expression) -> Option<NodeId> {
        match *expression {
            Expression::Access { base, .. } | Expression::AccessIndex { base, .. } => {
                self.root(base)
            }
            Expression::LocalVariable(local) => Some(self.nodes.locals.offset(local.index())),
            Expression::GlobalVariable(global) => self.graph.global(global),
            Expression::FunctionArgument(index) => {
                let argument = self.function.arguments.get(index as usize)?;
                self.graph.module.types[argument.ty]
                    .inner
                    .pointer_space()
                    .filter(|&space| is_tracked(space))
                    .map(|_| self.nodes.pointees.offset(index as usize))
            }
            _ => None,
        }
    }

    fn is_constant(&self, expression: &Expression) -> bool {
        let is_constant = |handle: Handle<Expression>| self.constants[handle.index()];
        match *expression {
            Expression::Literal(_) | Expression::Constant(_) | Expression::ZeroValue(_) => true,
            Expression::Compose { ref components, .. } => {
                components.iter().copied().all(is_constant)
            }
            Expression::Splat { value, .. } => is_constant(value),
            Expression::Access { base, .. } | Expression::AccessIndex { base, .. } => {
                is_constant(base)
            }
            _ => false,
        }
    }

    /// Add the edges to the value of an expression.
    fn expression(&mut self, handle: Handle<Expression>, expression: &Expression) {
        use Expression as E;

        let node = self.expr(handle);
        match *expression {
            // Constants, and pointers or handles. The latter don't depend on
            // `view_index`, whatever the variable holds.
            E::Literal(_)
            | E::Constant(_)
            | E::Override(_)
            | E::ZeroValue(_)
            | E::GlobalVariable(_)
            | E::LocalVariable(_) => return,
            // The statement that makes the result adds the edges.
            E::CallResult(_)
            | E::AtomicResult { .. }
            | E::WorkGroupUniformLoadResult { .. }
            | E::RayQueryProceedResult
            | E::SubgroupBallotResult
            | E::SubgroupOperationResult { .. } => return,
            E::FunctionArgument(index) => {
                if !self.is_entry_point {
                    let param = self.nodes.params.offset(index as usize);
                    self.graph.edge(param, node);
                } else if self
                    .function
                    .arguments
                    .get(index as usize)
                    .is_some_and(|argument| has_view_index(self.graph.module, argument))
                {
                    self.view_index(handle);
                }
                return;
            }
            E::AccessIndex { base, index } => {
                // A structure can have other inputs next to `view_index`.
                if let (true, &E::FunctionArgument(argument)) =
                    (self.is_entry_point, &self.function.expressions[base])
                {
                    let argument = self.function.arguments.get(argument as usize);
                    let member = argument.and_then(|argument| {
                        members(self.graph.module, argument).get(index as usize)
                    });
                    if let Some(member) = member {
                        if is_view_index(member.binding.as_ref()) {
                            self.view_index(handle);
                        }
                        return;
                    }
                }
            }
            // These read what a pointer points to.
            E::Load { pointer }
            | E::RayQueryVertexPositions { query: pointer, .. }
            | E::RayQueryGetIntersection { query: pointer, .. }
            | E::RayQueryGetCurrentTMax { query: pointer }
            | E::HitObjectQuery {
                hit_object: pointer,
                ..
            }
            | E::CooperativeLoad {
                data: crate::CooperativeData { pointer, .. },
                ..
            } => {
                if let Some(root) = self.root(pointer) {
                    self.graph.edge(root, node);
                }
            }
            E::Compose { .. }
            | E::Access { .. }
            | E::Splat { .. }
            | E::Swizzle { .. }
            | E::ImageSample { .. }
            | E::ImageLoad { .. }
            | E::ImageQuery { .. }
            | E::Unary { .. }
            | E::Binary { .. }
            | E::Select { .. }
            | E::Derivative { .. }
            | E::Relational { .. }
            | E::Math { .. }
            | E::As { .. }
            | E::Bitcast { .. }
            | E::ArrayLength(_)
            | E::CooperativeMultiplyAdd { .. } => {}
        }
        let mut operands = Vec::new();
        push_operands(expression, &mut operands);
        for operand in operands {
            self.graph.edge(self.expr(operand), node);
        }
    }

    fn view_index(&mut self, handle: Handle<Expression>) {
        let node = self.expr(handle);
        let span = self.function.expressions.get_span(handle);
        self.graph.nodes[node.index()].label = Some((span, "`view_index` comes from here"));
        self.graph.edge(VIEW_INDEX, node);
    }

    /// Add the edges for the statements in `block`, whose control flow at the
    /// start is `cf`.
    ///
    /// Return a node for the control flow where the block may return from the
    /// function, if it does.
    fn block(&mut self, block: &Block, mut cf: NodeId) -> Option<NodeId> {
        let mut exits = None;
        for (statement, &span) in block.span_iter() {
            if let Some(exit) = self.statement(statement, span, cf) {
                // Whether the rest runs depends on whether this returned.
                cf = self.join(cf, exit);
                exits = Some(match exits {
                    Some(exits) => self.join(exits, exit),
                    None => exit,
                });
            }
        }
        exits
    }

    fn join(&mut self, a: NodeId, b: NodeId) -> NodeId {
        if a == b {
            a
        } else {
            self.graph.add(None, [a, b])
        }
    }

    fn condition(&mut self, condition: Handle<Expression>, cf: Option<NodeId>) -> NodeId {
        let label = (
            self.function.expressions.get_span(condition),
            "control flow depends on this value",
        );
        let sources = cf.into_iter().chain([self.expr(condition)]);
        self.graph.add(Some(label), sources)
    }

    fn statement(&mut self, statement: &Statement, span: Span, cf: NodeId) -> Option<NodeId> {
        use Statement as S;

        match *statement {
            S::Emit(ref range) => {
                for handle in range.clone() {
                    if let Expression::Access { base, index } = self.function.expressions[handle] {
                        self.check_index(handle, base, index);
                    }
                }
            }
            S::Block(ref block) => return self.block(block, cf),
            S::If {
                condition,
                ref accept,
                ref reject,
            } => {
                let cf = self.condition(condition, Some(cf));
                let accept = self.block(accept, cf);
                let reject = self.block(reject, cf);
                return match (accept, reject) {
                    (Some(accept), Some(reject)) => Some(self.join(accept, reject)),
                    (accept, reject) => accept.or(reject),
                };
            }
            S::Switch {
                selector,
                ref cases,
            } => {
                let cf = self.condition(selector, Some(cf));
                self.enclosing.push((cf, false));
                let mut returns = false;
                for case in cases {
                    returns |= self.block(&case.body, cf).is_some();
                }
                self.enclosing.pop();
                // Every `return` has an edge to `cf`.
                return returns.then_some(cf);
            }
            S::Loop {
                ref body,
                ref continuing,
                break_if,
            } => {
                let cf = self.graph.add(None, [cf]);
                if let Some(condition) = break_if {
                    let condition = self.condition(condition, None);
                    self.graph.edge(condition, cf);
                }
                self.enclosing.push((cf, true));
                let mut returns = self.block(body, cf).is_some();
                returns |= self.block(continuing, cf).is_some();
                self.enclosing.pop();
                return returns.then_some(cf);
            }
            S::Break => {
                if let Some(&(enclosing, _)) = self.enclosing.last() {
                    self.graph.edge(cf, enclosing);
                }
            }
            S::Continue => {
                let enclosing = self.enclosing.iter().rfind(|&&(_, is_loop)| is_loop);
                if let Some(&(enclosing, _)) = enclosing {
                    self.graph.edge(cf, enclosing);
                }
            }
            S::Return { value } => {
                if let Some(value) = value {
                    self.graph.edge(self.expr(value), self.nodes.result);
                }
                self.graph.edge(cf, self.nodes.result);
                return Some(self.exit(cf));
            }
            S::Kill => return Some(self.exit(cf)),
            S::Store { pointer, value } => {
                self.write(&[value], pointer, cf, span);
            }
            S::Atomic {
                pointer,
                ref fun,
                value,
                result,
            } => {
                use crate::AtomicFunction as Af;
                let mut operands = vec![value];
                match *fun {
                    Af::Add
                    | Af::Subtract
                    | Af::And
                    | Af::ExclusiveOr
                    | Af::InclusiveOr
                    | Af::Min
                    | Af::Max => {}
                    Af::Exchange { compare } => operands.extend(compare),
                }
                let write = self.write(&operands, pointer, cf, span);
                if let Some(result) = result {
                    self.result(result, &[], self.root(pointer), write);
                }
            }
            S::WorkGroupUniformLoad { pointer, result } => {
                self.result(result, &[pointer], self.root(pointer), cf);
            }
            S::Call {
                function,
                ref arguments,
                result,
            } => self.call(function, arguments, result, cf),
            S::RayQuery { query, ref fun } => {
                use crate::RayQueryFunction as Rqf;
                match *fun {
                    Rqf::Initialize {
                        acceleration_structure,
                        descriptor,
                    } => {
                        self.write(&[acceleration_structure, descriptor], query, cf, span);
                    }
                    Rqf::Proceed { result } => {
                        let write = self.write(&[], query, cf, span);
                        self.result(result, &[], self.root(query), write);
                    }
                    Rqf::GenerateIntersection { hit_t } => {
                        self.write(&[hit_t], query, cf, span);
                    }
                    Rqf::ConfirmIntersection | Rqf::Terminate | Rqf::Begin => {
                        self.write(&[], query, cf, span);
                    }
                }
            }
            S::RayPipelineFunction(ref fun) => {
                use crate::RayPipelineFunction as Rpf;
                match *fun {
                    Rpf::TraceRay {
                        acceleration_structure,
                        descriptor,
                        payload,
                    } => {
                        self.write(&[acceleration_structure, descriptor], payload, cf, span);
                    }
                    Rpf::ReorderThread { hint: _, bits: _ } => {}
                }
            }
            S::HitObject {
                hit_object,
                ref fun,
            } => {
                use crate::HitObjectFunction as Hof;
                match *fun {
                    Hof::TraceRay {
                        acceleration_structure,
                        descriptor,
                        payload,
                    } => {
                        let operands = [acceleration_structure, descriptor, hit_object];
                        self.write(&operands[..2], hit_object, cf, span);
                        let write = self.write(&operands, payload, cf, span);
                        if let Some(root) = self.root(hit_object) {
                            self.graph.edge(root, write);
                        }
                    }
                    Hof::RecordMiss { descriptor } => {
                        self.write(&[descriptor], hit_object, cf, span);
                    }
                    Hof::RecordFromQuery { query } => {
                        let write = self.write(&[query], hit_object, cf, span);
                        if let Some(root) = self.root(query) {
                            self.graph.edge(root, write);
                        }
                    }
                    Hof::RecordEmpty => {
                        self.write(&[], hit_object, cf, span);
                    }
                    Hof::ExecuteShader { payload } => {
                        self.write(&[], hit_object, cf, span);
                        let write = self.write(&[hit_object], payload, cf, span);
                        if let Some(root) = self.root(hit_object) {
                            self.graph.edge(root, write);
                        }
                    }
                    Hof::Reorder { ref hint } => {
                        let operands = match *hint {
                            Some(crate::ReorderHint { hint, bits }) => vec![hint, bits],
                            None => Vec::new(),
                        };
                        self.write(&operands, hit_object, cf, span);
                    }
                }
            }
            S::SubgroupBallot { result, predicate } => {
                self.result(result, &[predicate], None, cf);
            }
            S::SubgroupGather {
                mode,
                argument,
                result,
            } => {
                use crate::GatherMode as Gm;
                let mut operands = vec![argument];
                match mode {
                    Gm::BroadcastFirst | Gm::QuadSwap(_) => {}
                    Gm::Broadcast(index)
                    | Gm::Shuffle(index)
                    | Gm::ShuffleDown(index)
                    | Gm::ShuffleUp(index)
                    | Gm::ShuffleXor(index)
                    | Gm::QuadBroadcast(index) => operands.push(index),
                }
                self.result(result, &operands, None, cf);
            }
            S::SubgroupCollectiveOperation {
                op: _,
                collective_op: _,
                argument,
                result,
            }
            | S::SubgroupBallotFindBit {
                order: _,
                argument,
                result,
            } => self.result(result, &[argument], None, cf),
            S::CooperativeStore { target, ref data } => {
                self.write(&[target, data.stride], data.pointer, cf, span);
            }
            // Storage textures aren't tracked, like storage buffers.
            S::ImageStore { .. }
            | S::ImageAtomic { .. }
            | S::ControlBarrier(_)
            | S::MemoryBarrier(_)
            | S::DebugPrintf { .. }
            // Task shaders have no `view_index`.
            | S::EmitMeshTasks { .. } => {}
            S::SetMeshOutputs {
                vertex_count,
                primitive_count,
            } => {
                use ViewDependenceError::OutputCount;
                self.check_operand(vertex_count, OutputCount("vertices"), span);
                self.check_operand(primitive_count, OutputCount("primitives"), span);
            }
            S::SetMeshVertex { index, value: _ } => {
                let error = ViewDependenceError::OutputIndex("setVertex");
                self.check_operand(index, error, span);
            }
            S::SetMeshPrimitive { index, value: _ } => {
                let error = ViewDependenceError::OutputIndex("setPrimitive");
                self.check_operand(index, error, span);
            }
            S::SetMeshPrimitiveIndices { index, value } => {
                let error = ViewDependenceError::OutputIndex("setPrimitiveIndices");
                self.check_operand(index, error, span);
                self.check_operand(value, ViewDependenceError::PrimitiveIndices, span);
                self.graph.checks.push(Check {
                    node: cf,
                    error: ViewDependenceError::PrimitiveIndicesControlFlow,
                    span,
                    operand: None,
                });
            }
        }
        None
    }

    /// Leave the function where the control flow is `cf`.
    fn exit(&mut self, cf: NodeId) -> NodeId {
        // The control flow in the other enclosing statements depends on that
        // in the outermost one.
        if let Some(&(outermost, _)) = self.enclosing.first() {
            self.graph.edge(cf, outermost);
        }
        cf
    }

    /// Write to what `pointer` points to, and return a node for the operation.
    fn write(
        &mut self,
        operands: &[Handle<Expression>],
        pointer: Handle<Expression>,
        cf: NodeId,
        span: Span,
    ) -> NodeId {
        let sources: Vec<_> = operands
            .iter()
            .chain([&pointer])
            .map(|&operand| self.expr(operand))
            .chain([cf])
            .collect();
        let label = (span, "this write depends on `view_index`");
        let write = self.graph.add(Some(label), sources);
        if let Some(root) = self.root(pointer) {
            self.graph.edge(write, root);
        }
        write
    }

    /// Set the result of a statement.
    fn result(
        &mut self,
        result: Handle<Expression>,
        operands: &[Handle<Expression>],
        root: Option<NodeId>,
        cf: NodeId,
    ) {
        let result = self.expr(result);
        for &operand in operands {
            self.graph.edge(self.expr(operand), result);
        }
        if let Some(root) = root {
            self.graph.edge(root, result);
        }
        self.graph.edge(cf, result);
    }

    fn call(
        &mut self,
        function: Handle<Function>,
        arguments: &[Handle<Expression>],
        result: Option<Handle<Expression>>,
        cf: NodeId,
    ) {
        let module = self.graph.module;
        let callee = self.graph.function(function);
        self.graph.edge(cf, callee.entry);
        let params = module.functions[function].arguments.iter();
        for (index, (&argument, param)) in arguments.iter().zip(params).enumerate() {
            self.graph
                .edge(self.expr(argument), callee.params.offset(index));
            let is_pointer = module.types[param.ty].inner.pointer_space().is_some();
            if let (true, Some(root)) = (is_pointer, self.root(argument)) {
                let pointee = callee.pointees.offset(index);
                self.graph.edge(root, pointee);
                self.graph.edge(pointee, root);
            }
        }
        if let Some(result) = result {
            self.result(result, &[], Some(callee.result), cf);
        }
    }

    fn check_operand(
        &mut self,
        operand: Handle<Expression>,
        error: ViewDependenceError,
        span: Span,
    ) {
        // The span of an argument is where the function declares it.
        let is_argument = matches!(
            self.function.expressions[operand],
            Expression::FunctionArgument(_)
        );
        let check = Check {
            node: self.expr(operand),
            error,
            span,
            operand: (!is_argument).then(|| self.function.expressions.get_span(operand)),
        };
        self.graph.checks.push(check);
    }

    fn check_index(
        &mut self,
        access: Handle<Expression>,
        base: Handle<Expression>,
        index: Handle<Expression>,
    ) {
        let types = &self.graph.module.types;
        let base_type = self.info[base].ty.inner_with(types);
        let space = base_type.pointer_space();
        let is_allowed = match space {
            Some(space) => allows_dependent_index(space),
            None => {
                matches!(*base_type, crate::TypeInner::BindingArray { .. })
                    || self.constants[base.index()]
            }
        };
        if !is_allowed {
            self.graph.checks.push(Check {
                node: self.expr(index),
                error: ViewDependenceError::Index(space),
                span: self.function.expressions.get_span(access),
                operand: None,
            });
        }
    }
}
