#version 140

in vec3 frag_pos;
in vec3 frag_normal;
in vec2 frag_tex;
in float frag_ao;

uniform vec3 u_light;
uniform sampler2D tex;

out vec4 color;

float shadow_factor() {

    return 1.0;
}

void main() {
    vec4 texel = texture(tex, frag_tex);
    if(texel.a < 0.5)
        discard;

    float ambient = 0.4;
    float diffuse = max(dot(normalize(frag_normal), normalize(u_light)), 0.0);
    float ombre = shadow_factor(); // 0.0 = à l'ombre, 1.0 = au soleil

    float light = ambient * frag_ao + 0.6 * diffuse * ombre;

    color = vec4(texel.rgb * light, texel.a);
}