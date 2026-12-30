struct T2_ {
    member: vec2<f32>,
    member_1: f32,
    member_2: f32,
    member_3: vec2<f32>,
    member_4: vec2<f32>,
}

struct T3_ {
    member: vec2<f32>,
    member_1: vec2<f32>,
    member_2: f32,
    member_3: f32,
    member_4: vec2<f32>,
}

struct T6_ {
    member: vec2<f32>,
    member_1: vec2<f32>,
    member_2: u32,
    member_3: u32,
    member_4: f32,
    member_5: f32,
    member_6: vec4<f32>,
    member_7: vec4<f32>,
    member_8: f32,
    member_9: f32,
    member_10: f32,
    member_11: f32,
}

struct T8_ {
    member: vec2<f32>,
    member_1: f32,
    member_2: f32,
    member_3: u32,
    member_4: u32,
    member_5: f32,
    member_6: f32,
    member_7: vec4<f32>,
    member_8: u32,
    member_9: u32,
    member_10: vec2<u32>,
}

struct T9_ {
    member: vec2<f32>,
    member_1: vec2<f32>,
    member_2: vec2<f32>,
    member_3: vec2<f32>,
    member_4: vec4<f32>,
    member_5: f32,
    member_6: f32,
    member_7: u32,
    member_8: f32,
}

struct T10_ {
    member: vec2<f32>,
    member_1: vec2<f32>,
    member_2: vec4<f32>,
    member_3: f32,
    member_4: f32,
    member_5: vec2<f32>,
}

struct T19_ {
    member: f32,
    member_1: vec2<f32>,
    member_2: f32,
}

struct T22_ {
    @builtin(position) member: vec4<f32>,
    @location(0) member_1: vec2<f32>,
    @location(1) @interpolate(flat) member_2: u32,
    @location(2) member_3: vec2<f32>,
    @location(3) @interpolate(flat) member_4: vec4<f32>,
}

@group(0) @binding(0)
var<uniform> global: T2_;
@group(0) @binding(1)
var<storage> global_1: array<T3_>;
@group(0) @binding(2)
var<storage> global_2: array<T6_>;
@group(0) @binding(3)
var<storage> global_3: array<vec4<f32>>;
@group(0) @binding(4)
var<storage> global_4: array<T8_>;
@group(0) @binding(5)
var<storage> global_5: array<T9_>;
@group(0) @binding(6)
var<storage> global_6: array<T10_>;
@group(1) @binding(0)
var global_7: texture_2d<f32>;
@group(1) @binding(1)
var global_8: sampler;
@group(1) @binding(2)
var global_9: texture_2d<f32>;

fn function_(param_18: f32) -> f32 {
    let _e7 = (1f / (1f + (0.3275911f * abs(param_18))));
    return (sign(param_18) * (1f - ((((((((((1.0614054f * _e7) - 1.4531521f) * _e7) + 1.4214138f) * _e7) - 0.28449672f) * _e7) + 0.2548296f) * _e7) * exp((-(param_18) * param_18)))));
}

fn function_1(param_19: f32, param_20: f32) -> f32 {
    let _e5 = function_((param_19 / (1.4142135f * param_20)));
    return (0.5f - (0.5f * _e5));
}

fn function_2(param_21: vec2<f32>, param_22: T3_) -> T19_ {
    var local_8: bool;

    let _e3 = (param_21 - param_22.member);
    let _e11 = select(vec2(-1f), vec2(1f), (_e3 >= vec2(0f)));
    let _e17 = ((abs(_e3) - param_22.member_1) + vec2(param_22.member_2));
    let _e28 = min(min(param_22.member_1.x, param_22.member_1.y), min(max(param_22.member_2, 8f), 24f));
    if (_e17.x > 0f) {
        local_8 = (_e17.y > 0f);
    } else {
        local_8 = false;
    }
    let _e38 = local_8;
    if _e38 {
        let _e49 = pow((pow(_e17.x, param_22.member_3) + pow(_e17.y, param_22.member_3)), (1f / param_22.member_3));
        let _e56 = pow((_e17 / vec2(_e49)), vec2((param_22.member_3 - 1f)));
        let _e57 = length(_e56);
        return T19_(((_e49 - param_22.member_2) / _e57), ((_e11 * _e56) / vec2(_e57)), _e28);
    }
    if (_e17.x > _e17.y) {
        return T19_((_e17.x - param_22.member_2), vec2<f32>(_e11.x, 0f), _e28);
    }
    return T19_((_e17.y - param_22.member_2), vec2<f32>(0f, _e11.y), _e28);
}

fn function_3(param_23: vec2<f32>, param_24: T6_) -> T19_ {
    var local_9: T19_;
    var local_10: u32 = 1u;

    let _e5 = global_1[param_24.member_2];
    let _e6 = function_2(param_23, _e5);
    local_9 = _e6;
    loop {
        let _e10 = local_10;
        if (_e10 < param_24.member_3) {
        } else {
            break;
        }
        {
            let _e15 = local_10;
            let _e18 = global_1[(param_24.member_2 + _e15)];
            let _e19 = function_2(param_23, _e18);
            let _e22 = max(param_24.member_4, 0.001f);
            let _e25 = local_9.member;
            let _e34 = clamp((0.5f + ((0.5f * (_e19.member - _e25)) / _e22)), 0f, 1f);
            let _e37 = local_9.member;
            let _e46 = local_9.member_1;
            let _e50 = local_9.member_2;
            local_9 = T19_((mix(_e19.member, _e37, _e34) - ((_e22 * _e34) * (1f - _e34))), mix(_e19.member_1, _e46, _e34), mix(_e19.member_2, _e50, _e34));
        }
        continuing {
            let _e54 = local_10;
            local_10 = (_e54 + 1u);
        }
    }
    let _e56 = local_9;
    return _e56;
}

fn function_4(param_25: f32, param_26: f32) -> f32 {
    let _e9 = clamp((1f - (param_25 / (0.535f * param_26))), 0f, 1f);
    return ((1.484f * param_26) * (1f - sqrt((1f - (_e9 * _e9)))));
}

fn function_5(param_27: vec2<f32>, param_28: f32) -> vec3<f32> {
    let _e4 = global.member;
    let _e12 = max(floor((_e4 / vec2(exp2(floor(param_28))))), vec2(1f));
    let _e16 = ((param_27 * _e12) - vec2(0.5f));
    let _e17 = fract(_e16);
    let _e18 = floor(_e16);
    let _e32 = ((((vec2(1f) - _e17) * (vec2(1f) - _e17)) * (vec2(1f) - _e17)) / vec2(6f));
    let _e46 = (((vec2(4f) - ((6f * _e17) * _e17)) + (((3f * _e17) * _e17) * _e17)) / vec2(6f));
    let _e51 = (((_e17 * _e17) * _e17) / vec2(6f));
    let _e57 = (_e32 + _e46);
    let _e58 = ((((vec2(1f) - _e32) - _e46) - _e51) + _e51);
    let _e64 = (((_e18 - vec2(0.5f)) + (_e46 / _e57)) / _e12);
    let _e70 = (((_e18 + vec2(1.5f)) + (_e51 / _e58)) / _e12);
    let _e71 = floor(param_28);
    let _e74 = textureSampleLevel(global_7, global_8, _e64, _e71);
    let _e83 = textureSampleLevel(global_7, global_8, vec2<f32>(_e70.x, _e64.y), _e71);
    let _e95 = textureSampleLevel(global_7, global_8, vec2<f32>(_e64.x, _e70.y), _e71);
    let _e101 = textureSampleLevel(global_7, global_8, _e70, _e71);
    return ((((_e74.xyz * _e57.x) + (_e83.xyz * _e58.x)) * _e57.y) + (((_e95.xyz * _e57.x) + (_e101.xyz * _e58.x)) * _e58.y));
}

fn function_6(param_29: vec2<f32>, param_30: f32) -> vec3<f32> {
    let _e4 = global.member_1;
    let _e8 = global.member;
    let _e9 = ((param_29 * _e4) / _e8);
    let _e17 = global.member_2;
    let _e21 = clamp(log2((max(param_30, 0.001f) / 0.763f)), 0f, (_e17 - 1f));
    if (_e21 < 1f) {
        let _e27 = textureSampleLevel(global_7, global_8, _e9, 0f);
        let _e30 = function_5(_e9, 1f);
        return mix(_e27.xyz, _e30, _e21);
    }
    let _e33 = function_5(_e9, floor(_e21));
    let _e39 = global.member_2;
    let _e43 = function_5(_e9, min((floor(_e21) + 1f), (_e39 - 1f)));
    return mix(_e33, _e43, fract(_e21));
}

fn function_7(param_31: vec3<f32>, param_32: f32) -> vec3<f32> {
    return (((mix(vec3(dot(param_31, vec3<f32>(0.2126f, 0.7152f, 0.0722f))), param_31, 0.93f) * 1.08f) + vec3(0.028f)) + vec3(param_32));
}

fn function_8(param_33: vec2<f32>, param_34: T6_) -> f32 {
    let _e10 = ((param_33 - param_34.member_6.xy) / vec2(max(param_34.member_6.z, 0.001f)));
    return (param_34.member_6.w * exp(-(dot(_e10, _e10))));
}

fn function_9(param_35: u32) -> vec2<f32> {
    return vec2<f32>(f32((param_35 & 1u)), f32((param_35 >> 1u)));
}

fn function_10(param_36: vec2<f32>) -> vec4<f32> {
    let _e3 = global.member_1;
    let _e7 = global.member;
    let _e8 = ((param_36 * _e3) / _e7);
    return vec4<f32>(((_e8.x * 2f) - 1f), (1f - (_e8.y * 2f)), 0f, 1f);
}

fn function_11(param_37: vec4<f32>, param_38: vec2<f32>, param_39: f32) -> vec4<f32> {
    if (param_37.w > 0f) {
        return param_37;
    }
    let _e8 = global.member_1;
    let _e13 = global.member_2;
    let _e22 = global.member_1;
    let _e26 = global.member;
    let _e28 = textureSampleLevel(global_7, global_8, ((param_38 * _e22) / _e26), clamp(log2((param_39 * _e8)), 0f, (_e13 - 1f)));
    let _e31 = function_7(_e28.xyz, 0f);
    return vec4<f32>(vec3((1f - smoothstep(0.3f, 0.36f, dot(_e31, vec3<f32>(0.2126f, 0.7152f, 0.0722f))))), 1f);
}

@vertex
fn vs_full(@builtin(vertex_index) param: u32) -> T22_ {
    let _e1 = function_9(param);
    let _e17 = global.member;
    let _e21 = global.member_1;
    return T22_(vec4<f32>(((_e1.x * 2f) - 1f), (1f - (_e1.y * 2f)), 0f, 1f), ((_e1 * _e17) / vec2(_e21)), 0u, _e1, vec4(0f));
}

@fragment
fn fs_blit(param_1: T22_) -> @location(0) vec4<f32> {
    let _e5 = textureSampleLevel(global_7, global_8, param_1.member_3, 0f);
    return _e5;
}

@fragment
fn fs_down(param_2: T22_) -> @location(0) vec4<f32> {
    let _e2 = textureDimensions(global_7);
    let _e6 = (vec2(1f) / vec2<f32>(_e2));
    let _e16 = textureSampleLevel(global_7, global_8, (param_2.member_3 + (_e6 * vec2<f32>(-1f, -1f))), 0f);
    let _e26 = textureSampleLevel(global_7, global_8, (param_2.member_3 + (_e6 * vec2<f32>(1f, -1f))), 0f);
    let _e37 = textureSampleLevel(global_7, global_8, (param_2.member_3 + (_e6 * vec2<f32>(-1f, 1f))), 0f);
    let _e48 = textureSampleLevel(global_7, global_8, (param_2.member_3 + (_e6 * vec2<f32>(1f, 1f))), 0f);
    return (0.25f * (((_e16 + _e26) + _e37) + _e48));
}

@vertex
fn vs_shadow(@builtin(vertex_index) param_3: u32, @builtin(instance_index) param_4: u32) -> T22_ {
    let _e4 = global_2[param_4];
    let _e15 = function_9(param_3);
    let _e16 = mix((_e4.member - vec2<f32>(26f, 20f)), (_e4.member_1 + vec2<f32>(26f, 52f)), _e15);
    let _e17 = function_10(_e16);
    return T22_(_e17, _e16, param_4, vec2(0f), vec4(0f));
}

@fragment
fn fs_shadow(param_5: T22_) -> @location(0) vec4<f32> {
    let _e4 = global_2[param_5.member_2];
    let _e10 = function_3((param_5.member_1 - vec2<f32>(0f, 4f)), _e4);
    let _e13 = function_1(_e10.member, 6f);
    let _e21 = function_3((param_5.member_1 - vec2<f32>(0f, 27f)), _e4);
    let _e26 = function_1((_e21.member + 5f), 8f);
    return vec4<f32>(0f, 0f, 0f, ((((0.03f * _e13) + (0.115f * _e26)) * _e4.member_9) * _e4.member_11));
}

@vertex
fn vs_glass(@builtin(vertex_index) param_6: u32, @builtin(instance_index) param_7: u32) -> T22_ {
    let _e4 = global_2[param_7];
    let _e7 = function_9(param_6);
    let _e8 = mix(_e4.member, _e4.member_1, _e7);
    let _e9 = function_10(_e8);
    return T22_(_e9, _e8, param_7, vec2(0f), vec4(0f));
}

@fragment
fn fs_glass(param_8: T22_) -> @location(0) vec4<f32> {
    var local: vec3<f32> = vec3(0f);
    var local_1: i32 = 0i;

    let _e4 = global_2[param_8.member_2];
    let _e6 = function_3(param_8.member_1, _e4);
    let _e10 = global.member_1;
    let _e16 = clamp((0.5f - (_e6.member * _e10)), 0f, 1f);
    if (_e16 <= 0f) {
        discard;
    }
    let _e20 = length(_e6.member_1);
    let _e25 = (_e6.member_1 / vec2(max(_e20, 0.0001f)));
    let _e29 = max(-(_e6.member), 0f);
    let _e41 = global.member_1;
    let _e45 = global.member;
    let _e48 = textureSampleLevel(global_7, global_8, ((param_8.member_1 * _e41) / _e45), 0f);
    let _e59 = select(1i, 6i, (_e29 < (0.535f * _e6.member_2)));
    loop {
        let _e62 = local_1;
        if (_e62 < _e59) {
        } else {
            break;
        }
        {
            let _e64 = local_1;
            let _e74 = global.member_1;
            let _e82 = max((_e29 + select(0f, ((((f32(_e64) + 0.5f) / f32(_e59)) - 0.5f) / _e74), (_e59 > 1i))), 0f);
            let _e83 = local;
            let _e87 = function_4(_e82, _e6.member_2);
            let _e95 = global.member_1;
            let _e97 = function_6((param_8.member_1 - (_e25 * ((_e82 - _e29) + (_e87 * ((min(_e20, 1f) * _e4.member_10) * _e4.member_11))))), (_e4.member_5 * _e95));
            local = (_e83 + _e97);
        }
        continuing {
            let _e100 = local_1;
            local_1 = (_e100 + 1i);
        }
    }
    let _e102 = local;
    let _e107 = function_7((_e102 / vec3(f32(_e59))), _e4.member_8);
    local = _e107;
    let _e108 = local;
    local = mix(_e108, _e4.member_7.xyz, (_e4.member_7.w * mix(0.62f, 1f, smoothstep(0f, (0.535f * _e6.member_2), _e29))));
    let _e123 = local;
    let _e124 = local;
    let _e129 = function_8(param_8.member_1, _e4);
    local = (_e123 + ((vec3(1f) - _e124) * _e129));
    let _e134 = global.member_1;
    let _e138 = max(0.4f, (0.85f / _e134));
    let _e143 = exp((-((_e29 * _e29)) / (_e138 * _e138)));
    let _e146 = global.member_3;
    let _e150 = pow(abs(dot(_e25, _e146)), 5f);
    let _e164 = local;
    local = (_e164 * (1f - ((0.16f * _e143) * (1f - _e150))));
    let _e173 = local;
    local = (vec3(1f) - ((vec3(1f) - min(_e173, vec3(1f))) * (1f - (((_e143 * (0.03f + (0.8f * _e150))) + ((0.14f * _e150) * exp((-(_e29) / 1.7f)))) * min(_e20, 1f)))));
    let _e189 = local;
    return vec4<f32>(mix(_e48.xyz, _e189, _e4.member_11), _e16);
}

@vertex
fn vs_icon(@builtin(vertex_index) param_9: u32, @builtin(instance_index) param_10: u32) -> T22_ {
    let _e4 = global_4[param_10];
    let _e6 = function_9(param_9);
    let _e24 = (_e4.member + (((_e6 * 2f) - vec2(1f)) * ((((_e4.member_1 * 0.75f) + _e4.member_5) + (3f * _e4.member_2)) + 1f)));
    let _e25 = function_10(_e24);
    let _e31 = function_11(_e4.member_7, _e4.member, _e4.member_1);
    return T22_(_e25, _e24, param_10, vec2(0f), _e31);
}

@fragment
fn fs_icon(param_11: T22_) -> @location(0) vec4<f32> {
    var local_2: f32 = 1000000000f;
    var local_3: bool = false;
    var local_4: u32;
    var local_5: bool;
    var local_6: f32 = 0f;

    let _e4 = global_4[param_11.member_2];
    let _e12 = ((param_11.member_1 - _e4.member) / vec2((0.5f * _e4.member_1)));
    local_4 = _e4.member_3;
    loop {
        let _e19 = local_4;
        if (_e19 < (_e4.member_3 + _e4.member_4)) {
        } else {
            break;
        }
        {
            let _e25 = local_4;
            let _e27 = global_3[_e25];
            let _e28 = _e27.xy;
            let _e30 = local_4;
            let _e32 = global_3[_e30];
            let _e34 = (_e32.zw - _e28);
            let _e35 = (_e12 - _e28);
            let _e45 = (_e35 - (_e34 * clamp((dot(_e35, _e34) / max(dot(_e34, _e34), 0.000000001f)), 0f, 1f)));
            let _e46 = local_2;
            local_2 = min(_e46, dot(_e45, _e45));
            let _e53 = local_4;
            let _e56 = global_3[_e53].w;
            if ((_e28.y > _e12.y) != (_e56 > _e12.y)) {
                local_5 = (_e12.x < (((_e34.x * (_e12.y - _e28.y)) / _e34.y) + _e28.x));
            } else {
                local_5 = false;
            }
            let _e74 = local_5;
            if _e74 {
                let _e75 = local_3;
                local_3 = !(_e75);
            }
        }
        continuing {
            let _e78 = local_4;
            local_4 = (_e78 + 1u);
        }
    }
    let _e80 = local_2;
    let _e85 = ((sqrt(_e80) * 0.5f) * _e4.member_1);
    let _e88 = (0.5f * _e4.member_5);
    let _e92 = global.member_1;
    let _e95 = max(_e4.member_2, (0.36f / _e92));
    if (_e4.member_9 == 1u) {
        let _e102 = local_3;
        let _e105 = function_1((select(_e85, -(_e85), _e102) - _e88), _e95);
        local_6 = _e105;
    } else {
        let _e107 = function_1((_e85 - _e88), _e95);
        let _e109 = function_1((_e85 + _e88), _e95);
        local_6 = (_e107 - _e109);
    }
    let _e111 = local_6;
    local_6 = (_e111 * _e4.member_6);
    if (_e4.member_8 < arrayLength((&global_2))) {
        let _e118 = local_6;
        let _e123 = global_2[_e4.member_8];
        let _e124 = function_8(param_11.member_1, _e123);
        local_6 = (_e118 * (1f - (0.6f * _e124)));
    }
    let _e134 = local_6;
    return vec4<f32>(param_11.member_4.xyz, (param_11.member_4.w * _e134));
}

@vertex
fn vs_label(@builtin(vertex_index) param_12: u32, @builtin(instance_index) param_13: u32) -> T22_ {
    let _e4 = global_5[param_13];
    let _e5 = function_9(param_12);
    let _e8 = mix(_e4.member, _e4.member_1, _e5);
    let _e9 = function_10(_e8);
    let _e24 = function_11(_e4.member_4, (0.5f * (_e4.member + _e4.member_1)), (_e4.member_1.y - _e4.member.y));
    return T22_(_e9, _e8, param_13, mix(_e4.member_2, _e4.member_3, _e5), _e24);
}

@fragment
fn fs_label(param_14: T22_) -> @location(0) vec4<f32> {
    var local_7: f32;

    let _e4 = global_5[param_14.member_2];
    let _e8 = global.member_1;
    let _e22 = textureSampleLevel(global_9, global_8, param_14.member_3, log2(max((_e4.member_8 / _e8), max(((_e4.member_5 * _e4.member_8) * 1.4f), 1f))));
    local_7 = (_e22.x * _e4.member_6);
    if (_e4.member_7 < arrayLength((&global_2))) {
        let _e31 = local_7;
        let _e36 = global_2[_e4.member_7];
        let _e37 = function_8(param_14.member_1, _e36);
        local_7 = (_e31 * (1f - (0.6f * _e37)));
    }
    let _e47 = local_7;
    return vec4<f32>(param_14.member_4.xyz, (param_14.member_4.w * _e47));
}

@vertex
fn vs_solid(@builtin(vertex_index) param_15: u32, @builtin(instance_index) param_16: u32) -> T22_ {
    let _e4 = global_6[param_16];
    let _e6 = function_9(param_15);
    let _e22 = (_e4.member + (((_e6 * 2f) - vec2(1f)) * ((_e4.member_1 + vec2((3f * _e4.member_4))) + vec2(1f))));
    let _e23 = function_10(_e22);
    return T22_(_e23, _e22, param_16, vec2(0f), vec4(0f));
}

@fragment
fn fs_solid(param_17: T22_) -> @location(0) vec4<f32> {
    let _e4 = global_6[param_17.member_2];
    let _e13 = function_2(param_17.member_1, T3_(_e4.member, _e4.member_1, _e4.member_3, 2f, vec2(0f)));
    let _e22 = global.member_1;
    let _e26 = function_1(_e13.member, max(_e4.member_4, (0.36f / _e22)));
    return vec4<f32>(_e4.member_2.xyz, (_e4.member_2.w * _e26));
}
