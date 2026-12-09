const IOR: f32 = 1.333;
const GLOSS: f32 = 260.0;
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

fn bent(normal: vec3<f32>) -> vec2<f32> {
    let through = refract(vec3<f32>(0.0, 0.0, -1.0), normal, 1.0 / IOR);
    return through.xy / max(-through.z, 0.25);
}

fn dispersed(at: vec2<f32>, bend: vec2<f32>, spread: f32) -> vec3<f32> {
    let red = sample_backdrop(at + bend * (1.0 - spread)).r;
    let green = sample_backdrop(at + bend).g;
    let blue = sample_backdrop(at + bend * (1.0 + spread)).b;
    return vec3<f32>(red, green, blue);
}

fn mirrored(normal: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(2.0 * normal.z * normal.xy, 2.0 * normal.z * normal.z - 1.0);
}

fn reflected(color: vec3<f32>, normal: vec3<f32>, water: vec3<f32>, glint: vec3<f32>, room: f32, shine: f32) -> vec3<f32> {
    let fresnel = 0.02 + 0.98 * pow(1.0 - normal.z, 5.0);
    let mirror = mirrored(normal);
    let sky = mix(water, glint, clamp(0.5 - mirror.y, 0.0, 1.0));
    let sun = pow(max(dot(mirror, SUN), 0.0), GLOSS);
    return mix(color, sky, room * fresnel) + glint * (shine * sun);
}
