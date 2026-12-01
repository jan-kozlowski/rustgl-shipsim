#version 460

layout(location = 0) in vec3 in_position;
layout(location = 1) in vec3 in_normal;
layout(location = 2) in vec2 in_tex_coord;

out vec3 frag_position;
out vec3 vertex_normal;
out vec2 tex_coord;

uniform mat4 model;
uniform mat4 view;
uniform mat4 projection;

void main() {
    vec4 position = vec4(in_position, 1.);
    position = model * position;
    gl_Position = projection * view * position;

    frag_position = vec3(position);
    vertex_normal = in_normal;
    tex_coord = in_tex_coord;
}
