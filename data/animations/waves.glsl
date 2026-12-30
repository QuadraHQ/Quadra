float crest(float across, float layer) {
  float time = u_time * (0.16 + layer * 0.05);
  return 0.6 + layer * 0.11
    + 0.04 * sin(across * (1.8 + layer * 0.5) + time + layer * 1.7)
    + 0.018 * sin(across * (4.3 - layer) - time * 1.6 + layer * 4.1)
    + 0.006 * sin(across * 11.0 + time * 2.7);
}

vec3 wave(vec3 base, vec2 spot, uint layer) {
  float across = spot.x / u_resolution.y;
  float down = spot.y / u_resolution.y;
  float surface = crest(across, float(layer));
  float depth = down - surface;
  float body = smoothstep(-0.006, 0.006, depth);
  float foam = exp(-pow(depth / 0.012, 2.0)) * 0.35;
  float shading = 1.0 - clamp(depth * 1.4, 0.0, 0.45);
  vec3 water = mix(base, tint(layer) * shading, 0.28 + 0.1 * float(layer));
  return mix(base, water, body) + tint(layer) * foam * 0.25;
}

vec3 glow(vec2 spot) {
  float down = spot.y / u_resolution.y;
  vec3 color = mix(u_base.rgb, tint(0u), 0.06 * smoothstep(0.2, 1.0, down));
  color = wave(color, spot, 0u);
  color = wave(color, spot, 1u);
  color = wave(color, spot, 2u);
  return color;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
