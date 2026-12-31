// The colour of the sky in a direction, without the thick clouds. Used by the sky itself, the haze in the clouds and the
// mirror of the water. The haze of the land (HAZE in look.rs) is HORIZON.

const HORIZON: vec3<f32> = vec3<f32>(0.46, 0.53, 0.60);
const MIDDLE: vec3<f32> = vec3<f32>(0.085, 0.215, 0.44);
const ZENITH: vec3<f32> = vec3<f32>(0.014, 0.060, 0.19);
const SUNLIGHT: vec3<f32> = vec3<f32>(1.0, 0.84, 0.62);

fn sky_colour(way: vec3<f32>, sun: vec3<f32>) -> vec3<f32> {
    let up = max(way.y, 0.0);
    var c = mix(HORIZON, MIDDLE, 1.0 - exp(-up * 6.5));
    c = mix(c, ZENITH, smoothstep(0.12, 0.85, up));
    let s = max(dot(way, sun), 0.0);
    c += SUNLIGHT * (pow(s, 6.0) * 0.10 + pow(s, 48.0) * 0.30);
    return c;
}
