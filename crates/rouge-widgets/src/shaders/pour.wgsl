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
const ROOM: f32 = 0.4;
const RIM: f32 = 0.5;
const SHADE: f32 = 0.1;
const OVERSHOOT: f32 = 170.0;

struct Stream {
    scroll: f32,
    energy: f32,
    relief: f32,
    swell: f32,
    foam: f32,
    breakup: f32,
    alpha: f32,
};

fn hash1(x: f32) -> f32 {
    var p = fract(x * 0.1031);
    p *= p + 33.33;
    p *= p + p;
    return fract(p);
}

fn noise1(x: f32) -> f32 {
    let cell = floor(x);
    return mix(hash1(cell), hash1(cell + 1.0), fade(fract(x)));
}

fn leaving() -> bool {
    return param(0).z > 0.5;
}

fn lead(u: f32) -> f32 {
    let broad = noise1(u / 84.0);
    let fine = 2.0 * noise1(u / 17.0 + 11.0) - 1.0;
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
    return -shape_sdf(p);
}

fn film(p: vec2<f32>, edge: vec2<f32>, lean: f32, size: vec2<f32>, s: Stream) -> f32 {
    let ahead = (edge.y - p.y) * lean;
    let contact = rise(ahead, CONTACT) * rise(p.y - edge.x, CONTACT) * rise(inset(p, size), MENISCUS);
    let ribs = 0.55 * noise2(vec2<f32>(p.x / 13.0, (p.y - s.scroll) / 95.0))
        + 0.3 * noise2(vec2<f32>(p.x / 31.0 + 7.3, (p.y - 0.8 * s.scroll) / 190.0))
        + 0.15 * noise2(vec2<f32>(p.x / 6.0, (p.y - 1.3 * s.scroll) / 48.0))
        - 0.5;
    let roll = noise2(vec2<f32>(p.x / 70.0, (p.y - 1.15 * s.scroll) / 16.0)) - 0.5;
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
    let p = in.local;
    let size = in.size;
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
    let tilt = 0.5 * vec2<f32>(hr - hl, hd - hu);
    let gradient = tilt * min(1.0, STEEPEST / max(length(tilt), 1e-4));
    let curve = hl + hr + hu + hd - 4.0 * hc;

    let normal = normalize(vec3<f32>(-gradient, 1.0));
    var color = dispersed(p, bent(normal) * GAP, SPREAD);

    color *= clamp(1.0 - CAUSTIC * curve, 0.85, 1.25) * (1.0 - RIM * pow(1.0 - normal.z, 1.5));
    let depth = clamp(hc / (FILM * (1.0 + RIDGE)), 0.0, 1.0);
    color = mix(color, water.rgb, water.a * depth * s.relief);

    color = reflected(color, normal, water.rgb, glint.rgb, ROOM, SHINE);

    let ahead = (here.y - p.y) * lean;
    let grain = noise2(vec2<f32>(p.x / 2.4, (p.y - s.scroll) / 6.0));
    let reach = 3.0 + 7.0 * noise1(p.x / 13.0 + s.scroll / 40.0);
    let froth = glint.a * s.foam * exp(-max(ahead, 0.0) / reach) * smoothstep(0.5, 0.85, grain);
    color = mix(color, glint.rgb, clamp(froth, 0.0, 1.0));

    let texel = 1.0 / scale_factor();
    let within = clamp(inset(p, size) / texel + 0.5, 0.0, 1.0);
    let torn = s.breakup * 1.25;
    let alive = smoothstep(torn - 0.25, torn, noise2(vec2<f32>(p.x / 7.0, p.y / 160.0)));
    let wet = clamp(ahead / texel + 0.5, 0.0, 1.0) * clamp((p.y - here.x) / texel + 0.5, 0.0, 1.0);
    let cover = wet * within * alive * s.alpha;
    let shadow = SHADE * s.relief * s.alpha * within * alive * exp(-max(-ahead, 0.0) / 2.5) * (1.0 - wet);
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * cover, cover + shadow);
}
