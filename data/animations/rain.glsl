const int MOTES = 110;

float lightning() {
  float time = u_time;
  float storm = pow(max(sin(time * 0.37) * sin(time * 0.23 + 1.3), 0.0), 18.0);
  float flicker = 0.6 + 0.4 * sin(time * 47.0);
  return storm * flicker;
}

vec3 glow(vec2 spot) {
  float down = spot.y / u_resolution.y;
  float mist = smoothstep(0.4, 1.0, down) * 0.05;
  float flash = lightning() * (1.0 - down * 0.6) * 0.3;
  return u_base.rgb + tint(0u) * mist + tint(1u) * flash;
}

Mote place_mote(uint drop) {
  float depth = random(drop, 1u);
  float fall = mix(520.0, 1000.0, depth);
  float span = u_resolution.y + 120.0;
  float travelled = u_time * fall + random(drop, 2u) * span;
  uint round = uint(travelled / span) * 8u;
  vec2 slant = vec2(0.16, 1.0);
  vec2 heading = normalize(slant);
  float start_x = random(drop, 3u + round) * (u_resolution.x + 160.0) - 80.0;
  float down = travelled - floor(travelled / span) * span - 60.0;
  vec2 center = vec2(start_x + down * slant.x, down);
  Mote mote = streak_at(center, mix(0.5, 0.9, depth), heading, mix(7.0, 13.0, depth));
  mote.tint = tint(0u);
  mote.strength = mix(0.12, 0.34, depth) * (1.0 + lightning());
  return mote;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
