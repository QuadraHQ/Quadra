const int MOTES = 40;

vec3 glow(vec2 spot) {
  vec2 uv = spot / u_resolution;
  vec2 centered = uv - vec2(0.5, 0.65);
  float dusk = smoothstep(0.35, 1.0, uv.y) * 0.05;
  float vignette = 1.0 - dot(centered, centered) * 0.35;
  return (u_base.rgb + tint(0u) * dusk) * vignette;
}

Mote place_mote(uint fly) {
  float time = u_time;
  vec2 home = vec2(random(fly, 1u), mix(0.25, 0.95, random(fly, 2u))) * u_resolution;
  vec2 roam = vec2(
    sin(time * mix(0.08, 0.2, random(fly, 3u)) + random(fly, 4u) * TAU) * 70.0
      + sin(time * mix(0.3, 0.6, random(fly, 5u)) + random(fly, 6u) * TAU) * 18.0,
    cos(time * mix(0.07, 0.18, random(fly, 7u)) + random(fly, 8u) * TAU) * 45.0
      + sin(time * mix(0.4, 0.7, random(fly, 9u))) * 10.0
  );
  float pulse = 0.5 + 0.5 * sin(time * mix(0.6, 1.3, random(fly, 10u)) + random(fly, 11u) * TAU);
  float blink = pow(smoothstep(0.35, 1.0, pulse), 2.0);
  Mote mote = mote_at(home + roam, mix(1.5, 2.6, random(fly, 12u)));
  mote.tint = mix(tint(0u), tint(1u), step(0.7, random(fly, 13u)));
  mote.strength = 0.08 + blink * mix(0.7, 1.0, random(fly, 14u));
  return mote;
}

void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv) {
  fragColor = painted(glow(topdown(uv) * resolution), fragCoord);
}
