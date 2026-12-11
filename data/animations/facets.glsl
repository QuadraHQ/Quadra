void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  vec2 p = topdown(uv) * resolution;
  vec4 result = vec4(0.0);
  for (int i = 0; i < 7; i++) {
    float f = float(i);
    float size = 80.0 + 160.0 * hash(f + 9.0);
    vec2 centre = vec2(resolution.x * hash(f + 10.0) + sin(u_time * 0.1 + f) * 30.0,
                       resolution.y * hash(f + 11.0) + cos(u_time * 0.08 + f) * 30.0);
    float angle = radians(45.0 + u_time * 4.0 * (hash(f + 12.0) - 0.5));
    vec2 d = p - centre;
    vec2 r = vec2(cos(angle) * d.x + sin(angle) * d.y, -sin(angle) * d.x + cos(angle) * d.y);
    float inside = step(abs(r.x), size * 0.5) * step(abs(r.y), size * 0.5);
    result = over(shade(palette(i), 0.07 * inside), result);
  }
  fragColor = result;
}
