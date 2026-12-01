#version 460

in vec3 frag_position;
in vec2 tex_coord;
out vec4 frag_color;

vec4 lighting(vec3 object_color) {
    vec3 normal = normalize(cross(dFdx(frag_position), dFdy(frag_position)));
    vec3 light_position = vec3(-5., 5., 5.);
    vec3 light_direction = normalize(light_position - frag_position);
    vec3 light_color = vec3(1., 1., 1.);
    vec3 diffuse_color = max(dot(normal, light_direction), 0.) * light_color;
    vec3 ambient_color = vec3(0.2, 0.2, 0.2);

    return vec4((ambient_color + diffuse_color) * object_color, 1.);
}

void main() {
    vec3 color = vec3(0., 0.5, 0.8);
    frag_color = lighting(color);
}
