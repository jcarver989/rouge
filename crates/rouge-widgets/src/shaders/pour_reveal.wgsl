const SIDEWAYS: f32 = 0.2;
const BAND: f32 = 0.3;
const LANDED: f32 = 0.9;

fn along(uv: vec2<f32>, side: f32) -> f32 {
    if (side < 0.5) {
        return uv.y;
    }
    if (side < 1.5) {
        return 1.0 - uv.x;
    }
    if (side < 2.5) {
        return 1.0 - uv.y;
    }
    return uv.x;
}

fn effect(in: EffectInput) -> vec4<f32> {
    let clock = param(0);
    let content = sample_content(in.local);
    let late = SIDEWAYS * clock.y;
    let fallen = clamp((clock.x - late) / max(LANDED * clock.y - late, 1e-4), 0.0, 1.0);
    let shown = fallen * (0.8 + 0.2 * fallen);
    if (shown >= 1.0) {
        return content;
    }
    let solid = shown - BAND * (1.0 - shown);
    return content * (1.0 - smoothstep(solid, shown, along(in.uv, clock.z)));
}
