#version 140

in vec3 frag_pos;
in vec3 frag_normal;
in vec2 frag_tex;


uniform vec3 u_light;
uniform sampler2D tex;

out vec4 color;

void main() {
    float bright = dot(normalize(frag_normal), normalize(u_light));
    vec3 dark_color = vec3(0.3, 0.3, 0.3);

    // vec3 base = vec3(0.3, 0.7, 0.3);
    vec3 base = frag_pos + 0.5;
    
    // color = vec4(base * (0.3 + 0.7 * bright), 1.0);
    color = texture2D(tex, frag_tex);
    // color = vec4(frag_tex, 0.0, 1.0);
}