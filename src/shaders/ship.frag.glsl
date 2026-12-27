#version 460

in vec3 frag_position;
in vec3 normal;
in vec2 tex_coord;
out vec4 frag_color;

uniform vec3 camera_position;

vec4 lighting(vec3 object_color, vec3 normal, float specular_strength, float shininess) {
    vec3 light_position = vec3(-5., 5., 5.);
    vec3 light_color = vec3(1.);
    vec3 ambient_color = vec3(0.2);

    vec3 light_direction = normalize(light_position - frag_position);
    vec3 camera_direction = normalize(camera_position - frag_position);
    vec3 halfway = normalize(light_direction + camera_direction);

    float diffuse = max(dot(normal, light_direction), 0.);
    float specular = diffuse > 0.
        ? specular_strength * pow(max(dot(normal, halfway), 0.), shininess) : 0.;

    return vec4((ambient_color + diffuse * light_color) * object_color + specular * light_color, 1.);
}

uniform sampler2D color_texture;

void main() {
    vec3 ship_color = texture(color_texture, tex_coord).rgb;
    frag_color = lighting(ship_color, normalize(normal), 0.3, 32.);
}
