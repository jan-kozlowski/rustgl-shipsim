#version 460

in vec2 tex_coord;

out vec4 frag_color;

uniform sampler2D color_texture;

void main() {
    vec4 ship_color = texture(color_texture, tex_coord);
    frag_color = ship_color;
}
