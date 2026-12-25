#version 140

in vec3 position;
in vec3 normal;

out vec3 frag_pos;
out vec3 frag_normal;

uniform mat4 model;
uniform mat4 camera;

void main() {
    frag_pos = position;
    frag_normal = mat3(model)*normal;
    gl_Position = camera * model * vec4(position, 1.0);

}