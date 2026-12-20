fn effect(in: EffectInput) -> vec4<f32> {
    let drive = param(0).x;
    let phase = param(0).y;
    let uv = in.local / in.size;
    let p = uv * 2.0 - 1.0;

    var col = mix(vec3<f32>(0.020, 0.036, 0.031), vec3<f32>(0.032, 0.072, 0.056), 1.0 - uv.y);

    let gx = abs(fract(uv.x * 16.0) - 0.5);
    let gy = abs(fract(uv.y * 8.0) - 0.5);
    let grid = max(smoothstep(0.47, 0.5, gx), smoothstep(0.46, 0.5, gy));
    col += vec3<f32>(0.04, 0.11, 0.085) * grid * 0.55;

    let tube_x = smoothstep(0.55, 0.0, length((uv - vec2<f32>(0.82, 0.44)) * vec2<f32>(1.5, 1.0)));
    let warm = mix(vec3<f32>(0.08, 0.52, 0.36), vec3<f32>(1.0, 0.46, 0.18), smoothstep(0.3, 0.92, drive));
    col += warm * tube_x * (0.16 + 0.42 * drive);

    let x = uv.x * 18.849556 + phase;
    let raw = 0.58 * sin(x)
        + 0.27 * sin(2.0 * x + 0.45)
        + 0.16 * sin(3.0 * x - 0.3)
        + 0.10 * sin(5.0 * x + 1.1) * drive;
    let gain = 1.15 + drive * 3.8;
    let asym = tanh(raw * gain + 0.22 * drive * raw * raw) - 0.08 * drive;
    let wave_y = -asym * (0.48 + 0.18 * drive);
    let dist = abs(p.y - wave_y);

    let mint = vec3<f32>(0.42, 0.96, 0.72);
    let gold = vec3<f32>(1.0, 0.68, 0.34);
    let trace_col = mix(mint, gold, smoothstep(0.42, 0.95, drive) * smoothstep(0.15, 0.65, abs(asym)));

    let core = exp(-dist * 95.0);
    let halo = exp(-dist * 14.0);
    col += trace_col * halo * (0.34 + 0.35 * drive);
    col = mix(col, vec3<f32>(0.94, 1.0, 0.97), smoothstep(0.022, 0.004, dist));
    col += trace_col * core * 0.55;

    let bar_idx = floor(uv.x * 32.0);
    let bar_u = fract(uv.x * 32.0);
    let freq = bar_idx / 32.0;
    let energy = exp(-freq * (3.1 - 1.7 * drive)) * (0.28 + 0.52 * drive + 0.16 * sin(bar_idx * 1.7 + phase * 1.4));
    let bar_top = 1.0 - clamp(energy, 0.04, 0.85) * 0.38;
    if (uv.y > bar_top && bar_u > 0.18 && bar_u < 0.82) {
        let bh = (1.0 - uv.y) / 0.38;
        let bcol = mix(vec3<f32>(0.16, 0.75, 0.52), vec3<f32>(1.0, 0.58, 0.28), bh * drive);
        col = mix(col, bcol, 0.42);
    }

    return vec4<f32>(col, 1.0);
}
