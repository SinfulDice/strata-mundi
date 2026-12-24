// Creatures: the cubes of a rig at rest, put in place by the matrix of their bone, turned
// to the creature's yaw and moved to its feet (relative to the camera). Lit by their cell
// and fogged like blocks (`light.wgsl`).

// Bone matrices of the image, row by row.
@group(2) @binding(0) var<storage, read> bones: array<mat3x4<f32>>;
@group(2) @binding(1) var skins: texture_2d<f32>;
@group(2) @binding(2) var skin_sampler: sampler;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) bone: u32,
    @location(4) feet: vec3<f32>,
    @location(5) first_bone: u32,
    // Sine and cosine of the yaw.
    @location(6) facing: vec2<f32>,
    @location(7) light: vec2<f32>,
    @location(8) skin: vec4<f32>,
    @location(9) flash: f32,
    // Its size over that of its model. Not in the bones: they only turn the normals.
    @location(10) scale: f32,
    // Of what is worn: multiplies its colours, but those with alpha 254.
    @location(11) tint: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) relative: vec3<f32>,
    @location(2) @interpolate(flat) shade: f32,
    @location(3) @interpolate(flat) light: vec2<f32>,
    @location(4) @interpolate(flat) flash: f32,
    @location(5) @interpolate(flat) tint: vec3<f32>,
};

// The front (-Z) towards the yaw: (0, -1) becomes (sin, -cos).
fn turned(v: vec3<f32>, facing: vec2<f32>) -> vec3<f32> {
    return vec3<f32>(v.x * facing.y - v.z * facing.x, v.y, v.x * facing.x + v.z * facing.y);
}

// The light of block faces (top 1, bottom 0.5, north and south 0.8, east and west 0.6),
// blended for the directions in between.
fn face_shade(normal: vec3<f32>) -> f32 {
    let part = normal * normal;
    return part.x * 0.6 + part.y * select(0.5, 1.0, normal.y > 0.0) + part.z * 0.8;
}

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    let bone = bones[in.first_bone + in.bone];
    let place = vec4<f32>(in.position, 1.0) * bone;
    let normal = vec4<f32>(in.normal, 0.0) * bone;
    var out: VertexOutput;
    out.relative = in.feet + turned(place * in.scale, in.facing);
    out.clip = camera.view_proj * vec4<f32>(out.relative, 1.0);
    out.uv = in.skin.xy + in.uv * in.skin.zw;
    out.shade = face_shade(turned(normal, in.facing));
    out.light = in.light;
    out.flash = in.flash;
    out.tint = in.tint;
    return out;
}

// The one alpha of the pixels that keep their colour, as in `rig::draw`.
const UNTINTED_ALPHA: f32 = 254.0;
const HURT: vec3<f32> = vec3<f32>(0.8, 0.02, 0.02);

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let texel = textureSampleLevel(skins, skin_sampler, in.uv, 0.0);
    if texel.a < 0.5 {
        discard;
    }
    let tint = select(vec3<f32>(1.0), in.tint, abs(texel.a * 255.0 - UNTINTED_ALPHA) > 0.5);
    let painted = mix(texel.rgb * tint, HURT, in.flash * 0.55);
    let color = painted * in.shade * light_color(in.light.x, with_held(in.light.y, in.relative));
    return vec4<f32>(fogged(color, in.relative), 1.0);
}
