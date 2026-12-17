struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(@location(0) vertex: vec3<f32>) -> VertexOutput {
    var output: VertexOutput;
    output.position = vec4<f32>(vertex, 1.0);
    output.color = vec4<f32>(vertex, 1.0);

    return output;
}

@fragment
fn fs_main(@location(0) v: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(0.5+v.x, 0.5+v.y, 0.5+v.z, 1);
}
