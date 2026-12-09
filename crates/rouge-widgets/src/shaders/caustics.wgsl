const SETTLE: f32 = 0.16;
const STIR: f32 = 0.9;
const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
}

fn aurora(x: f32, primary: vec3<f32>, secondary: vec3<f32>) -> vec3<f32> {
    let a = to_linear(primary);
    let b = to_linear(secondary);
    let mid = mix(a, b, 0.44);
    let violet = mix(
        b,
        vec3<f32>(b.b * 0.72 + b.r * 0.28, b.g * 0.82, max(b.b, b.g) * 1.06),
        0.55,
    );
    let tail = mix(a, b, 0.22);
    var c = mix(a, mid, smoothstep(0.0, 0.31, x));
    c = mix(c, b, smoothstep(0.18, 0.58, x));
    c = mix(c, violet, smoothstep(0.46, 0.82, x));
    return mix(c, tail, smoothstep(0.72, 1.03, x));
}

fn eval_world_shafts(p: vec2<f32>, z: f32, t: f32) -> vec2<f32> {
    let q1 = 0.766 * p.x - 0.643 * p.y;
    let l1 = 0.643 * p.x + 0.766 * p.y;
    let q2 = 0.866 * p.x - 0.500 * p.y;
    let l2 = 0.500 * p.x + 0.866 * p.y;
    let q3 = 0.643 * p.x - 0.766 * p.y;
    let l3 = 0.766 * p.x + 0.643 * p.y;

    let sway1 = 13.0 * sin(0.015 * q1 + 0.011 * l1 - 0.64 * t)
        + 7.5 * sin(0.025 * q2 - 0.013 * l2 + 0.86 * t + 1.2);
    let sway2 = 10.5 * sin(0.020 * q2 + 0.012 * l2 + 0.74 * t - 0.8)
        + 6.5 * sin(0.029 * q1 + 0.014 * l1 - 0.96 * t + 2.5);

    let depth_t = smoothstep(0.0, 6.0, z);

    let a1 = 0.048 * (q1 + sway1) + 0.009 * l1;
    let raw1 = 0.5 + 0.34 * sin(a1 - 0.78 * t + 0.4) + 0.24 * sin(a1 * 1.47 + 0.64 * t + 2.1);
    let beam1 = pow(clamp(raw1, 0.0, 1.0), mix(2.70, 1.55, depth_t)) * exp(-z * 0.27);

    let a2 = 0.072 * (q2 + 0.85 * sway2) - 0.011 * l2;
    let raw2 = 0.5 + 0.32 * sin(a2 + 0.88 * t + 1.5) + 0.26 * sin(a2 * 1.38 - 0.76 * t - 0.7);
    let beam2 = pow(clamp(raw2, 0.0, 1.0), mix(3.90, 2.00, depth_t)) * exp(-z * 0.34);

    let a3 = 0.102 * (q3 + 0.72 * sway1 - 0.45 * sway2) + 0.012 * l3;
    let raw3 = 0.5 + 0.31 * sin(a3 - 0.95 * t + 3.2) + 0.27 * sin(a3 * 1.29 + 0.84 * t - 1.9);
    let beam3 = pow(clamp(raw3, 0.0, 1.0), mix(5.20, 2.50, depth_t)) * exp(-z * 0.46);

    let shaft_body = 0.62 * beam1 + 0.46 * beam2 + 0.20 * beam3;
    let cross = beam1 * beam2 * 1.95 + (beam1 + beam2) * beam3 * 1.15;
    let caustic_core = pow(clamp(cross + 0.18 * pow(beam2, 1.8), 0.0, 1.6), 0.90);
    return vec2<f32>(shaft_body, caustic_core);
}

fn effect(in: EffectInput) -> vec4<f32> {
    let clock = param(0).x;
    let reach = max(param(0).y, 1.0);
    let glow = param(0).z;
    let lines = param(0).w;
    let d = in.distance;
    if (d <= -1.15 || d >= reach) {
        return vec4<f32>(0.0);
    }

    let primary = param(1).rgb;
    let since = param(2).x;
    let leaving = param(2).y > 0.5;
    let drift = param(2).z;
    let rise = max(param(2).w, 1e-4);
    let ebb = max(param(3).x, 1e-4);
    let secondary = param(3).yzw;

    var level = 1.0;
    var stir = STIR;
    var entry = 1.0;
    if (leaving) {
        level = 1.0 - smoothstep(0.0, 1.0, clock / ebb);
    } else {
        let p = clamp(clock / rise, 0.0, 1.0);
        level = 1.0 - (1.0 - p) * (1.0 - p) * (1.0 - p);
        stir = STIR * (1.0 - exp(-clock / SETTLE));
        entry = 1.0 - (1.0 - p) * (1.0 - p);
    }
    if (level <= 0.001) {
        return vec4<f32>(0.0);
    }

    let t = stir + drift * (clock + since);
    let p = in.local;
    let z = max(d, 0.0);
    let reach_scale = 8.0 / reach;
    let zs = z * reach_scale;

    let backdrop = sample_backdrop(p).rgb;
    let dark = 1.0 - smoothstep(0.28, 0.68, dot(backdrop, LUMA));

    let tide = 0.50
        + 0.28 * sin(0.017 * p.x - 0.013 * p.y - 0.52 * t + 0.6)
        + 0.22 * sin(0.025 * p.x + 0.019 * p.y + 0.44 * t - 1.5);
    let collar_spread = mix(1.45, 2.00, tide) * mix(0.60, 1.0, level) / reach_scale;
    let collar = exp(-0.5 * z * z / (collar_spread * collar_spread));
    let taper = 1.0 - smoothstep(reach * 0.64, reach, z);
    let coverage = smoothstep(-0.5, 0.5, d);
    let env = taper * coverage * level;

    let disp = 0.46 + 0.16 * zs;
    let disp_vec = vec2<f32>(0.766, -0.643) * disp;
    let sa = eval_world_shafts(p - disp_vec, zs, t);
    let sb = eval_world_shafts(p, zs, t);
    let sc = eval_world_shafts(p + disp_vec, zs, t);

    let pool1 = 0.5 + 0.5 * sin(0.011 * p.x - 0.008 * p.y - 0.42 * t + 0.5);
    let pool2 = 0.5 + 0.5 * sin(0.016 * p.x + 0.012 * p.y + 0.35 * t - 1.4);
    let pools = 0.20 + 0.80 * smoothstep(0.22, 0.88, 0.60 * pool1 + 0.40 * pool2);

    let ripple_dist = length(p - 0.5 * in.size);
    let wave_front = entry * (length(in.size) * 0.72);
    let entry_pulse = exp(-0.5 * pow((ripple_dist - wave_front) / 48.0, 2.0))
        * (1.0 - smoothstep(0.55, 1.0, entry));
    let focus_mask = clamp(pools + 0.70 * entry_pulse, 0.0, 1.40);

    let hue = in.uv.x + 0.055 * sin(0.014 * p.x - 0.018 * p.y - 0.30 * t) + 0.032 * sin(0.24 * t);
    let water_lin = aurora(hue, primary, secondary);
    let col_a = aurora(hue - 0.24, primary, secondary);
    let col_c = aurora(hue + 0.24, primary, secondary);

    let shaft_density = (0.28 * sa.x + 0.44 * sb.x + 0.28 * sc.x) * focus_mask;
    let shaft_reach = clamp(shaft_density * mix(1.06, 1.08, dark), 0.0, 1.18);
    let glow_alpha = min(
        0.92,
        glow * (0.48 * collar * mix(0.88, 1.08, tide) + 0.68 * shaft_reach),
    ) * env;

    let shaft_col = (col_a * sa.x + water_lin * (1.20 * sb.x) + col_c * sc.x)
        / max(1e-3, sa.x + 1.20 * sb.x + sc.x);
    let base_col = mix(water_lin, shaft_col, smoothstep(0.25, 2.8, zs));

    let caustic_m = (0.24 * sa.y + 0.52 * sb.y + 0.24 * sc.y) * focus_mask * lines * level * env;
    let caustic_col = (col_a * sa.y + water_lin * (1.20 * sb.y) + col_c * sc.y)
        / max(1e-3, sa.y + 1.20 * sb.y + sc.y);

    let bezel_d = d + 0.35;
    let bezel_w = 0.52;
    let bezel_mask = (0.32 / bezel_w)
        * exp(-0.5 * (bezel_d * bezel_d) / (bezel_w * bezel_w))
        * smoothstep(-1.15, -0.65, d);
    let s0 = eval_world_shafts(p, 0.0, t);
    let bezel_glint = bezel_mask
        * clamp(0.72 * s0.y + 0.48 * entry_pulse, 0.0, 1.00)
        * pools
        * lines
        * level
        * level;

    let luma_b = dot(base_col, LUMA);
    let base_rich = max(vec3<f32>(0.0), mix(vec3<f32>(luma_b), base_col, 1.32));

    let dark_core = mix(caustic_col * 1.78, vec3<f32>(0.93, 1.0, 0.99), 0.28);
    let dark_bezel = mix(water_lin * 1.60, vec3<f32>(0.95, 1.0, 0.99), 0.40);
    let dark_add = dark_core * (0.58 * caustic_m) + dark_bezel * (0.36 * bezel_glint);
    let dark_a = clamp(glow_alpha + 0.26 * caustic_m + 0.32 * bezel_glint, 0.0, 0.96);
    let dark_unprem = (base_col * glow_alpha + dark_add) / max(dark_a, 1e-4);
    let dark_filmic = dark_unprem / (1.0 + 0.28 * max(dark_unprem - 0.68, vec3<f32>(0.0)));
    let dark_out = vec4<f32>(to_srgb(clamp(dark_filmic, vec3<f32>(0.0), vec3<f32>(1.0))) * dark_a, dark_a);

    let shaft_rich = mix(base_col, base_rich * 0.80, clamp(0.58 * shaft_reach, 0.0, 0.85));
    let spine_col = mix(caustic_col * 1.42, vec3<f32>(0.95, 1.0, 0.99), 0.60);
    let light_bezel = mix(water_lin * 1.16, vec3<f32>(0.98, 1.0, 0.99), 0.80);
    let w_core = min(0.70, 0.72 * caustic_m);
    let water_lit = mix(shaft_rich, spine_col, w_core);
    let light_total_a = clamp(glow_alpha + 0.10 * w_core, 0.0, 0.94);
    let b_a = clamp(0.56 * bezel_glint, 0.0, 0.74);
    let light_a = light_total_a + b_a * (1.0 - light_total_a);
    let light_lin = (water_lit * light_total_a * (1.0 - b_a) + light_bezel * b_a) / max(light_a, 1e-4);
    let light_out = vec4<f32>(to_srgb(clamp(light_lin, vec3<f32>(0.0), vec3<f32>(1.0))) * light_a, light_a);

    return mix(light_out, dark_out, dark);
}
