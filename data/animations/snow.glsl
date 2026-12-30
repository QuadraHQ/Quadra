const int MOTES = 140;

vec3 glow(vec2 spot) {
  float down = spot.y / u_resolution.y;
  float drift = smoothstep(0.75, 1.0, down) * 0.07;
  vec3 sky = mix(u_base.rgb, tint(1u), 0.05 * (1.0 - down));
  return sky + tint(1u) * drift;
}

Mote place_mote(uint flake) {
  float time = u_time;
  float depth = pow(random(flake, 1u), 1.8);
  float fall = mix(14.0, 55.0, depth);
  float span = u_resolution.y + 40.0;
  float travelled = time * fall + random(flake, 2u) * span;
  float down = travelled - floor(travelled / span) * span - 20.0;
  float sway = sin(time * mix(0.3, 0.8, random(flake, 3u)) + random(flake, 4u) * TAU) * mix(8.0, 30.0, depth);
  float wind = time * mix(3.0, 12.0, depth);
  float across = fract((random(flake, 5u) * u_resolution.x + wind + sway) / (u_resolution.x + 40.0)) * (u_resolution.x + 40.0) - 20.0;
  Mote mote = mote_at(vec2(across, down), mix(0.7, 2.2, depth));
  mote.tint = mix(tint(0u), tint(1u), random(flake, 6u) * 0.5);
  mote.strength = mix(0.25, 0.85, depth);
  return mote;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
