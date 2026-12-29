struct NagaConstants {
    int first_vertex;
    int first_instance;
    uint other;
};
ConstantBuffer<NagaConstants> _NagaConstants: register(b0, space1);

struct Input {
    uint draw_index;
};

struct VertexInput_vertex_args {
    uint vertex_index_1 : SV_VertexID;
};

float4 vertex() : SV_Position
{
    Input input = { _NagaConstants.other };
    return float4(float(input.draw_index), 1.0, 1.0, 1.0);
}

float4 vertex_args(VertexInput_vertex_args vertexinput_vertex_args) : SV_Position
{
    uint vertex_index = (_NagaConstants.first_vertex + vertexinput_vertex_args.vertex_index_1);
    uint draw_index = _NagaConstants.other;
    return float4(float(vertex_index), float(draw_index), 1.0, 1.0);
}
