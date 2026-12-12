void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  float scale = max(resolution.x, resolution.y);
  vec2 p = topdown(uv) * resolution / scale;
  vec4 result = vec4(0.0);
  for (int i = 0; i < 3; i++) {
    float f = float(i);
    float phase = u_time * (0.05 + 0.02 * f) + hash(f + 1.0) * 6.2832;
    vec2 centre = vec2(0.5 + 0.4 * sin(phase), 0.25 + 0.2 * cos(phase * 1.3 + f)) * resolution / scale;
    float strength = 0.18 * smoothstep(0.55, 0.0, distance(p, centre));
    result = over(shade(palette(i), strength), result);
  }
  fragColor = result;
}
