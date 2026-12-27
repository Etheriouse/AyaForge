#version 140

in vec3 position;
in vec3 normal;
in vec2 uv;
in float ao;

out vec3 frag_pos;
out vec3 frag_normal;
out vec2 frag_tex;
out float frag_ao;

uniform mat4 proj;
uniform mat4 view;
uniform mat4 model;


void main() {
    frag_tex = uv;
    frag_ao = ao;
    vec4 res = proj * view * model * vec4(position, 1.0);
    frag_pos = vec3(res);
    frag_normal = mat3(model)*normal;
    gl_Position = res;
}