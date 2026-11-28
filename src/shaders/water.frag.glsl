#version 460

in vec3 color;
in vec2 tex_coord;

out vec4 frag_color;

uniform sampler2D water_texture;

void main() {
    vec4 water_color = texture(water_texture, tex_coord);
    frag_color = water_color;
}
