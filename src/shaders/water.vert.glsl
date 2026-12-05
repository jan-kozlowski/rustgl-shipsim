#version 460

#define PI 3.1415926535897932384626433832795
#define GRAVITY 9.81

layout(location = 0) in vec3 in_position;
layout(location = 1) in vec3 in_normal;
layout(location = 2) in vec2 in_tex_coord;

out vec3 frag_position;
out vec2 tex_coord;

uniform mat4 model;
uniform mat4 view;
uniform mat4 projection;
uniform float time;

// https://catlikecoding.com/unity/tutorials/flow/waves/
vec3 wave(vec2 p, vec2 direction, float steepness, float wave_length) {
    float k = 2. * PI / wave_length;
    float c = sqrt(GRAVITY / k);
    vec2 d = normalize(direction);
    float f = k * (dot(d, p) - c * time);
    float a = steepness / k;

    return vec3(d.x * a * cos(f), a * sin(f), d.y * a * cos(f));
}

void main() {
    vec4 position = model * vec4(in_position, 1.);
    vec2 base_position = position.xz;
    position.xyz += wave(base_position, vec2(1., 1.), 0.1, 5.);
    position.xyz += wave(base_position, vec2(1., -0.5), 0.4, 10.);
    position.xyz += wave(base_position, vec2(-1., -1.), 0.3, 20.);
    gl_Position = projection * view * position;

    frag_position = position.xyz;
    tex_coord = in_tex_coord;
}
