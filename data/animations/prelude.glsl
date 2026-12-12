// Quadra adds this to the top of every animation. Your shader only needs
//   void mainImage(out vec4 fragColor, in vec2 fragCoord, in vec2 resolution, in vec2 uv)
// and must write a PREMULTIPLIED colour (use shade() below).
uniform float u_time;   // seconds, wraps every hour
uniform vec4 u_color0;  // the theme's animation colours (--animation-colors,
uniform vec4 u_color1;  // or its accent and text colours); always all three
uniform vec4 u_color2;

float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }

// uv with (0, 0) at the top left, y growing downwards.
vec2 topdown(vec2 uv) { return vec2(uv.x, 1.0 - uv.y); }

// `top` laid over `under`, both premultiplied.
vec4 over(vec4 top, vec4 under) { return top + under * (1.0 - top.a); }

// A colour at the given strength, premultiplied.
vec4 shade(vec4 color, float amount) {
  float a = color.a * amount;
  return vec4(color.rgb * a, a);
}

vec4 palette(int i) { return i == 0 ? u_color0 : (i == 1 ? u_color1 : u_color2); }
