vec2 turned(vec2 spot, float angle) {
  vec2 along = vec2(cos(angle), sin(angle));
  return vec2(along.x * spot.x - along.y * spot.y, along.y * spot.x + along.x * spot.y);
}

float leaves(vec2 spot) {
  float time = u_time;
  vec2 breeze = vec2(sin(time * 0.45 + spot.y * 0.004), cos(time * 0.37 + spot.x * 0.003)) * 14.0;
  vec2 canopy = turned(spot + breeze, 0.6) / vec2(170.0, 110.0) + vec2(time * 0.01, 0.0);
  vec2 flutter = vec2(sin(time * 1.1 + spot.x * 0.02), cos(time * 0.9 + spot.y * 0.02)) * 0.06;
  return noise(canopy) * 0.62 + noise(canopy * 2.4 + flutter + 5.3) * 0.38;
}

vec3 glow(vec2 spot) {
  float aspect = u_resolution.x / u_resolution.y;
  float from_corner = distance(spot / u_resolution.y, vec2(aspect, 0.0));
  float reach = 1.0 - smoothstep(0.15, 1.3, from_corner);
  float shade = smoothstep(0.48, 0.58, leaves(spot));
  vec3 sunlit = mix(u_base.rgb, tint(0u), 0.3);
  vec3 shaded = mix(u_base.rgb, tint(1u), 0.18);
  return mix(u_base.rgb, mix(sunlit, shaded, shade), reach * 0.75);
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
