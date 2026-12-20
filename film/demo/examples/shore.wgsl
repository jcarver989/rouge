fn effect(in: EffectInput) -> vec4<f32> {
    let t = param(0).x;
    let uv = in.local / in.size;
    let p = (uv - 0.5) * vec2<f32>(1.78, 1.0);
    let x = p.x + 0.23 * p.y;
    let y = p.y + 0.26 * p.x;
    var sea = mix(vec3<f32>(0.004, 0.024, 0.019), vec3<f32>(0.015, 0.195, 0.16), uv.y);
    for (var i = 0; i < 7; i++) {
        let f = f32(i) / 6.0;
        let a = x * 3.3 + t * 0.56 + f * 3.2;
        let b = 0.13 * sin(a) + 0.08 * cos(1.66 * a - t * 1.3) + 0.2 * sin(x * 2.2 - t * 0.36 + f * 1.8);
        let d = y - b + 0.57 - f * 1.18;
        let g = exp(-abs(d) * 10.0);
        let hue = mix(vec3<f32>(0.024, 0.29, 0.26), vec3<f32>(0.52, 0.88, 0.43), 0.5 + 0.5 * sin(a * 0.82 + f * 3.0));
        let sheen = 0.36 + 0.64 * pow(0.5 + 0.5 * cos(a * 1.8), 2.0);
        let filaments = 0.5 + 0.5 * sin(330.0 * d + 4.0 * sin(30.0 * d + 3.0 * x + t));
        sea = mix(sea, hue * (0.04 + g * (0.46 + 0.08 * filaments)), smoothstep(-0.004, 0.004, d) * 0.86);
        sea += sheen * (g * 0.26 * hue + exp(-abs(d) * 135.0) * vec3<f32>(0.52, 0.81, 0.65));
    }
    return vec4<f32>(sea, 1.0);
}
