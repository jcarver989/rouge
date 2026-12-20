fn effect(in: EffectInput) -> vec4<f32> {
    let exposure = param(0).x;
    let uv = in.local / in.size;
    let p = (uv - vec2<f32>(0.44, 0.52)) * vec2<f32>(1.65, 1.0);

    var sky = mix(vec3<f32>(0.04, 0.09, 0.16), vec3<f32>(0.10, 0.36, 0.34), smoothstep(0.0, 0.72, uv.y));
    let sun_d = length(p - vec2<f32>(-0.12, -0.14));
    let sun = exp(-sun_d * 4.2) * vec3<f32>(1.0, 0.62, 0.32) + exp(-sun_d * 14.0) * vec3<f32>(1.0, 0.92, 0.76);
    sky += sun * (0.78 + 0.25 * exposure);

    let ridge1 = 0.58 + 0.09 * sin(uv.x * 5.2 + 0.6) + 0.04 * cos(uv.x * 11.4);
    let ridge2 = 0.68 + 0.07 * sin(uv.x * 7.8 + 2.1) + 0.03 * sin(uv.x * 17.0);
    if (uv.y > ridge1) {
        sky = mix(sky, vec3<f32>(0.025, 0.11, 0.10), smoothstep(ridge1, ridge1 + 0.012, uv.y));
    }
    if (uv.y > ridge2) {
        let water = uv.y - ridge2;
        let ripple = sin(water * 190.0 + uv.x * 16.0) * 0.018;
        let refl = exp(-abs(p.x + 0.12 + ripple) * 5.5) * vec3<f32>(0.98, 0.64, 0.36);
        sky = mix(vec3<f32>(0.014, 0.055, 0.058), vec3<f32>(0.06, 0.26, 0.22), water * 2.4) + refl * 0.65;
    }

    let curve_x = (uv.x - 0.08) / 0.36;
    if (curve_x >= 0.0 && curve_x <= 1.0 && uv.y > 0.52 && uv.y < 0.88) {
        let cy = 0.88 - pow(curve_x, 0.72) * 0.34;
        let cd = abs(uv.y - cy);
        sky += vec3<f32>(0.58, 0.96, 0.74) * exp(-cd * 180.0) * 0.75;
    }

    return vec4<f32>(clamp(sky * (0.92 + 0.22 * exposure), vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
