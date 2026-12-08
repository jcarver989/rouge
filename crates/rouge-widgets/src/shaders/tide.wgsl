const IOR: f32 = 1.333;
const FILM: f32 = 3.2;
const RIDGE: f32 = 2.8;
const GAP: f32 = 36.0;
const SPREAD: f32 = 0.025;
const STEEPEST: f32 = 1.25;
const CAUSTIC: f32 = 0.24;
const RIM: f32 = 0.34;
const SHINE: f32 = 0.72;
const GLOSS: f32 = 260.0;
const ROOM: f32 = 0.28;
const SHADE: f32 = 0.095;
const OUTWARD: f32 = 24.0;
const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
const SUN: vec3<f32> = vec3<f32>(-0.33, -0.44, 0.835);

fn fade(t: f32) -> f32 {
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
}

fn hash2(at: vec2<f32>) -> f32 {
    var p = fract(at * vec2<f32>(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}

fn noise2(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let f = fract(at);
    let u = vec2<f32>(fade(f.x), fade(f.y));
    let top = mix(hash2(cell), hash2(cell + vec2<f32>(1.0, 0.0)), u.x);
    let bottom = mix(hash2(cell + vec2<f32>(0.0, 1.0)), hash2(cell + vec2<f32>(1.0, 1.0)), u.x);
    return mix(top, bottom, u.y);
}

fn rise(distance: f32, reach: f32) -> f32 {
    let x = clamp(distance / reach, 0.0, 1.0);
    return sqrt(x * (2.0 - x));
}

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

fn shore_offset(u: f32, t: f32, relief: f32, seed: f32) -> f32 {
    let broad = sin(u / 135.0 + t * 4.4 + seed);
    let gentle = sin(u / 56.0 - t * 2.8 + seed * 1.7 + 1.3);
    return (2.6 * broad + 1.1 * gentle) * relief;
}

fn surface(u: f32, v: f32, t: f32, scroll: f32, relief: f32, seed: f32) -> f32 {
    let x = v - shore_offset(u, t, relief, seed);
    let out_win = 1.0 - smoothstep(OUTWARD - 8.0, OUTWARD, v);
    if (leaving()) {
        let sheet = rise(-x + 1.0, 8.0);
        let d = x + 3.0;
        let w = select(12.0, 5.0, d >= 0.0);
        let pull = -1.7 * exp(-(d * d) / (w * w));
        let broad = noise2(vec2<f32>(u / 68.0 + seed, (x + scroll) / 52.0)) - 0.5;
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
    let broad = noise2(vec2<f32>(u / 64.0 + seed, (x - scroll) / 48.0)) - 0.5;
    let secondary = noise2(vec2<f32>(u / 30.0 + seed + 5.1, (x - 0.7 * scroll) / 26.0)) - 0.5;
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

    let seed = param(1).x;
    let strength = param(1).y;
    let glint = param(2);
    let water = param(3);

    let hc = surface(u, v, t, scroll, relief, seed);
    let hl = surface(u - 1.0, v, t, scroll, relief, seed);
    let hr = surface(u + 1.0, v, t, scroll, relief, seed);
    let hu = surface(u, v - 1.0, t, scroll, relief, seed);
    let hd = surface(u, v + 1.0, t, scroll, relief, seed);
    let tilt = 0.5 * strength * vec2<f32>(hr - hl, hd - hu);
    let gradient = tilt * min(1.0, STEEPEST / max(length(tilt), 1e-4));
    let curve = strength * (hl + hr + hu + hd - 4.0 * hc);

    let normal = normalize(vec3<f32>(-unshore_slope(gradient), 1.0));
    let through = refract(vec3<f32>(0.0, 0.0, -1.0), normal, 1.0 / IOR);
    let bend = through.xy / max(-through.z, 0.25) * GAP * out_win;
    let red = sample_backdrop(in.local + bend * (1.0 - SPREAD)).r;
    let green = sample_backdrop(in.local + bend).g;
    let blue = sample_backdrop(in.local + bend * (1.0 + SPREAD)).b;
    var color = vec3<f32>(red, green, blue);

    let luma = dot(color, LUMA);
    let light_side = smoothstep(0.18, 0.65, luma);
    color *= clamp(1.0 - CAUSTIC * curve, 0.85, 1.22) * (1.0 - RIM * pow(1.0 - normal.z, 1.5));

    let depth = clamp(max(hc, 0.0) / (FILM + RIDGE), 0.0, 1.0);
    color = mix(color, water.rgb, water.a * depth * depth * relief);

    let fresnel = 0.02 + 0.98 * pow(1.0 - normal.z, 5.0);
    let mirror = vec3<f32>(2.0 * normal.z * normal.xy, 2.0 * normal.z * normal.z - 1.0);
    let room = mix(water.rgb, glint.rgb, clamp(0.5 - mirror.y, 0.0, 1.0));
    let sun = pow(max(dot(mirror, SUN), 0.0), GLOSS);
    let glare = mix(0.7, 1.0, light_side) * select(1.0, 0.72, leaving());
    color = mix(color, room, ROOM * fresnel * glare) + glint.rgb * (glint.a * glare * SHINE * sun);

    let x = v - shore_offset(u, t, relief, seed);
    let lip = exp(-max(x, 0.0) / 4.5) * smoothstep(-1.0, 1.5, x);
    let contact_shadow = SHADE * relief * lip * out_win * mix(0.45, 1.0, light_side) * select(1.0, 0.55, leaving());
    color *= 1.0 - contact_shadow;

    let cover = smoothstep(0.0, 0.12, out_win) * alpha;
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * cover, cover);
}
