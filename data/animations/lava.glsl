float blob(float index, vec2 spot) {
  float time = u_time;
  float speed = 0.05 + fract(index * 0.618) * 0.05;
  float rise = 0.5 + 0.5 * sin(time * speed * TAU * 0.4 + index * 2.4);
  vec2 center = vec2(
    (0.12 + fract(index * 0.381) * 0.76) * u_resolution.x / u_resolution.y + 0.06 * sin(time * 0.13 + index),
    1.15 - rise * 1.3
  );
  float size = 0.07 + fract(index * 0.7548) * 0.07;
  vec2 offset = spot - center;
  return size * size / max(dot(offset, offset), 0.0001);
}

vec3 glow(vec2 spot) {
  vec2 place = spot / u_resolution.y;
  float field = 0.0;
  for (int index = 0; index < 7; index++) {
    field += blob(float(index), place);
  }
  float down = spot.y / u_resolution.y;
  float wax = smoothstep(0.85, 1.15, field);
  float rim = smoothstep(0.45, 0.95, field) * (1.0 - wax);
  vec3 heat = mix(tint(1u), tint(0u), smoothstep(0.1, 0.9, down));
  vec3 lamp = mix(u_base.rgb, mix(u_base.rgb, tint(2u), 0.25), down);
  return mix(lamp, heat * 0.85, wax * 0.4) + heat * rim * 0.1;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
