const IOR: f32 = 1.333;
const FILM: f32 = 3.0;
const RIDGE: f32 = 1.2;
const RIDGE_WIDTH: f32 = 5.0;
const CONTACT: f32 = 3.0;
const MENISCUS: f32 = 5.0;
const STREAK: f32 = 0.9;
const ROLL: f32 = 0.35;
const NEAR: f32 = 64.0;
const GAP: f32 = 36.0;
const STEEPEST: f32 = 1.3;
const SPREAD: f32 = 0.035;
const CAUSTIC: f32 = 0.22;
const RAG: f32 = 0.16;
const SIDEWAYS: f32 = 0.2;
const SHINE: f32 = 0.5;
const GLOSS: f32 = 260.0;
const ROOM: f32 = 0.4;
const RIM: f32 = 0.5;
const SHADE: f32 = 0.1;
const OVERSHOOT: f32 = 170.0;
const SUN: vec3<f32> = vec3<f32>(-0.33, -0.44, 0.835);

struct Stream {
    scroll: f32,
    energy: f32,
    relief: f32,
    swell: f32,
    foam: f32,
    breakup: f32,
    alpha: f32,
};

fn fade(t: f32) -> f32 {
    return t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
}

fn hash1(x: f32) -> f32 {
    var p = fract(x * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}

fn hash2(at: vec2<f32>) -> f32 {
    var p = fract(at * vec2<f32>(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}

fn noise1(x: f32) -> f32 {
    let cell = floor(x);
    return mix(hash1(cell), hash1(cell + 1.0), fade(fract(x)));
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

var<private> real: vec2<f32>;

fn leaving() -> bool {
    return fract(param(0).z * 0.5) > 0.25;
}

fn edge() -> i32 {
    return i32(floor(param(0).z * 0.5 + 0.01));
}

fn flow(local: vec2<f32>) -> vec2<f32> {
    switch edge() {
        case 1 { return vec2<f32>(local.y, real.x - local.x); }
        case 2 { return vec2<f32>(local.x, real.y - local.y); }
        case 3 { return local.yx; }
        default { return local; }
    }
}

fn unflow(p: vec2<f32>) -> vec2<f32> {
    switch edge() {
        case 1 { return vec2<f32>(real.x - p.y, p.x); }
        case 2 { return vec2<f32>(p.x, real.y - p.y); }
        case 3 { return p.yx; }
        default { return p; }
    }
}

fn unflow_slope(v: vec2<f32>) -> vec2<f32> {
    switch edge() {
        case 1 { return vec2<f32>(-v.y, v.x); }
        case 2 { return vec2<f32>(v.x, -v.y); }
        case 3 { return v.yx; }
        default { return v; }
    }
}

fn lead(u: f32) -> f32 {
    let seed = param(0).w;
    let broad = noise1(u / 84.0 + seed);
    let fine = 2.0 * noise1(u / 17.0 + seed * 1.7 + 11.0) - 1.0;
    let fingers = sqrt(fine * fine + 0.02);
    return clamp(0.6 * broad + 0.4 * fingers, 0.0, 1.0);
}

fn edges(u: f32, size: vec2<f32>) -> vec2<f32> {
    let clock = param(0);
    let ahead = lead(u);
    if (leaving()) {
        let over = min(OVERSHOOT, 60.0 + 0.5 * size.y);
        let wait = clock.y / 1.7 * 0.45 * (1.0 - ahead);
        let gone = pow(clamp((clock.x - wait) / max(clock.y - wait, 1e-4), 0.0, 1.0), 1.8);
        let run = pow(clamp(clock.x / clock.y, 0.0, 1.0), 1.8);
        return vec2<f32>((size.y + over) * gone - 0.5, size.y + over * run * (0.8 + 0.2 * ahead));
    }
    let source = param(1).xy;
    let far = max(max(source.x, size.x - source.y), 1.0);
    let away = min(max(max(source.x - u, u - source.y), 0.0) / far, 1.0);
    let reach = SIDEWAYS * clock.y * (1.0 - sqrt(1.0 - away));
    let land = min(clock.y, max(clock.y * (1.0 - RAG * ahead), reach + 0.5 * clock.y));
    let x = clamp((clock.x - reach) / max(land - reach, 1e-4), 0.0, 1.0);
    return vec2<f32>(-1e3, size.y * x * (0.8 + 0.2 * x));
}

fn stream(size: vec2<f32>) -> Stream {
    let clock = param(0);
    let t = clock.x;
    let fall = max(clock.y, 1e-4);
    let still = param(1).z;
    let speed = 0.85 * size.y / fall;
    var s: Stream;
    if (leaving()) {
        s.scroll = speed * t * (1.0 + t / fall);
        s.energy = smoothstep(0.0, 0.15 * fall, t);
        s.relief = s.energy;
        s.swell = 0.0;
        s.foam = 0.5;
        s.breakup = 0.8 * smoothstep(0.25 * fall, fall, t);
        s.alpha = 1.0 - smoothstep(0.62 * fall, fall, t);
    } else {
        let calm = max(t - fall, 0.0);
        s.scroll = speed * (min(t, fall) + 0.73 * fall * (1.0 - exp(-calm / (0.73 * fall))));
        s.energy = exp(-max(t - 0.85 * fall, 0.0) / (0.53 * fall));
        s.relief = 1.0 - smoothstep(0.9 * fall, fall + 0.6 * still, t);
        let landing = (t - 0.96 * fall) / (0.33 * fall);
        s.swell = exp(-landing * landing);
        s.foam = exp(-max(t - 0.8 * fall, 0.0) / (0.4 * fall));
        s.breakup = 0.0;
        s.alpha = 1.0 - smoothstep(fall + 0.5 * still, fall + still, t);
    }
    return s;
}

fn inset(p: vec2<f32>, size: vec2<f32>) -> f32 {
    if (leaving() && p.y > size.y * 0.5) {
        return min(p.x, size.x - p.x);
    }
    return -shape_sdf(unflow(p));
}

fn film(p: vec2<f32>, edge: vec2<f32>, lean: f32, size: vec2<f32>, s: Stream) -> f32 {
    let seed = param(0).w;
    let ahead = (edge.y - p.y) * lean;
    let contact = rise(ahead, CONTACT) * rise(p.y - edge.x, CONTACT) * rise(inset(p, size), MENISCUS);
    let ribs = 0.55 * noise2(vec2<f32>(p.x / 13.0 + seed, (p.y - s.scroll) / 95.0))
        + 0.3 * noise2(vec2<f32>(p.x / 31.0 + seed + 7.3, (p.y - 0.8 * s.scroll) / 190.0))
        + 0.15 * noise2(vec2<f32>(p.x / 6.0 + seed, (p.y - 1.3 * s.scroll) / 48.0))
        - 0.5;
    let roll = noise2(vec2<f32>(p.x / 70.0 + seed, (p.y - 1.15 * s.scroll) / 16.0)) - 0.5;
    let lively = s.energy * mix(0.4, 1.0, exp(-max(ahead, 0.0) / NEAR));
    let landed = s.swell * exp(-max(size.y - p.y, 0.0) / 9.0);
    let ridge = (RIDGE + 1.5 * landed) * exp(-max(ahead, 0.0) / RIDGE_WIDTH);
    let body = max(1.0 + ridge + lively * (2.0 * STREAK * ribs + ROLL * roll), 0.15);
    return FILM * mix(1.0, contact * body, s.relief);
}

fn effect(in: EffectInput) -> vec4<f32> {
    let clock = param(0);
    let glint = param(2);
    let water = param(3);
    let strength = param(1).w;
    real = in.size;
    let p = flow(in.local);
    let size = select(in.size, in.size.yx, edge() == 1 || edge() == 3);
    let here = edges(p.x, size);
    if (clock.x <= 0.0 || p.y > here.y + 14.0 || p.y < here.x - 2.0) {
        return vec4<f32>(0.0);
    }
    let s = stream(size);
    if (s.alpha <= 0.0) {
        return vec4<f32>(0.0);
    }
    let left = edges(p.x - 1.0, size);
    let right = edges(p.x + 1.0, size);
    let slope = 0.5 * (right.y - left.y);
    let lean = inverseSqrt(1.0 + slope * slope);
    let e = vec2<f32>(1.0, 0.0);

    let hc = film(p, here, lean, size, s);
    let hl = film(p - e.xy, left, lean, size, s);
    let hr = film(p + e.xy, right, lean, size, s);
    let hu = film(p - e.yx, here, lean, size, s);
    let hd = film(p + e.yx, here, lean, size, s);
    let tilt = 0.5 * strength * vec2<f32>(hr - hl, hd - hu);
    let gradient = tilt * min(1.0, STEEPEST / max(length(tilt), 1e-4));
    let curve = strength * (hl + hr + hu + hd - 4.0 * hc);

    let normal = normalize(vec3<f32>(-unflow_slope(gradient), 1.0));
    let through = refract(vec3<f32>(0.0, 0.0, -1.0), normal, 1.0 / IOR);
    let bend = through.xy / max(-through.z, 0.25) * GAP;
    let red = sample_backdrop(in.local + bend * (1.0 - SPREAD)).r;
    let green = sample_backdrop(in.local + bend).g;
    let blue = sample_backdrop(in.local + bend * (1.0 + SPREAD)).b;
    var color = vec3<f32>(red, green, blue);

    color *= clamp(1.0 - CAUSTIC * curve, 0.85, 1.25) * (1.0 - RIM * pow(1.0 - normal.z, 1.5));
    let depth = clamp(hc / (FILM * (1.0 + RIDGE)), 0.0, 1.0);
    color = mix(color, water.rgb, water.a * depth * s.relief);

    let fresnel = 0.02 + 0.98 * pow(1.0 - normal.z, 5.0);
    let mirror = vec3<f32>(2.0 * normal.z * normal.xy, 2.0 * normal.z * normal.z - 1.0);
    let room = mix(water.rgb, glint.rgb, clamp(0.5 - mirror.y, 0.0, 1.0));
    let sun = pow(max(dot(mirror, SUN), 0.0), GLOSS);
    color = mix(color, room, ROOM * fresnel) + glint.rgb * (sun * SHINE);

    let seed = clock.w;
    let ahead = (here.y - p.y) * lean;
    let grain = noise2(vec2<f32>(p.x / 2.4, (p.y - s.scroll) / 6.0));
    let reach = 3.0 + 7.0 * noise1(p.x / 13.0 + seed + s.scroll / 40.0);
    let froth = glint.a * s.foam * exp(-max(ahead, 0.0) / reach) * smoothstep(0.5, 0.85, grain);
    color = mix(color, glint.rgb, clamp(froth, 0.0, 1.0));

    let texel = 1.0 / scale_factor();
    let within = clamp(inset(p, size) / texel + 0.5, 0.0, 1.0);
    let torn = s.breakup * 1.25;
    let alive = smoothstep(torn - 0.25, torn, noise2(vec2<f32>(p.x / 7.0 + seed * 3.0, p.y / 160.0)));
    let wet = clamp(ahead / texel + 0.5, 0.0, 1.0) * clamp((p.y - here.x) / texel + 0.5, 0.0, 1.0);
    let cover = wet * within * alive * s.alpha;
    let shadow = SHADE * s.relief * s.alpha * within * alive * exp(-max(-ahead, 0.0) / 2.5) * (1.0 - wet);
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * cover, cover + shadow);
}
