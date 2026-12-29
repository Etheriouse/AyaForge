#version 140

in vec3 frag_normal;
in vec2 frag_tex;
in float frag_ao;
in vec4 frag_light_pos;

uniform vec3 u_light;
uniform sampler2D tex;
uniform sampler2D shadow_map;
uniform float shadow_bias;
uniform float jour;

out vec4 color;

float shadow_factor(float diffuse) {
    if(diffuse <= 0.0)
        return 0.0; // face qui tourne le dos au soleil

    vec3 p = frag_light_pos.xyz / frag_light_pos.w * 0.5 + 0.5;
    
    if(p.x < 0.0 || p.x > 1.0 || p.y < 0.0 || p.y > 1.0 || p.z > 1.0)
        return 1.0;

    float biais = shadow_bias * max(2.0 * (1.0 - diffuse), 1.0);
    vec2 texel = 1.0 / vec2(textureSize(shadow_map, 0));
    float somme = 0.0;

    int t = 2;

    for(int x = -t; x <= t; x++) {
        for(int y = -t; y <= t; y++) {
            float d = texture(shadow_map, p.xy + vec2(x, y) * texel).r;
            somme += p.z - biais > d ? 0.0 : 1.0;
        }
    }
    t = (t*2)+1;
    return somme / float(t*t);
}

void main() {
    vec4 texel = texture(tex, frag_tex);
    if(texel.a < 0.5)
        discard;

    float ambiant = mix(0.15, 0.35, jour);
    float diffuse = max(dot(normalize(frag_normal), normalize(u_light)), 0.0);
    float light = ambiant * frag_ao + 0.65 * diffuse * shadow_factor(diffuse) * jour;



    color = vec4(texel.rgb * light, texel.a);
    

    // color = vec4(vec3(shadow_factor(diffuse)), 1.0);
    // if(diffuse <= 0.0)
    //     color = vec4(0.0, 0.0, 1.0, 1.0);        // bleu : dos au soleil
    // else
    //     color = vec4(vec3(shadow_factor(diffuse)), 1.0); // noir : vraie ombre
}