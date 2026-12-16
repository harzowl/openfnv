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

fn fall_position(seed: vec3<f32>, age: f32) -> vec3<f32> {
    // Approximation: this closed form matches the original semi-implicit
    // gravity-then-position integration for a constant frame step. A variable
    // frame step differs because only the current step is available here.
    // TODO(#372): carry the per-frame integration history if variable-step
    // parity matters.
    let step = material.params.w;
    return seed
        + material.velocity.xyz * age
        + 0.5 * material.gravity.xyz * age * (age + step);
}

// Fresh box samples use a deterministic shader hash instead of the retail
// random stream. The distribution is equivalent, but exact positions per
// spawn are not a retail RNG reproduction.
// TODO(#372): match the retail random sequence if per-spawn parity matters.
fn hash_u32(value: u32) -> u32 {
    var hash = value;
    hash = (hash ^ (hash >> 16u)) * 0x7feb352du;
    hash = (hash ^ (hash >> 15u)) * 0x846ca68bu;
    return hash ^ (hash >> 16u);
}

fn random_unit(particle: u32, cycle: u32, salt: u32) -> f32 {
    let mixed = (particle * 0x9e3779b9u) ^ (cycle * 0x85ebca6bu) ^ salt;
    return f32(hash_u32(mixed) & 0x00ffffffu) / 16777216.0;
}

fn sample_box(particle: u32, cycle: u32) -> vec3<f32> {
    return material.spawn_origin.xyz
        + material.spawn_x.xyz * (random_unit(particle, cycle, 0x9e3779b9u) - 0.5)
        + material.spawn_y.xyz * (random_unit(particle, cycle, 0x85ebca6bu) - 0.5)
        + material.spawn_extent.xyz * (random_unit(particle, cycle, 0xc2b2ae35u) - 0.5);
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
        let t = material.params.x / life + input.particle.y;
        let age = fract(t) * life;
        var spawn = input.seed;
        if (material.spawn_origin.w > 0.5) {
            let particle = u32(input.particle.x + 0.5);
            let cycle = u32(max(floor(t), 0.0));
            spawn = sample_box(particle, cycle);
        }
        wrapped = fall_position(spawn, age);
        local = local * particle_scale(age, life);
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
    return out;
}

@fragment
fn fragment(input: PrecipitationVertexOutput) -> @location(0) vec4<f32> {
    let texture = textureSample(base_texture, base_sampler, input.uv);
    let rgb = clamp(input.color.rgb * texture.rgb + material.ambient.rgb, vec3<f32>(0.0), vec3<f32>(1.0));
    let alpha = texture.a * input.color.a;
    return vec4<f32>(rgb, alpha);
}
