const int MOTES = 70;

vec3 sky(vec2 uv) {
  float along = clamp((uv.x + uv.y) * 0.5, 0.0, 1.0);
  vec3 upper = mix(mix(u_base.rgb, tint(1u), 0.18), u_base.rgb, smoothstep(0.0, 0.5, along));
  return mix(upper, mix(u_base.rgb, tint(0u), 0.14), smoothstep(0.5, 1.0, along));
}

vec3 curtain(vec2 spot, float edge, float speed, float phase) {
  float across = spot.x / u_resolution.y;
  float down = spot.y / u_resolution.y;
  float time = u_time * speed;
  float hem = edge
    + 0.06 * sin(across * 1.6 + time + phase)
    + 0.03 * sin(across * 3.7 - time * 1.7 + phase * 2.3)
    + 0.012 * sin(across * 8.9 + time * 2.9 + phase);
  float height = hem - down;
  float rising = exp(-max(height, 0.0) / 0.13);
  float below = min(height, 0.0) / 0.02;
  float hanging = rising * exp(-below * below);
  float rays = mix(0.4, 1.0, noise(vec2(across * 24.0 + phase * 7.0, time * 1.4 + phase)));
  float shimmer = 0.75 + 0.25 * sin(u_time * 0.23 + phase * 3.1);
  return mix(tint(0u), tint(1u), smoothstep(0.0, 0.2, height)) * hanging * rays * shimmer;
}

vec3 glow(vec2 spot) {
  vec3 lights = curtain(spot, 0.2, 0.11, 0.0) * 0.34
    + curtain(spot, 0.32, 0.08, 2.1) * 0.24
    + curtain(spot, 0.43, 0.06, 4.4) * 0.16;
  return sky(spot / u_resolution) + lights;
}

Mote place_mote(uint star) {
  vec2 place = vec2(random(star, 1u), random(star, 2u) * random(star, 3u) * 0.8) * u_resolution;
  float twinkle = 0.5 + 0.5 * sin(u_time * mix(0.6, 2.2, random(star, 4u)) + random(star, 5u) * TAU);
  Mote mote = mote_at(place, mix(0.5, 0.95, random(star, 6u)));
  mote.tint = tint(2u);
  mote.strength = mix(0.2, 0.7, random(star, 7u)) * twinkle;
  return mote;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
