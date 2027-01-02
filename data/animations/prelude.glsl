uniform float u_time;
uniform vec4 u_color0;
uniform vec4 u_color1;
uniform vec4 u_color2;
uniform vec4 u_base;
uniform vec2 u_resolution;
uniform float u_over_picture;

const float TAU = 6.2831855;
const float MOTE_REACH = 4.0;
const float DISC_REACH = 1.1;

struct Mote {
  vec2 center;
  vec2 heading;
  float radius;
  float stretch;
  float reach;
  vec3 tint;
  float strength;
};

float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }

float hash(vec2 seed) {
  vec3 mixed = fract(seed.xyx * 0.1031);
  mixed += dot(mixed, mixed.yzx + 33.33);
  return fract((mixed.x + mixed.y) * mixed.z);
}

float noise(vec2 spot) {
  vec2 cell = floor(spot);
  vec2 within = fract(spot);
  vec2 eased = within * within * (3.0 - 2.0 * within);
  float top = mix(hash(cell), hash(cell + vec2(1.0, 0.0)), eased.x);
  float bottom = mix(hash(cell + vec2(0.0, 1.0)), hash(cell + vec2(1.0, 1.0)), eased.x);
  return mix(top, bottom, eased.y);
}

uint scramble(uint value) {
  uint state = value * 747796405u + 2891336453u;
  uint word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
  return (word >> 22u) ^ word;
}

float random(uint index, uint salt) {
  return float(scramble(index ^ scramble(salt)) >> 8u) / 16777216.0;
}

vec2 topdown(vec2 uv) { return vec2(uv.x, 1.0 - uv.y); }

vec4 over(vec4 top, vec4 under) { return top + under * (1.0 - top.a); }

vec4 shade(vec4 color, float amount) {
  float a = color.a * amount;
  return vec4(color.rgb * a, a);
}

vec4 palette(int i) { return i == 0 ? u_color0 : (i == 1 ? u_color1 : u_color2); }

vec3 tint(uint i) { return palette(int(i)).rgb; }

vec4 painted(vec3 color, vec2 pixel) {
  float grain = (hash(floor(pixel)) - 0.5) / 255.0;
  return vec4(clamp(color + grain, 0.0, 1.0), 1.0);
}

Mote streak_at(vec2 center, float radius, vec2 heading, float stretch) {
  return Mote(center, heading, radius, stretch, MOTE_REACH, vec3(1.0), 1.0);
}

Mote mote_at(vec2 center, float radius) {
  return streak_at(center, radius, vec2(1.0, 0.0), 1.0);
}

Mote disc_at(vec2 center, float radius) {
  return Mote(center, vec2(1.0, 0.0), radius, 1.0, DISC_REACH, vec3(1.0), 1.0);
}
