const int MOTES = 26;

vec3 glow(vec2 spot) {
  vec2 uv = spot / u_resolution;
  vec3 haze = tint(0u) * (1.0 - uv.x) * uv.y * 0.05 + tint(1u) * uv.x * (1.0 - uv.y) * 0.05;
  return u_base.rgb + haze;
}

Mote place_mote(uint light) {
  float time = u_time;
  float radius = mix(14.0, 46.0, pow(random(light, 1u), 1.6));
  vec2 span = u_resolution + radius * 4.0;
  vec2 drift = vec2(mix(-6.0, 6.0, random(light, 2u)), -mix(4.0, 11.0, random(light, 3u)));
  vec2 start = vec2(random(light, 4u), random(light, 5u)) * span;
  vec2 wander = vec2(sin(time * 0.11 + random(light, 6u) * TAU), cos(time * 0.09 + random(light, 7u) * TAU)) * 12.0;
  vec2 travelled = start + drift * time;
  vec2 place = travelled - floor(travelled / span) * span - radius * 2.0 + wander;
  float breathing = 0.75 + 0.25 * sin(time * mix(0.2, 0.5, random(light, 8u)) + random(light, 9u) * TAU);
  Mote mote = disc_at(place, radius);
  mote.tint = tint(uint(random(light, 10u) * 2.999));
  mote.strength = mix(0.06, 0.16, random(light, 11u)) * breathing;
  return mote;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
