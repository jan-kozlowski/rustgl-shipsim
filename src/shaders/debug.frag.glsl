#version 460

in vec2 tex_coord;
in vec3 color;
out vec4 frag_color;

void main() {
    frag_color = vec4(color, 1.);
}
