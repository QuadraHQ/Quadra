const float FACET_SIZE = 96.0;
const float ROOT_THREE_HALVES = 0.8660254;

vec3 glow(vec2 spot) {
  float row = spot.y / (FACET_SIZE * ROOT_THREE_HALVES);
  float across = spot.x / FACET_SIZE - row * 0.5;
  vec2 cell = floor(vec2(across, row));
  vec2 within = fract(vec2(across, row));
  bool is_upper = within.x + within.y > 1.0;
  float side = (is_upper ? 1.0 : 0.0);
  vec2 facet = cell * 2.0 + vec2(side, side * 0.5);

  vec2 center = vec2(
    (cell.x + (1.0 + side) / 3.0 + (cell.y + (1.0 + side) / 3.0) * 0.5) * FACET_SIZE,
    (cell.y + (1.0 + side) / 3.0) * FACET_SIZE * ROOT_THREE_HALVES
  );
  float shade = noise(facet * 0.21 + vec2(u_time * 0.045, u_time * 0.03));
  float sweep_line = dot(center / u_resolution.y, vec2(0.8, 0.6)) - u_time * 0.07;
  float sweep = pow(0.5 + 0.5 * sin(sweep_line * TAU * 0.8), 6.0);

  float to_edge = min(min(within.x, within.y), abs(1.0 - within.x - within.y) * 0.7071) * FACET_SIZE * ROOT_THREE_HALVES;
  float edge = 1.0 - smoothstep(0.4, 1.4, to_edge);

  vec3 base = u_base.rgb;
  vec3 color = mix(base, tint(0u), 0.015 + 0.05 * shade * shade);
  color = mix(color, tint(1u), sweep * (0.03 + 0.04 * shade));
  return mix(color, tint(2u), edge * (0.04 + 0.1 * sweep));
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
