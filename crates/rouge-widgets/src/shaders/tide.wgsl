const FILM: f32 = 3.2;
const RIDGE: f32 = 2.8;
const GAP: f32 = 36.0;
const SPREAD: f32 = 0.025;
const STEEPEST: f32 = 1.25;
const CAUSTIC: f32 = 0.24;
const RIM: f32 = 0.34;
const SHINE: f32 = 0.72;
const ROOM: f32 = 0.28;
const SHADE: f32 = 0.095;
const OUTWARD: f32 = 24.0;

fn leaving() -> bool {
    return fract(param(0).w * 0.5) > 0.25;
}

fn edge() -> i32 {
    return i32(floor(param(0).w * 0.5 + 0.01));
}

fn to_shore(local: vec2<f32>, size: vec2<f32>) -> vec2<f32> {
    switch edge() {
        case 1 { return vec2<f32>(local.y, OUTWARD - local.x); }
        case 2 { return vec2<f32>(local.x, OUTWARD - local.y); }
        case 3 { return vec2<f32>(local.y, local.x - (size.x - OUTWARD)); }
        default { return vec2<f32>(local.x, local.y - (size.y - OUTWARD)); }
    }
}

fn unshore_slope(slope: vec2<f32>) -> vec2<f32> {
    switch edge() {
        case 1 { return vec2<f32>(-slope.y, slope.x); }
        case 2 { return vec2<f32>(slope.x, -slope.y); }
        case 3 { return vec2<f32>(slope.y, slope.x); }
        default { return slope; }
    }
}

fn shore_offset(u: f32, t: f32, relief: f32) -> f32 {
    let broad = sin(u / 135.0 + t * 4.4);
    let gentle = sin(u / 56.0 - t * 2.8 + 1.3);
    return (2.6 * broad + 1.1 * gentle) * relief;
}

fn surface(u: f32, v: f32, t: f32, scroll: f32, relief: f32) -> f32 {
    let x = v - shore_offset(u, t, relief);
    let out_win = 1.0 - smoothstep(OUTWARD - 8.0, OUTWARD, v);
    if (leaving()) {
        let sheet = rise(-x + 1.0, 8.0);
        let d = x + 3.0;
        let w = select(12.0, 5.0, d >= 0.0);
        let pull = -1.7 * exp(-(d * d) / (w * w));
        let broad = noise2(vec2<f32>(u / 68.0, (x + scroll) / 52.0)) - 0.5;
        let ripple = sin((x + scroll * 1.15) / 16.0 + 0.7 * sin(u / 86.0 - t * 2.5));
        let swells = sheet * (1.9 * broad + 0.65 * ripple * exp(-max(-x, 0.0) / 180.0));
        return (FILM * sheet + pull + swells) * relief * out_win;
    }
    let sheet = rise(-x + 1.5, 7.0);
    let d = x + 3.5;
    let w = select(13.0, 5.0, d >= 0.0);
    let crest = RIDGE * exp(-(d * d) / (w * w));
    let dip_d = x - 6.0;
    let dip = -0.95 * exp(-(dip_d * dip_d) / 20.0);
    let broad = noise2(vec2<f32>(u / 64.0, (x - scroll) / 48.0)) - 0.5;
    let secondary = noise2(vec2<f32>(u / 30.0 + 5.1, (x - 0.7 * scroll) / 26.0)) - 0.5;
    let wave = sin((x - scroll * 1.1) / 15.0 + 0.75 * sin(u / 84.0 + t * 2.4));
    let near_front = exp(-max(-x, 0.0) / 170.0);
    let swells = sheet * (2.5 * broad + 1.1 * secondary + 0.85 * wave * near_front);
    return (FILM * sheet + crest + dip + swells) * relief * out_win;
}

fn effect(in: EffectInput) -> vec4<f32> {
    let clock = param(0);
    let t = clock.x;
    let glide = max(clock.y, 1e-4);
    let settle = max(clock.z, 0.0);
    let total = glide + settle;
    if (t <= 0.0 || t >= total) {
        return vec4<f32>(0.0);
    }

    let p = clamp(t / glide, 0.0, 1.0);
    var relief: f32;
    var alpha: f32;
    var scroll: f32;
    if (leaving()) {
        let rise_in = smoothstep(0.0, 0.22, p);
        let fade_out = 1.0 - smoothstep(0.74, 1.0, p);
        relief = 0.85 * rise_in * (1.0 - 0.35 * smoothstep(0.65, 1.0, p));
        alpha = rise_in * fade_out;
        scroll = 260.0 * t * (0.7 + 0.5 * p);
    } else {
        let rise_in = smoothstep(0.0, 0.14, p);
        let calm = 1.0 - smoothstep(0.55 * glide, glide + 0.85 * settle, t);
        relief = rise_in * calm;
        alpha = rise_in * (1.0 - smoothstep(0.72 * glide, total, t));
        let slowed = min(t, glide) + 0.5 * settle * (1.0 - exp(-max(t - glide, 0.0) / max(0.5 * settle, 1e-4)));
        scroll = 240.0 * slowed;
    }
    if (alpha <= 0.001) {
        return vec4<f32>(0.0);
    }

    let uv = to_shore(in.local, in.size);
    let u = uv.x;
    let v = uv.y;
    let out_win = 1.0 - smoothstep(OUTWARD - 8.0, OUTWARD, v);
    if (out_win <= 0.0) {
        return vec4<f32>(0.0);
    }

    let glint = param(2);
    let water = param(3);

    let hc = surface(u, v, t, scroll, relief);
    let hl = surface(u - 1.0, v, t, scroll, relief);
    let hr = surface(u + 1.0, v, t, scroll, relief);
    let hu = surface(u, v - 1.0, t, scroll, relief);
    let hd = surface(u, v + 1.0, t, scroll, relief);
    let tilt = 0.5 * vec2<f32>(hr - hl, hd - hu);
    let gradient = tilt * min(1.0, STEEPEST / max(length(tilt), 1e-4));
    let curve = hl + hr + hu + hd - 4.0 * hc;

    let normal = normalize(vec3<f32>(-unshore_slope(gradient), 1.0));
    var color = dispersed(in.local, bent(normal) * GAP * out_win, SPREAD);

    let luma = dot(color, LUMA);
    let light_side = smoothstep(0.18, 0.65, luma);
    color *= clamp(1.0 - CAUSTIC * curve, 0.85, 1.22) * (1.0 - RIM * pow(1.0 - normal.z, 1.5));

    let depth = clamp(max(hc, 0.0) / (FILM + RIDGE), 0.0, 1.0);
    color = mix(color, water.rgb, water.a * depth * depth * relief);

    let glare = mix(0.7, 1.0, light_side) * select(1.0, 0.72, leaving());
    color = reflected(color, normal, water.rgb, glint.rgb, ROOM * glare, glint.a * glare * SHINE);

    let x = v - shore_offset(u, t, relief);
    let lip = exp(-max(x, 0.0) / 4.5) * smoothstep(-1.0, 1.5, x);
    let contact_shadow = SHADE * relief * lip * out_win * mix(0.45, 1.0, light_side) * select(1.0, 0.55, leaving());
    color *= 1.0 - contact_shadow;

    let cover = smoothstep(0.0, 0.12, out_win) * alpha;
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * cover, cover);
}
