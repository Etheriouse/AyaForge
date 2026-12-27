#version 140

in vec3 position;
uniform mat4 light_vp;
uniform mat4 model;

void main() {
    gl_Position = light_vp * model * vec4(position, 1.0);
}
