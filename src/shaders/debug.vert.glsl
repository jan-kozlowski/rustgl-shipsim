#version 460

layout(location = 0) in vec3 in_position;
layout(location = 1) in vec3 in_normal;
layout(location = 2) in vec2 in_tex_coord;

out vec2 tex_coord;
out vec3 color;

uniform mat4 model;
uniform mat4 view;
uniform mat4 projection;
uniform vec3 debug_color;

void main() {
    vec4 position = vec4(in_position, 1.);
    gl_Position = projection * view * model * position;
    tex_coord = in_tex_coord;
    color = debug_color;
}
