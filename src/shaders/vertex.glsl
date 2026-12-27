#version 140

in vec3 position;
in vec3 normal;
in vec2 uv;
in float ao;

out vec3 frag_normal;
out vec2 frag_tex;
out float frag_ao;
out vec4 frag_light_pos;

uniform mat4 proj;
uniform mat4 view;
uniform mat4 model;
uniform mat4 light_vp;

void main() {
    vec4 global = model * vec4(position, 1.0);
    frag_normal = mat3(model) * normal;
    frag_tex = uv;
    frag_ao = ao;
    vec3 decale = global.xyz + normalize(frag_normal) * 0.15;
    frag_light_pos = light_vp * vec4(decale, 1.0);
    gl_Position = proj * view * global;
}