void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  float y = topdown(uv).y * resolution.y;
  float lines = step(mod(y, 4.0), 2.0) * 0.05;
  float band_y = (fract(u_time * 0.12) * (resolution.y + 160.0)) - 80.0;
  float band = 0.06 * smoothstep(80.0, 0.0, abs(y - band_y));
  fragColor = shade(u_color0, lines + band);
}
