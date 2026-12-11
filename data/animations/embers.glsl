void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  vec2 p = topdown(uv) * resolution;
  vec4 result = vec4(0.0);
  for (int i = 0; i < 28; i++) {
    float f = float(i);
    float rise = fract(u_time * (0.03 + 0.05 * hash(f + 2.0)) + hash(f + 3.0));
    float sway = sin(u_time * 0.4 + hash(f + 4.0) * 6.2832) * 24.0;
    vec2 centre = vec2(resolution.x * hash(f + 5.0) + sway, resolution.y * (1.0 - rise));
    float size = 3.0 + 6.0 * hash(f + 6.0);
    float fade = min(rise * (1.0 - rise) * 4.0, 1.0);
    result = over(shade(palette(i), 0.7 * fade * smoothstep(size * 2.5, 0.0, distance(p, centre))), result);
  }
  fragColor = result;
}
