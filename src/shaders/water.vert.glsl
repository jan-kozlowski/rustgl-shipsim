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
uniform float time;

float wave_height(vec2 p, float t) {
    return 0.30 * sin(0.50 * p.x + 1.2 * t)
        + 0.20 * sin(0.80 * p.y + 0.9 * t)
        + 0.10 * sin(1.30 * (p.x + p.y) + 1.7 * t);
}

void main() {
    vec4 position = vec4(in_position, 1.);
    position.y += wave_height(position.xz, time);
    position = model * position;
    gl_Position = projection * view * position;

    frag_position = vec3(position);
    vertex_normal = in_normal;
    tex_coord = in_tex_coord;
}
