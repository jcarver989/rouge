const GAMMA = vec3<f32>(2.2);
const KNEE = vec3<f32>(0.4);

fn effect(in: EffectInput) -> vec4<f32> {
    let photo = sample_content(in.local);
    let light = pow(photo.rgb, GAMMA) * exp2(param(0).x);
    let over = max(light - KNEE, vec3<f32>(0.0));
    let film = min(light, KNEE) + 0.6 * over / (over + 0.6);
    return vec4<f32>(pow(film, 1.0 / GAMMA), photo.a);
}
