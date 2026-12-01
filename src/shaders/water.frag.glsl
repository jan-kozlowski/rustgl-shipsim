#version 460

in vec2 tex_coord;
out vec4 frag_color;

void main() {
    vec4 water_color = vec4(0., 0.5, 0.8, 1.);
    frag_color = water_color;
}
