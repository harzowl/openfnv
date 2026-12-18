// Precipitation billboard vertex and pixel shaders.
//
// The vertex shader animates each particle seed over the emitter bounds. A
// system with gravity follows a lifetime-cycled ballistic fall with fresh
// box sampling as the standard screen-aligned particle path; otherwise it
// wraps linearly over the emitter bounds with the weather shader's camera-up
// or camera-facing basis. The snow rotation applies when selected. Positions
// and uniforms stay in game space with Z up and are converted to Bevy's Y-up
// frame before the mesh world transform.

import bevy_pbr::render::{
    mesh_functions::{get_world_from_local, mesh_position_local_to_world},
    mesh_view_bindings as view_bindings,
    view_transformations::position_world_to_clip,
};

struct PrecipitationUniform {
    velocity: vec4<f32>,
    bounds_min: vec4<f32>,
    bounds_max: vec4<f32>,
    eye: vec4<f32>,
    params: vec4<f32>,
    cam_up: vec4<f32>,
    cam_right: vec4<f32>,
    ambient: vec4<f32>,
    counts: vec4<f32>,
    gravity: vec4<f32>,
    spawn_origin: vec4<f32>,
    spawn_x: vec4<f32>,
    spawn_y: vec4<f32>,
    spawn_extent: vec4<f32>,
    grow_fade: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> material: PrecipitationUniform;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var base_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var base_sampler: sampler;

struct PrecipitationVertexInput {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) seed: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(5) particle: vec4<f32>,
}

struct PrecipitationVertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) world_position: vec3<f32>,
}

const TAU: f32 = 6.2831855;
const PI: f32 = 3.1415927;

fn wrap_position(seed: vec3<f32>, time: f32) -> vec3<f32> {
    let range = material.bounds_max.xyz - material.bounds_min.xyz;
    let q = (material.velocity.xyz * time + seed - material.bounds_min.xyz) / range;
    let abs_q = abs(q);
    let frac_abs = abs_q - floor(abs_q);
    let sign = select(vec3<f32>(-1.0), vec3<f32>(1.0), q >= vec3<f32>(0.0));
    let signed_frac = sign * frac_abs;
    let displacement = abs(range * signed_frac);
    let low = material.bounds_min.xyz + displacement;
    let high = material.bounds_max.xyz - displacement;
    let positive = material.velocity.xyz > vec3<f32>(0.0);
    return select(high, low, positive);
}

fn particle_scale(age: f32, life: f32) -> f32 {
    let grow_time = material.grow_fade.x;
    let fade_time = material.grow_fade.y;
    let base_scale = material.grow_fade.z;
    var grow_factor = 1.0;
    if (grow_time > 0.0 && age < grow_time) {
        grow_factor = age / grow_time;
    }
    var fade_factor = 1.0;
    let remaining = life - age;
    if (fade_time > 0.0 && remaining < fade_time) {
        fade_factor = remaining / fade_time;
    }
    let ratio = min(grow_factor, fade_factor);
    return max(ratio * (1.0 - base_scale) + base_scale, 0.0001);
}

fn rotate_snow(position: vec3<f32>, seed: vec3<f32>) -> vec3<f32> {
    @if(PRECIP_SNOW) {
        let phase = (material.params.z * material.params.x + seed.x) / TAU + 0.5;
        let theta = fract(phase) * TAU - PI;
        let s = sin(theta);
        let c = cos(theta);
        return vec3<f32>(s * position.x + c * position.z, position.y, -c * position.x + s * position.z);
    }
    @if(!PRECIP_SNOW) {
        return position;
    }
}

fn billboard_offset(wrapped: vec3<f32>, local: vec3<f32>) -> vec3<f32> {
    let d = wrapped - material.eye.xyz;
    @if(PRECIP_BILLBOARD_UP) {
        let length_xy = length(d.xy);
        var right = vec3<f32>(0.0);
        var forward = vec3<f32>(0.0);
        if (length_xy > 0.0) {
            right = vec3<f32>(d.y / length_xy, -d.x / length_xy, 0.0);
            forward = vec3<f32>(-d.x / length_xy, -d.y / length_xy, 0.0);
        }
        let up = vec3<f32>(0.0, 0.0, 1.0);
        return right * local.x + forward * local.y + up * local.z;
    }
    @if(PRECIP_BILLBOARD_FACE) {
        let to_eye = normalize(material.eye.xyz - wrapped);
        let right = normalize(cross(material.cam_up.xyz, to_eye));
        return right * local.x + to_eye * local.y + material.cam_up.xyz * local.z;
    }
    @if(PRECIP_BILLBOARD_SCREEN) {
        return material.cam_right.xyz * local.x + material.cam_up.xyz * local.z;
    }
    @if(!PRECIP_BILLBOARD_UP && !PRECIP_BILLBOARD_FACE && !PRECIP_BILLBOARD_SCREEN) {
        return vec3<f32>(0.0);
    }
}

fn to_bevy(point: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(point.x, point.z, -point.y);
}

@vertex
fn vertex(input: PrecipitationVertexInput) -> PrecipitationVertexOutput {
    var out: PrecipitationVertexOutput;
    out.uv = input.uv;
    out.color = vec4<f32>(1.0, 1.0, 1.0, 0.0);
    if input.particle.x >= material.counts.x {
        out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return out;
    }
    let life = material.params.y;
    let gravity = length(material.gravity.xyz) > 0.0 && life > 0.0;
    var wrapped = input.seed;
    var local = input.position;
    var alpha = 1.0;
    if (gravity) {
        let age = clamp(input.particle.y, 0.0, 1.0) * life;
        let radius_scale = select(1.0, input.particle.z, input.particle.z > 0.0);
        local = local * particle_scale(age, life) * radius_scale;
    } else {
        wrapped = wrap_position(input.seed, material.params.x);
        let range = abs(material.bounds_max.xyz - material.bounds_min.xyz);
        let mid = material.bounds_max.xyz - 0.5 * range;
        let fade = 1.0 - length((mid - wrapped) / range);
        alpha = fade * fade;
    }
    local = rotate_snow(local, input.seed);
    let offset = billboard_offset(wrapped, local);
    let local_bevy = to_bevy(wrapped + offset);
    let world_from_local = get_world_from_local(input.instance_index);
    let world = mesh_position_local_to_world(world_from_local, vec4<f32>(local_bevy, 1.0));
    out.position = position_world_to_clip(world.xyz);
    out.color = vec4<f32>(1.0, 1.0, 1.0, alpha);
    out.world_position = world.xyz;
    return out;
}

@fragment
fn fragment(input: PrecipitationVertexOutput) -> @location(0) vec4<f32> {
    let texture = textureSample(base_texture, base_sampler, input.uv);
    let rgb = clamp(input.color.rgb * texture.rgb + material.ambient.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let alpha = texture.a * input.color.a;
    var color = vec4<f32>(rgb, alpha);
@if(PRECIP_STANDARD) {
    color = apply_distance_fog(color, input.world_position);
}
    return color;
}

@if(PRECIP_STANDARD)
fn apply_distance_fog(color: vec4<f32>, world_position: vec3<f32>) -> vec4<f32> {
    let fog = view_bindings::fog;
    if (fog.directional_light_color.a <= 0.0) {
        return color;
    }
    let distance = length(world_position - view_bindings::view.world_position.xyz);
    let span = max(fog.be.y - fog.be.x, 1e-4);
    let clarity = pow(
        clamp((fog.be.y - distance) / span, 0.0, 1.0),
        max(fog.directional_light_exponent, 0.0),
    );
    return vec4<f32>(mix(color.rgb, fog.base_color.rgb, 1.0 - clarity), color.a);
}
