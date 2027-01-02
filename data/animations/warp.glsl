const int MOTES = 120;

vec3 glow(vec2 spot) {
  vec2 centered = (spot - u_resolution * 0.5) / u_resolution.y;
  float pull = exp(-dot(centered, centered) * 9.0);
  float swirl = 0.5 + 0.5 * sin(atan(centered.y, centered.x) * 3.0 + u_time * 0.4);
  return u_base.rgb + tint(0u) * pull * (0.1 + 0.05 * swirl);
}

Mote place_mote(uint star) {
  float age = u_time * mix(0.12, 0.22, random(star, 1u)) + random(star, 2u);
  uint journey = uint(age) * 8u;
  float progress = fract(age);
  float angle = random(star, 3u + journey) * TAU;
  vec2 heading = vec2(cos(angle), sin(angle));
  float reach = length(u_resolution) * 0.55;
  float start = mix(0.02, 0.12, random(star, 4u + journey)) * reach;
  vec2 center = u_resolution * 0.5 + heading * (start + pow(progress, 2.2) * reach);
  float speed = pow(progress, 1.4);
  Mote mote = streak_at(center, mix(0.45, 1.3, speed), heading, 1.0 + speed * 9.0);
  mote.tint = mix(tint(1u), tint(2u), step(0.8, random(star, 5u)));
  mote.strength = smoothstep(0.0, 0.25, progress) * mix(0.45, 1.0, random(star, 6u));
  return mote;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
