float fold(vec2 spot) {
  float time = u_time * 0.06;
  vec2 first = vec2(noise(spot + vec2(time, -time * 0.7)), noise(spot + vec2(5.2 - time * 0.5, 1.3 + time)));
  vec2 second = vec2(noise(spot + first * 2.2 + vec2(1.7, 9.2) + time * 0.4), noise(spot + first * 2.2 + vec2(8.3, 2.8) - time * 0.3));
  return noise(spot + second * 2.0);
}

vec3 glow(vec2 spot) {
  vec2 place = spot / u_resolution.y * 2.2;
  float value = fold(place);
  float sheen = pow(1.0 - abs(fold(place + vec2(0.02, 0.0)) - value) * 30.0, 6.0);
  vec3 cloth = mix(mix(tint(0u), tint(1u), smoothstep(0.25, 0.6, value)), tint(2u), smoothstep(0.6, 0.85, value));
  float depth = 0.22 + 0.16 * smoothstep(0.3, 0.8, value);
  return mix(u_base.rgb, cloth, depth) + tint(2u) * clamp(sheen, 0.0, 1.0) * 0.06;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
