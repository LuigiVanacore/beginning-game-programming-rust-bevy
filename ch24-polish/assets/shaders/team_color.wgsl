// Team color shader: draws one cell of the sprite sheet, and repaints its
// orange details in the team's color.

struct TeamColorParams {
    team_color: vec4<f32>,
    // The cell of the sheet: min x, min y, max x, max y, from 0 to 1.
    uv_rect: vec4<f32>,
    tint: vec4<f32>,
};

// Group 2 holds the material's bindings in 2D, in the order of the
// `#[uniform]`, `#[texture]` and `#[sampler]` attributes of the Rust struct.
@group(2) @binding(0) var<uniform> params: TeamColorParams;
@group(2) @binding(1) var sheet: texture_2d<f32>;
@group(2) @binding(2) var sheet_sampler: sampler;

// Only the texture coordinate is needed from the vertex shader's output.
struct FragmentInput {
    @location(2) uv: vec2<f32>,
};

@fragment
fn fragment(in: FragmentInput) -> @location(0) vec4<f32> {
    // The mesh's uv goes from 0 to 1 over the rectangle: map it to the cell.
    let uv = mix(params.uv_rect.xy, params.uv_rect.zw, in.uv);
    let color = textureSample(sheet, sheet_sampler, uv);

    // Orange: red is the strongest channel, green beats blue, and the color
    // is saturated. Gray metal has a low saturation and stays as it is.
    let brightest = max(color.r, max(color.g, color.b));
    let darkest = min(color.r, min(color.g, color.b));
    let saturation = (brightest - darkest) / max(brightest, 0.0001);
    let orange = color.r >= brightest && color.g > color.b;
    let amount = select(0.0, smoothstep(0.35, 0.6, saturation), orange);

    // The team color, as bright as the pixel it replaces.
    let painted = params.team_color.rgb * brightest * 1.3;
    let rgb = mix(color.rgb, painted, amount);
    return vec4<f32>(rgb, color.a) * params.tint;
}
