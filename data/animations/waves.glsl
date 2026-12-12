void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  vec2 st = topdown(uv);
  float x = st.x * resolution.x;
  vec4 result = vec4(0.0);
  for (int layer = 0; layer < 3; layer++) {
    float l = float(layer);
    float level = 0.1 + 0.07 * l;
    float amplitude = (8.0 + 5.0 * l) / resolution.y;
    float direction = mod(l, 2.0) < 0.5 ? 1.0 : -1.0;
    float surface = level + amplitude * sin(x * 0.012 + u_time * (0.5 + 0.2 * l) * direction + l * 2.0);
    if (st.y > surface) result = over(shade(palette(layer), 0.07), result);
  }
  vec2 p = vec2(st.x * resolution.x / resolution.y, st.y);
  for (int i = 0; i < 10; i++) {
    float f = float(i);
    float rise = fract(u_time * (0.02 + 0.03 * hash(f + 13.0)) + hash(f + 14.0));
    float bx = hash(f + 15.0) + sin(u_time * 0.6 + f) * 10.0 / resolution.y;
    float size = (5.0 + 12.0 * hash(f + 16.0)) / resolution.y;
    float fade = min(rise * (1.0 - rise) * 4.0, 1.0);
    vec2 centre = vec2(bx * resolution.x / resolution.y, 1.0 - rise);
    result = over(shade(u_color0, 0.22 * fade * smoothstep(size, 0.0, distance(p, centre))), result);
  }
  fragColor = result;
}
