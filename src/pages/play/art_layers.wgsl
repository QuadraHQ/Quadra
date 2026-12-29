struct Layer {
    part: vec4<f32>,
    opacity: f32,
    is_corner: f32,
    reach: vec2<f32>,
    color: vec4<f32>,
}

@group(0) @binding(0) var<uniform> layer: Layer;
@group(0) @binding(1) var picture: texture_2d<f32>;
@group(0) @binding(2) var smooth_sampler: sampler;

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) across: vec2<f32>,
}

@vertex
fn whole_area(@builtin(vertex_index) index: u32) -> Corner {
    let across = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var corner: Corner;
    corner.position = vec4<f32>(across.x * 2.0 - 1.0, 1.0 - across.y * 2.0, 0.0, 1.0);
    corner.across = across;
    return corner;
}

fn grain(at: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(at, vec2<f32>(0.06711056, 0.00583715)))) - 0.5;
}

@fragment
fn paint(corner: Corner) -> @location(0) vec4<f32> {
    let at = layer.part.xy + corner.across * layer.part.zw;
    let shown = textureSample(picture, smooth_sampler, at).rgb;
    if layer.is_corner == 0.0 {
        return vec4<f32>(shown, layer.opacity);
    }
    let away = vec2<f32>(corner.across.x, 1.0 - corner.across.y) / layer.reach;
    let distance = min(length(away), 1.0);
    let left = 1.0 - distance * distance * distance * (distance * (6.0 * distance - 15.0) + 10.0);
    let smoothed = left * layer.opacity + grain(corner.position.xy) / 255.0;
    let left_of_the_art = pow(1.0 - clamp(smoothed, 0.0, 1.0), layer.color.a);
    return vec4<f32>(layer.color.rgb, 1.0 - left_of_the_art);
}
