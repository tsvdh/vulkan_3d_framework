#version 460

layout(location = 0) in vec3 position;
layout(location = 2) in mat4 instance_model;

layout(set = 0, binding = 0) uniform ShadowVertexData {
    mat4 mvp_light;
} uniforms;

void main() {
    gl_Position = uniforms.mvp_light * instance_model * vec4(position, 1.0);
}
