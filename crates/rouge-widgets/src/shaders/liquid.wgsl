const TAU: f32 = 6.2831853;
const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
const RIM_WIDTH: f32 = 1.5;
const SHADOW_REACH: f32 = 22.0;
const SHADOW_DROP: f32 = 6.0;
const PANEL_RADIUS: f32 = 16.0;
const REFRACTION: f32 = 0.8;
const SATURATION: f32 = 1.6;
const SHADOW: vec2<f32> = vec2<f32>(0.16, 0.2);
const SQUEEZE: f32 = 0.5;
const OVERSHOOT: vec2<f32> = vec2<f32>(0.2, 0.12);
const SWELL: f32 = 3.5;
const LEAN_RADIUS: f32 = 13.0;
const LEAN_NECK: f32 = 30.0;
const LEAN_FULL: f32 = 12.0;
const DROP_RADIUS: vec2<f32> = vec2<f32>(9.0, 10.0);
const DROP_NECK: f32 = 18.0;
const DROP_TRAVEL: f32 = 150.0;
const DROP_SECONDS: f32 = 3.0;

fn joined(a: f32, b: f32, neck: f32) -> f32 {
    let h = max(neck - abs(a - b), 0.0) / neck;
    return min(a, b) - h * h * neck * 0.25;
}

fn liquid_sdf(local: vec2<f32>, size: vec2<f32>) -> f32 {
    let open = param(0).y;
    let rest = max(param(0).z * (1.0 + min(open, 0.0) * SQUEEZE), 0.0);
    let settled = clamp(open, 0.0, 1.0);
    let poured = smoothstep(0.0, 1.0, open) + max(open - 1.0, 0.0) * OVERSHOOT;
    let half_size = mix(vec2<f32>(rest), size * 0.5, poured);
    let radius = min(mix(rest, PANEL_RADIUS, settled), min(half_size.x, half_size.y));
    let seat = vec2<f32>(size.x * 0.5, size.y - rest);
    let center = vec2<f32>(seat.x, size.y - half_size.y);
    var distance = sd_rounded_rect(local - center, half_size, radius);
    let stir = 4.0 * settled * (1.0 - settled);
    distance += stir * SWELL * sin((local.x - center.x) * 0.045) * cos((local.y - center.y) * 0.05 + open * 5.0);

    let lean = param(1).xy;
    let pull = smoothstep(0.0, LEAN_FULL, length(lean)) * (1.0 - settled);
    let bulge = length(local - seat - lean) - min(LEAN_RADIUS, rest) * (1.0 - settled);
    distance = joined(distance, bulge, max(LEAN_NECK * pull, 1e-3));

    let working = clamp(param(0).w, 0.0, 1.2);
    if (working > 0.0) {
        let turn = param(0).x * TAU / DROP_SECONDS;
        let sinking = 1.0 - min(working, 1.0);
        let around = seat + vec2<f32>(sin(turn), -cos(turn)) * (rest + 2.0 - sinking * 12.0);
        let travel = min(DROP_TRAVEL, max(half_size.x - 40.0, 0.0));
        let along = vec2<f32>(center.x + sin(turn) * travel, center.y - half_size.y - 3.0);
        let drop = mix(DROP_RADIUS.x, DROP_RADIUS.y, settled) * working;
        let sunk = vec2<f32>(0.0, sinking * 15.0 * settled);
        let bead = length(local - mix(around, along, settled) - sunk) - drop;
        distance = joined(distance, bead, max(DROP_NECK * min(working, 1.0), 1e-3));
    }
    return distance;
}

fn effect(in: EffectInput) -> vec4<f32> {
    let settled = clamp(param(0).y, 0.0, 1.0);
    let tint = param(2);
    let texel = 1.0 / scale_factor();
    let edge = max(mix(param(0).z, RIM_WIDTH, settled), texel);

    let e = vec2<f32>(texel, 0.0);
    let gradient = vec2<f32>(
        liquid_sdf(in.local + e.xy, in.size) - liquid_sdf(in.local - e.xy, in.size),
        liquid_sdf(in.local + e.yx, in.size) - liquid_sdf(in.local - e.yx, in.size),
    );
    let slope = length(gradient) / (2.0 * texel);
    let normal = gradient / max(length(gradient), 1e-4 * texel);
    let distance = liquid_sdf(in.local, in.size) / clamp(slope, 0.5, 2.0);
    let coverage = clamp(0.5 - distance / texel, 0.0, 1.0);

    let dropped = liquid_sdf(in.local - vec2<f32>(0.0, SHADOW_DROP), in.size);
    let soft = clamp(1.0 - dropped / SHADOW_REACH, 0.0, 1.0);
    let facing = dot(normal, normalize(vec2<f32>(-0.6, -0.8))) * 0.5 + 0.5;
    let past = max(distance, 0.0);
    let ring = (1.0 - smoothstep(0.85, 1.65, past)) * mix(0.34, 0.8, facing);
    let halo = 0.16 * exp(-past / 1.9) + 0.06 * exp(-past / 4.5) * (1.0 - smoothstep(8.0, 14.0, past));
    let aura = clamp(param(1).w, 0.0, 1.0) * clamp(ring + halo, 0.0, 0.9) * (1.0 - coverage);

    let shadow = mix(SHADOW.x, SHADOW.y, settled) * 0.75 * soft * soft * soft * (1.0 - coverage);
    if (coverage <= 0.0 && shadow <= 0.0 && aura <= 0.001) {
        discard;
    }

    let depth = max(-distance, 0.0);
    let rim = clamp(1.0 - depth / edge, 0.0, 1.0);
    let bend = 1.0 - sqrt(1.0 - rim * rim);
    let offset = -normal * bend * REFRACTION * (1.0 - settled) * edge * 2.0;
    let spread = offset * 0.1 * (1.0 - settled);
    var color = vec3<f32>(
        sample_backdrop(in.local + offset + spread).r,
        sample_backdrop(in.local + offset).g,
        sample_backdrop(in.local + offset - spread).b,
    );
    color = mix(vec3<f32>(dot(color, LUMA)), color, mix(1.0, SATURATION, settled));
    color = mix(color, tint.rgb, clamp(tint.a, 0.0, 1.0));

    let angle = mix(-0.6435, 0.0, settled);
    let toward = dot(normal, vec2<f32>(sin(angle), -cos(angle)));
    let key = max(toward, 0.0);
    let fill = max(-toward, 0.0);
    let glint = 0.15 + 0.85 * key * key + mix(0.6, 0.0, settled) * fill * fill;
    let line = clamp(1.0 - depth / RIM_WIDTH, 0.0, 1.0);
    let sheen = line * glint + rim * rim * rim * glint * 0.22 + bend * 0.12;
    color += vec3<f32>(sheen * param(1).z);

    let lights = mix(param(3).rgb, vec3<f32>(1.0), 0.3 * facing * facing);
    let body = clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)) * coverage;
    let presence = select(1.0, smoothstep(0.0, 0.2, param(0).y), param(0).z <= 0.0);
    return vec4<f32>(body + lights * aura, coverage + aura + shadow * (1.0 - aura)) * presence;
}
