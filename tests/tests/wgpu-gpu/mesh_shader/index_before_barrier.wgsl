struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

var<workgroup> positions: array<vec4<f32>, 3>;

@mesh(triangles)
@vertices(3, VertexOutput)
@primitives(1)
@workgroup_size(3)
fn ms_main(@builtin(local_invocation_index) index: u32) {
    positions[index] = fullscreen(index);
    workgroupBarrier();

    setMeshOutputs(3, 1);
    if index == 0 {
        setPrimitiveIndices(0, vec3(0, 1, 2));
    }
    // Writes the position of another invocation.
    let vertex = (index + 1) % 3;
    setVertex(vertex, VertexOutput(positions[vertex]));
}

@fragment
fn fs_main() -> @location(0) vec4<u32> {
    return vec4(1, 2, 3, 4);
}
