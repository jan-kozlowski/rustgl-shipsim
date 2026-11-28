#version 460

layout(location = 0) in vec3 in_position;
layout(location = 1) in vec2 in_tex_coord;

out vec3 color;
out vec2 tex_coord;

void main() {
    gl_Position = vec4(in_position, 1.);
    color = vec3(0., 1., 1.);
    tex_coord = vec2(in_tex_coord.x, in_tex_coord.y);
}
