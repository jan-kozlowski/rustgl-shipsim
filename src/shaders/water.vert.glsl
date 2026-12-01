#version 460

layout(location = 0) in vec3 in_position;
layout(location = 1) in vec3 in_normal;
layout(location = 2) in vec2 in_tex_coord;

out vec2 tex_coord;

uniform mat4 model;
uniform mat4 view;
uniform mat4 projection;
uniform float time;

float sin_normal(float x) {
    return sin(x) * 0.5 + 0.5;
}

float wave_height(vec2 p, float t) {
    return 0.30 * sin_normal(0.50 * p.x + 1.2 * t)
        + 0.20 * sin_normal(0.80 * p.y + 0.9 * t)
        + 0.10 * sin_normal(1.30 * (p.x + p.y) + 1.7 * t);
}

void main() {
    vec4 position = vec4(in_position, 1.);
    position.y += wave_height(position.xy, time);
    gl_Position = projection * view * model * position;
    tex_coord = in_tex_coord;
}
