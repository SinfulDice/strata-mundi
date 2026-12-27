struct Camera {
    view_proj: mat4x4<f32>,
    options: vec4<f32>,
};

@group(0) @binding(0) var<uniform> camera: Camera;

struct Point {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_main(@location(0) position: vec3<f32>, @location(1) color: vec4<f32>) -> Point {
    return Point(camera.view_proj * vec4<f32>(position, 1.0), color);
}

@fragment
fn fs_main(point: Point) -> @location(0) vec4<f32> {
    return point.color;
}
