const TAU: f32 = 6.2831853;
const SMALL: f32 = 48.0;
const LARGE: f32 = 140.0;
const QUICK: f32 = 0.48;
const SLOW: f32 = 1.0;
const SHALLOW: f32 = 6.0;
const DEEP: f32 = 18.0;
const STEEPEST: f32 = 0.9;
const DEPTH: f32 = 4.75;
const SPREAD: f32 = 0.015;
const CAUSTIC: f32 = 0.16;
const GLEAM: f32 = 90.0;
const SHINE: f32 = 0.6;
const SHEEN: f32 = 1.2;
const SHADE: f32 = 0.9;
const NARROWEST: f32 = 9.0;
const DIP: f32 = 0.6;
const DIP_NARROW: f32 = 9.0;
const DIP_WIDE: f32 = 24.0;
const DIP_BRIEF: f32 = 0.14;
const DIP_LONG: f32 = 0.24;
const WASH: f32 = 0.09;

fn effect(in: EffectInput) -> vec4<f32> {
    let ring = param(0);
    let large = smoothstep(SMALL, LARGE, min(in.size.x, in.size.y));
    let progress = ring.x / select(mix(QUICK, SLOW, large), param(2).x, param(2).x > 0.0);
    if (progress >= 1.0 || in.coverage <= 0.0) {
        return vec4<f32>(0.0);
    }
    let center = ring.yz;
    let reach = length(max(center, in.size - center)) + 14.0;
    let radius = 4.0 + reach * (1.0 - (1.0 - progress) * (1.0 - progress));
    let width = max(NARROWEST, 0.22 * radius);
    let away = in.local - center;
    let far = max(length(away), 1e-3);
    let u = (radius - far) / width;
    let x = far / mix(DIP_NARROW, DIP_WIDE, large);
    if (u <= 0.0 && x >= 3.0) {
        return vec4<f32>(0.0);
    }
    let fade = pow(1.0 - progress, 1.3);
    let pressed = exp(-ring.x / mix(DIP_BRIEF, DIP_LONG, large));
    let well = pressed * exp(-x * x);
    var slope = DIP * well * x * 2.33;
    var curve = well * (1.0 - 2.0 * x * x);
    if (u > 0.0 && u < 1.0) {
        let s1 = sin(0.5 * TAU * u);
        let s2 = sin(TAU * u);
        let c2 = cos(TAU * u);
        slope -= STEEPEST * fade * (c2 * s1 * s1 + 0.5 * s2 * s2);
        curve += fade * (s2 * c2 - 0.667 * s2 * s1 * s1);
    }

    let normal = normalize(vec3<f32>(-slope * away / far, 1.0));
    let swell = mix(SHALLOW, DEEP, large) * ring.w;
    let reached = bent(normal) * (swell * DEPTH);
    let bend = reached * clamp(-in.distance / max(length(reached), 1e-3), 0.0, 1.0);
    var color = dispersed(in.local, bend, SPREAD);

    let lit = dot(normal, SUN) / SUN.z - 1.0;
    let sun = pow(max(dot(mirrored(normal), SUN), 0.0), GLEAM);
    color *= clamp(1.0 - CAUSTIC * curve, 0.85, 1.2);
    color *= 1.0 - param(2).a * SHADE * clamp(-lit, 0.0, 1.0);
    color += param(1).rgb * (param(1).a * (SHINE * sun + SHEEN * clamp(lit, 0.0, 1.0)));
    let wake = WASH * fade * (1.0 - 0.5 * large) * smoothstep(0.0, 0.5, u);
    let contrast = mix(param(1).rgb, vec3<f32>(0.0), smoothstep(0.45, 0.65, dot(color, LUMA)));
    color = mix(color, contrast, wake);
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0) * in.coverage;
}
