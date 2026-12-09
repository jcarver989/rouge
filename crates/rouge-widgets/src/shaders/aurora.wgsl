const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
const SUN_DIR: vec2<f32> = vec2<f32>(-0.6, -0.8);
const SHADOW_OFFSET: vec2<f32> = vec2<f32>(0.55, 1.65);

const DARK_CORE: f32 = 0.054;
const DARK_WIDE: f32 = 0.015;
const DARK_BEVEL: f32 = 0.22;
const DARK_INNER: f32 = 0.014;
const DARK_RIM_MIN: f32 = 0.30;
const DARK_RIM_MAX: f32 = 0.78;

const LIGHT_CORE: f32 = 0.14;
const LIGHT_WIDE: f32 = 0.042;
const LIGHT_SHADOW: f32 = 0.068;
const LIGHT_RIM_MIN: f32 = 0.34;
const LIGHT_RIM_MAX: f32 = 0.74;

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
}

fn cbrt_pos(x: f32) -> f32 {
    return pow(max(x, 0.0), 1.0 / 3.0);
}

fn linear_to_oklab(c: vec3<f32>) -> vec3<f32> {
    let l = cbrt_pos(0.4122214708 * c.r + 0.5363325363 * c.g + 0.0514459929 * c.b);
    let m = cbrt_pos(0.2119034982 * c.r + 0.6806995451 * c.g + 0.1073969566 * c.b);
    let s = cbrt_pos(0.0883024619 * c.r + 0.2817188376 * c.g + 0.6299787005 * c.b);
    return vec3<f32>(
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    );
}

fn oklab_to_linear(c: vec3<f32>) -> vec3<f32> {
    let l_ = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z;
    let m_ = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;
    let s_ = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z;
    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;
    return max(
        vec3<f32>(
            4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
            -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
            -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
        ),
        vec3<f32>(0.0),
    );
}

fn mix_oklab(a: vec3<f32>, b: vec3<f32>, t: f32) -> vec3<f32> {
    return oklab_to_linear(mix(linear_to_oklab(a), linear_to_oklab(b), t));
}

fn dither(at: vec2<f32>) -> f32 {
    let n = fract(52.9829189 * fract(dot(at, vec2<f32>(0.06711056, 0.00583715))));
    return (n - 0.5) / 255.0;
}

fn effect(in: EffectInput) -> vec4<f32> {
    let grad = vec2<f32>(dpdx(in.distance), dpdy(in.distance));
    let normal = grad / max(length(grad), 1e-4);

    let clock = param(0).x;
    let reach = max(param(0).y, 1.0);
    let light = param(0).z;
    let ring = param(0).w;
    let border = param(1).w;

    let d = in.distance - border;
    let inner_bound = max(border + 1.5, 2.25);
    let d_shadow = shape_sdf(in.local - SHADOW_OFFSET) - border;
    if (d <= -inner_bound || (d >= reach + ring && d_shadow >= reach + ring)) {
        return vec4<f32>(0.0);
    }

    let primary = param(1).rgb;
    let since = param(2).x;
    let leaving = param(2).y > 0.5;
    let drift = param(2).z;
    let rise = max(param(2).w, 1e-4);
    let ebb = max(param(3).x, 1e-4);
    let secondary = param(3).yzw;

    let sun_facing = clamp(dot(normal, SUN_DIR) * 0.5 + 0.5, 0.0, 1.0);

    var level = 1.0;
    if (leaving) {
        level = 1.0 - smoothstep(0.0, 1.0, clock / ebb);
    } else {
        let p = clamp(clock / rise, 0.0, 1.0);
        let sweep = clamp(p * 1.32 - (1.0 - sun_facing) * 0.32, 0.0, 1.0);
        level = 1.0 - (1.0 - sweep) * (1.0 - sweep) * (1.0 - sweep);
    }
    if (level <= 0.001) {
        return vec4<f32>(0.0);
    }

    let t = drift * (clock + since);
    let rel = in.local - 0.5 * in.size;
    let w1 = 0.5 + 0.5 * sin(rel.x * 0.015 + rel.y * 0.011 + 1.4 * t + 0.5);
    let w2 = 0.5 + 0.5 * cos(rel.x * 0.024 - rel.y * 0.018 - 1.05 * t + 1.9);
    let water_mix = smoothstep(0.12, 0.88, 0.62 * w1 + 0.38 * w2);
    let caustic_mod = 0.58 + 0.42 * (0.55 * w1 + 0.45 * w2);

    let a_lin = to_linear(primary);
    let b_lin = to_linear(secondary);
    let hue = mix_oklab(a_lin, b_lin, water_mix * 0.65);
    let glint = mix(hue, vec3<f32>(1.0), 0.42);

    let backdrop = sample_backdrop(in.local).rgb;
    let back_lin = to_linear(backdrop);
    let page_at = in.local + normal * max(2.0 - d, 0.0);
    let page_luma = dot(sample_backdrop(page_at).rgb, LUMA);
    let dark = 1.0 - smoothstep(0.22, 0.72, page_luma);

    let out_mask = smoothstep(-0.25, 0.25, d);
    let past = max(d, 0.0);
    let core_fall = exp(-past / 1.9) * (1.0 - smoothstep(0.45 * reach, reach, past));
    let wide_spread = max(0.32 * reach, 1.5);
    let wide_fall = exp(-past / wide_spread) * (1.0 - smoothstep(0.62 * reach, reach, past));

    let asym_core = mix(0.82, 1.18, sun_facing);
    let asym_wide = mix(1.18, 0.76, sun_facing);

    let shadow_past = max(d_shadow, 0.0);
    let shadow_spread = max(0.36 * reach, 2.0);
    let shadow_fall = exp(-shadow_past / shadow_spread)
        * (1.0 - smoothstep(0.65 * reach, reach, shadow_past))
        * smoothstep(-0.2, 0.5, d);

    let has_border = step(0.1, border);
    let on_border = smoothstep(-border - 0.25, -border + 0.3, d) * (1.0 - smoothstep(-0.15, 0.35, d));
    let inner_lip = has_border
        * smoothstep(-border - 1.5, -border - 0.35, d)
        * (1.0 - smoothstep(-border - 0.15, -border + 0.2, d));
    let sun_glint = pow(sun_facing, 2.4);

    let bare_band = smoothstep(-0.35, 0.15, d) * (1.0 - smoothstep(max(ring - 0.15, 0.1), ring + 0.65, d));
    let bare_rim = (1.0 - has_border) * bare_band * step(0.05, ring);

    let bevel_dark = has_border * on_border * sun_glint * DARK_BEVEL * light * level;
    let inner_dark = inner_lip * sun_glint * DARK_INNER * light * level;
    let core_dark = out_mask * core_fall * asym_core * DARK_CORE * caustic_mod * light * level;
    let wide_dark = out_mask * wide_fall * asym_wide * DARK_WIDE * caustic_mod * light * level;
    let rim_dark = bare_rim * mix(DARK_RIM_MIN, DARK_RIM_MAX, sun_facing) * caustic_mod * light * level;

    let dark_glow = hue * (wide_dark + core_dark * 0.72 + inner_dark * 0.5)
        + glint * (core_dark * 0.28 + bevel_dark * 0.55 + inner_dark * 0.5);
    var lit_dark = back_lin + dark_glow * (1.0 - 0.65 * back_lin);
    let rim_col_dark = mix(hue, glint, 0.45 * sun_facing);
    lit_dark = mix(lit_dark, rim_col_dark, clamp(rim_dark, 0.0, 0.92));

    let core_light = out_mask * core_fall * asym_core * LIGHT_CORE * caustic_mod * light * level;
    let wide_light = out_mask * wide_fall * asym_wide * LIGHT_WIDE * caustic_mod * light * level;
    let shadow_light = shadow_fall * mix(1.0, 0.28, sun_facing) * LIGHT_SHADOW * light * level;
    let rim_light = bare_rim * mix(LIGHT_RIM_MIN, LIGHT_RIM_MAX, sun_facing) * caustic_mod * light * level;

    let caustic_light = clamp(core_light + wide_light, 0.0, 0.55);
    var lit_light = back_lin * (1.0 - shadow_light);
    lit_light = mix(lit_light, hue, caustic_light);
    let rim_col_light = mix(hue, glint, 0.22 * sun_facing);
    lit_light = mix(lit_light, rim_col_light, clamp(rim_light, 0.0, 0.9));

    let lit_lin = mix(lit_light, lit_dark, dark);
    let delta = max(
        max(abs(lit_lin.r - back_lin.r), abs(lit_lin.g - back_lin.g)),
        abs(lit_lin.b - back_lin.b),
    );
    let activity = max(delta, max(rim_dark, rim_light));
    if (activity <= 0.0005) {
        return vec4<f32>(0.0);
    }

    let dither_w = smoothstep(0.0005, 0.008, activity);
    let out_srgb = clamp(to_srgb(lit_lin) + dither(in.local) * dither_w, vec3<f32>(0.0), vec3<f32>(1.0));
    return vec4<f32>(out_srgb, 1.0);
}
