const int MOTES = 46;

vec3 glow(vec2 spot) {
  vec2 uv = spot / u_resolution;
  float blush = (1.0 - uv.x) * (1.0 - uv.y) * 0.08 + uv.x * uv.y * 0.04;
  return mix(u_base.rgb, tint(0u), blush);
}

Mote place_mote(uint petal) {
  float time = u_time;
  float life = mix(9.0, 16.0, random(petal, 1u));
  float age = time / life + random(petal, 2u);
  uint round = uint(age) * 8u;
  float progress = fract(age);
  vec2 start = vec2(random(petal, 3u + round) * (u_resolution.x + 200.0) - 260.0, -30.0);
  vec2 flight = vec2(mix(140.0, 320.0, random(petal, 4u + round)), u_resolution.y + 60.0);
  vec2 flutter = vec2(sin(time * 1.3 + random(petal, 5u) * TAU) * 18.0, cos(time * 0.9 + random(petal, 6u) * TAU) * 8.0);
  float spin = time * mix(0.6, 1.8, random(petal, 7u)) + random(petal, 8u) * TAU;
  float tumble = abs(sin(time * mix(0.8, 1.6, random(petal, 9u)) + random(petal, 10u) * TAU));
  vec2 heading = vec2(cos(spin), sin(spin));
  vec2 center = start + flight * progress + flutter;
  Mote mote = streak_at(center, mix(2.2, 3.6, random(petal, 11u)) * (0.45 + 0.55 * tumble), heading, 1.7);
  mote.tint = mix(tint(1u), tint(2u), random(petal, 12u));
  mote.strength = smoothstep(0.0, 0.05, progress) * (1.0 - smoothstep(0.9, 1.0, progress)) * mix(0.35, 0.6, tumble);
  return mote;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
