#version 140

in vec3 frag_pos;
in vec3 frag_normal;
in vec2 frag_tex;

uniform vec3 u_light;
uniform sampler2D tex;

out vec4 color;

void main() {
    float bright = dot(normalize(frag_normal), normalize(u_light));
    float light = 0.3 + 0.7 * bright; // 0.3 = lumière ambiante

    vec4 texel = texture(tex, frag_tex);
    if(texel.a < 0.5)
        discard;

    color = vec4(texel.rgb * light, texel.a);
}