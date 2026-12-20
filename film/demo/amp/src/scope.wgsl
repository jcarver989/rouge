struct Scope {
    frame: vec4<f32>,
    points: array<vec4<f32>, 128>,
};

@group(0) @binding(0) var<uniform> scope: Scope;

struct VsOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VsOut {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: VsOut;
    out.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

fn level(index: i32) -> f32 {
    let at = clamp(index, 0, 511);
    return scope.points[at / 4][at % 4];
}

fn reach(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let along = clamp(dot(p - a, b - a) / dot(b - a, b - a), 0.0, 1.0);
    return length(p - a - (b - a) * along);
}

fn grid(at: f32, cell: f32, width: f32) -> f32 {
    let away = abs(fract(at / cell + 0.5) - 0.5) * cell;
    return 1.0 - smoothstep(width * 0.5, width * 0.5 + 1.0, away);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let size = scope.frame.xy;
    let p = in.uv * size;
    let unit = size.y / 420.0;
    let stride = size.x / 511.0;
    let middle = size.y * 0.5;
    let swing = size.y * 0.5;
    let first = i32(floor(p.x / stride));
    var away = 1e6;
    for (var offset = -8; offset <= 8; offset++) {
        let index = first + offset;
        let a = vec2<f32>(f32(index) * stride, middle - level(index) * swing);
        let b = vec2<f32>(f32(index + 1) * stride, middle - level(index + 1) * swing);
        away = min(away, reach(p, a, b));
    }
    let here = mix(level(first), level(first + 1), fract(p.x / stride));
    let curve = middle - here * swing;
    let under = step(min(curve, middle), p.y) * step(p.y, max(curve, middle));
    let fade = smoothstep(0.0, 0.06, in.uv.x) * smoothstep(1.0, 0.94, in.uv.x);
    let glass = mix(vec3<f32>(0.035, 0.05, 0.045), vec3<f32>(0.012, 0.018, 0.016), in.uv.y);
    let lines = 0.05 * max(grid(p.x - size.x * 0.5, size.x / 12.0, unit), grid(p.y - middle, size.y / 6.0, unit))
        + 0.07 * (1.0 - smoothstep(unit * 0.5, unit * 0.5 + 1.0, abs(p.y - middle)));
    let mint = vec3<f32>(0.55, 0.95, 0.72);
    let core = 1.0 - smoothstep(unit * 0.9, unit * 2.1, away);
    let halo = 0.55 * exp(-away / (unit * 4.5)) * (1.0 - smoothstep(unit * 9.0, unit * 15.0, away));
    var color = glass + vec3<f32>(0.6, 0.9, 0.75) * lines;
    color += mint * (halo + 0.09 * under) * fade;
    color = mix(color, vec3<f32>(0.9, 1.0, 0.94), core * fade);
    if scope.frame.z > 0.5 {
        color = pow(color, vec3<f32>(2.2));
    }
    return vec4<f32>(color, 1.0);
}
