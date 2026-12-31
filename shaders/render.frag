#version 460

// --- Materials ---

struct PhongComponent {
     vec3 color;
     float coefficient;
};

struct PhongMaterial {
     PhongComponent ambient;
     PhongComponent diffuse;
     PhongComponent specular;
     uint shininess;
};

// --- Lights ---

//struct DirectionalLight {
//     PhongComponent emitted;
//     vec3 direction;
//};

struct PointLight {
     PhongComponent emitted;
     vec3 position;
     float power;
};

// --- Input and output ---

layout(location = 0) in vec3 f_normal;
layout(location = 1) in vec3 f_position;
layout(location = 2) in vec4 f_position_light_space;

layout(location = 0) out vec4 f_color;

layout(set = 0, binding = 1) uniform RenderFragmentData {
     PhongMaterial material;
     PointLight light;
     vec3 camera_pos;
} uniforms;

layout(set = 0, binding = 2) uniform sampler2D shadow_map;

// --- Constants ---

const float SHADOW_MIN = 0.2;

// --- Functionality ---

//vec3 get_light_dir(DirectionalLight light, vec3 position) {
//     return -light.direction;
////     if (lights.point_light.used) {
////          return normalize(lights.point_light.position - position);
////     }
////     if (lights.directional_light.used) {
////
////     }
//}

vec3 get_color_from_component(PhongComponent comp) {
     return comp.color / 255 * comp.coefficient;
}

float get_point_light_power(PointLight light, vec3 position) {
     float dist = length(light.position - position);
     return light.power / pow(dist + 1, 2);
}

float get_shadow(vec4 f_position_light_space, vec3 light_dir) {
     vec3 proj_position = f_position_light_space.xyz / f_position_light_space.w;
     float point_depth = proj_position.z;
     vec2 proj_coords = proj_position.xy * 0.5 + 0.5;

     vec2 texel_size = vec2(1.0) /  textureSize(shadow_map, 0);

     float shadow = 0;
     int grid_min = -1;
     int grid_max = 1;

     for (int x = grid_min; x <= grid_max; x++) {
          for (int y = grid_min; y <= grid_max; y++) {

               float shadow_map_depth = texture(shadow_map, proj_coords + vec2(x, y) * texel_size).x;
               float bias = max(0.001 * (1 - dot(light_dir, f_normal)), 0.005);

               shadow += point_depth <= (shadow_map_depth + bias) ? 1.0 : SHADOW_MIN;
          }
     }

     shadow /= pow((grid_max - grid_min) + 1, 2);
     return shadow;
}

// ------

void main() {
//      f_color = vec4((f_normal + 1) / 2, 1.0);

//     float a = uniforms.camera_pos.x;
//     float b = texture(shadow_map, vec2(0, 0)).x;

//     vec3 proj_coords = f_position_light.xyz / f_position_light.w;
//     float point_depth = proj_coords.z;
//     proj_coords = proj_coords * 0.5 + 0.5;
//     float shadow_map_depth = texture(shadow_map, proj_coords.xy).x;
//     float point_depth = proj_coords.z;
//     f_color = vec4(vec3(point_depth), 1.0);

     vec3 light_dir = normalize(uniforms.light.position - f_position);
     vec3 camera_dir = normalize(uniforms.camera_pos - f_position);

     float diffuse_power = max(dot(f_normal, light_dir), 0);
     if (dot(f_normal, camera_dir) < 0) {
          diffuse_power = 0;
     }

     float specular_power = 0;
     if (diffuse_power > 0) {
          vec3 halfway = normalize(light_dir + camera_dir);
          specular_power = max(dot(f_normal, halfway), 0);
          specular_power = pow(specular_power, uniforms.material.shininess);
     }

     vec3 ambient = get_color_from_component(uniforms.material.ambient);
     vec3 diffuse = get_color_from_component(uniforms.material.diffuse);
     vec3 specular = get_color_from_component(uniforms.material.specular);

     vec3 light_emitted = get_color_from_component(uniforms.light.emitted);
     ambient *= light_emitted;
     diffuse *= light_emitted;
     specular *= light_emitted;

     float light_power = get_point_light_power(uniforms.light, f_position);

     get_shadow(vec4(0.0), vec3(0.0));

     float diffuse_shadow = 1; // get_shadow(f_position_light_space, light_dir);
     // convert from [SHADOW_MIN <-> 1.0] to [0.0 <-> 1.0]
     float specular_shadow = 1; // (diffuse_shadow - SHADOW_MIN) / (1 - SHADOW_MIN);

     f_color = vec4(
          ambient * 0.0
          + diffuse * diffuse_power * light_power * diffuse_shadow
          + specular * specular_power * light_power * specular_shadow,
          1.0
     );
}
