use super::look::{Look, PROPERTIES_THAT_DECIDE_LOOK};
use super::palette::{Color, background_is_replaced};
use crate::backend::{animations, themes};
use crate::i18n::tr;
use crate::state::AppState;
use glow::HasContext;
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::OnceLock;

const FRAME_INTERVAL_MICROS: i64 = 33_000;
const TIME_WRAP_SECONDS: f64 = 3600.0;
const PALETTE_SIZE: usize = 3;
const PREVIEW_ZOOMED_OUT: f32 = 2.0;
const PREVIEW_STARTS_AT_SECONDS: f64 = 20.0;

const DESKTOP_HEADER: &str = "#version 330 core\nprecision highp float;\n";
const GLES_HEADER: &str = "#version 300 es\nprecision highp float;\n";
const VERTEX_BODY: &str = "
out vec2 v_uv;
void main() {
  vec2 corner = vec2(float((gl_VertexID << 1) & 2), float(gl_VertexID & 2));
  v_uv = corner;
  gl_Position = vec4(corner * 2.0 - 1.0, 0.0, 1.0);
}";
const FRAGMENT_FOOTER: &str = "
in vec2 v_uv;
out vec4 o_color;
void main() {
  vec4 color = vec4(0.0);
  mainImage(color, v_uv * u_resolution, u_resolution, v_uv);
  o_color = u_over_picture > 0.5 ? vec4(max(color.rgb - u_base.rgb * color.a, 0.0), 0.0) : color;
}";
const MOTES_DECLARATION: &str = "const int MOTES = ";
const MOTE_VERTEX_FOOTER: &str = "
out vec2 v_offset;
flat out vec4 v_light;
void main() {
  Mote mote = place_mote(uint(gl_InstanceID));
  vec2 corner = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1)) * 2.0 - 1.0;
  vec2 offset = corner * mote.reach;
  vec2 across = vec2(-mote.heading.y, mote.heading.x);
  vec2 spot = mote.center
    + (mote.heading * offset.x * mote.stretch + across * offset.y) * mote.radius;
  v_offset = offset;
  v_light = vec4(mote.tint, mote.strength * (mote.reach == DISC_REACH ? -1.0 : 1.0));
  gl_Position = vec4(spot.x / u_resolution.x * 2.0 - 1.0, 1.0 - spot.y / u_resolution.y * 2.0, 0.0, 1.0);
}";
const MOTE_FRAGMENT_BODY: &str = "
uniform vec4 u_base;
in vec2 v_offset;
flat in vec4 v_light;
out vec4 o_color;
void main() {
  float squared = dot(v_offset, v_offset);
  float away = sqrt(squared);
  float disc = (1.0 - smoothstep(0.88, 1.0, away)) * (0.7 + 0.3 * smoothstep(0.5, 0.95, away));
  float spark = exp(-squared) + exp(-squared / 6.0) * 0.2;
  float light = v_light.a < 0.0 ? disc * -v_light.a : spark * v_light.a;
  float ink = clamp(light * 0.75, 0.0, 0.8);
  bool is_light_window = dot(u_base.rgb, vec3(0.2126, 0.7152, 0.0722)) > 0.55;
  o_color = is_light_window
    ? vec4(v_light.rgb * 0.5 * ink, ink)
    : vec4(v_light.rgb * light, 0.0);
}";

#[derive(Clone, PartialEq)]
struct Wanted {
    name: String,
    palette: [Color; PALETTE_SIZE],
    base: Color,
    is_over_picture: bool,
    is_still: bool,
}

struct Program {
    program: glow::Program,
    base: Option<glow::UniformLocation>,
    over_picture: Option<glow::UniformLocation>,
    resolution: Option<glow::UniformLocation>,
    time: Option<glow::UniformLocation>,
    colors: [Option<glow::UniformLocation>; PALETTE_SIZE],
}

struct Gl {
    context: glow::Context,
    vertex_array: glow::VertexArray,
    program: Option<Program>,
    motes: Option<(Program, i32)>,
}

struct Inner {
    gl: RefCell<Option<Gl>>,
    wanted: RefCell<Option<Wanted>>,
    needs_compile: Cell<bool>,
    seconds: Cell<f64>,
    last_frame: Cell<i64>,
    zoomed_out: f32,
    tick: RefCell<Option<gtk::TickCallbackId>>,
}

impl Inner {
    fn new(seconds: f64, zoomed_out: f32) -> Self {
        Self {
            gl: RefCell::default(),
            wanted: RefCell::default(),
            needs_compile: Cell::default(),
            seconds: Cell::new(seconds),
            last_frame: Cell::default(),
            zoomed_out,
            tick: RefCell::default(),
        }
    }
}

fn loader() -> Option<&'static libloading::Library> {
    static LIBRARY: OnceLock<Option<libloading::Library>> = OnceLock::new();
    LIBRARY
        // SAFETY: loading a shared library GTK itself depends on.
        .get_or_init(|| unsafe { libloading::Library::new("libepoxy.so.0").ok() })
        .as_ref()
}

pub struct ScenePreview {
    area: gtk::GLArea,
    inner: Rc<Inner>,
    is_playing: Rc<Cell<bool>>,
    wanted: Rc<dyn Fn() -> Option<Wanted>>,
}

impl ScenePreview {
    pub fn area(&self) -> &gtk::GLArea {
        &self.area
    }

    pub fn play(&self, is_playing: bool) {
        if self.is_playing.replace(is_playing) != is_playing {
            show(&self.area, &self.inner, (self.wanted)());
        }
    }
}

pub fn scene_preview(state: &AppState, animation: &'static str) -> ScenePreview {
    let inner = Rc::new(Inner::new(PREVIEW_STARTS_AT_SECONDS, PREVIEW_ZOOMED_OUT));
    let area = scene_area(&inner);
    let is_playing = Rc::new(Cell::new(false));
    let wanted: Rc<dyn Fn() -> Option<Wanted>> = Rc::new(glib::clone!(
        #[strong]
        state,
        #[strong]
        is_playing,
        move || {
            let name = scene_called(&state, animation)?;
            let scene = scene_in_look(&state, name);
            Some(Wanted {
                is_over_picture: false,
                is_still: scene.is_still || !is_playing.get() || !state.animated_backgrounds(),
                ..scene
            })
        }
    ));
    let decided_by: Vec<&str> = PROPERTIES_THAT_DECIDE_LOOK
        .into_iter()
        .chain(["animated-backgrounds", "running"])
        .collect();
    state.follow_properties(
        &decided_by,
        glib::clone!(
            #[weak]
            area,
            #[strong]
            inner,
            #[strong]
            wanted,
            move |_| show(&area, &inner, wanted())
        ),
    );
    ScenePreview {
        area,
        inner,
        is_playing,
        wanted,
    }
}

pub fn scene_backdrop(state: &AppState) -> gtk::GLArea {
    let seconds = (glib::monotonic_time() as f64 / 1_000_000.0) % TIME_WRAP_SECONDS;
    let inner = Rc::new(Inner::new(seconds, 1.0));
    let area = scene_area(&inner);
    let decided_by: Vec<&str> = PROPERTIES_THAT_DECIDE_LOOK
        .into_iter()
        .chain([
            "animated-backgrounds",
            "background-animation",
            "background-picture",
            "running",
        ])
        .collect();
    state.follow_properties(
        &decided_by,
        glib::clone!(
            #[weak]
            area,
            #[strong]
            inner,
            move |state| show(&area, &inner, wanted_animation(state))
        ),
    );
    area
}

fn scene_area(inner: &Rc<Inner>) -> gtk::GLArea {
    let area = gtk::GLArea::builder()
        .has_depth_buffer(false)
        .auto_render(false)
        .hexpand(true)
        .vexpand(true)
        .can_target(false)
        .visible(false)
        .build();
    area.connect_realize(glib::clone!(
        #[strong]
        inner,
        move |area| realize(area, &inner)
    ));
    area.connect_unrealize(glib::clone!(
        #[strong]
        inner,
        move |area| {
            area.make_current();
            if let Some(gl) = inner.gl.take() {
                destroy(gl);
            }
        }
    ));
    area.connect_render(glib::clone!(
        #[strong]
        inner,
        move |area, _| {
            render(area, &inner);
            glib::Propagation::Stop
        }
    ));
    area.connect_map(glib::clone!(
        #[strong]
        inner,
        move |area| start(area, &inner)
    ));
    area.connect_unmap(glib::clone!(
        #[strong]
        inner,
        move |_| stop(&inner)
    ));

    area
}

fn realize(area: &gtk::GLArea, inner: &Rc<Inner>) {
    area.make_current();
    if let Some(error) = area.error() {
        eprintln!("The background animation can't run: {error}");
        turn_off(area, inner);
        return;
    }
    let Some(library) = loader() else {
        eprintln!("The background animation can't run: libepoxy isn't available");
        turn_off(area, inner);
        return;
    };
    // SAFETY: the loader returns addresses of GL functions in the context
    // GTK just made current; the library is never unloaded so they stay valid.
    let context = unsafe {
        glow::Context::from_loader_function(|name| {
            // libepoxy exports each GL function as a pointer variable called
            // `epoxy_<name>`; the variable holds the function to call.
            library
                .get::<*const *const c_void>(format!("epoxy_{name}").as_bytes())
                .map_or(std::ptr::null(), |variable| **variable)
        })
    };
    // SAFETY: the context is current.
    let vertex_array = unsafe { context.create_vertex_array() };
    match vertex_array {
        Ok(vertex_array) => {
            inner.gl.replace(Some(Gl {
                context,
                vertex_array,
                program: None,
                motes: None,
            }));
            inner.needs_compile.set(true);
        }
        Err(error) => {
            eprintln!("The background animation can't run: {error}");
            turn_off(area, inner);
        }
    }
}

fn destroy(gl: Gl) {
    // SAFETY: called with the GL context current.
    unsafe {
        for program in gl
            .program
            .iter()
            .chain(gl.motes.iter().map(|(motes, _)| motes))
        {
            gl.context.delete_program(program.program);
        }
        gl.context.delete_vertex_array(gl.vertex_array);
    }
}

fn turn_off(area: &gtk::GLArea, inner: &Rc<Inner>) {
    inner.wanted.replace(None);
    stop(inner);
    glib::idle_add_local_once(glib::clone!(
        #[weak]
        area,
        move || area.set_visible(false)
    ));
}

fn compile(area: &gtk::GLArea, gl: &mut Gl, wanted: &Wanted) -> Result<(), String> {
    let api_is_gles = area
        .context()
        .is_some_and(|context| context.api().contains(gdk::GLAPI::GLES));
    let header = if api_is_gles {
        GLES_HEADER
    } else {
        DESKTOP_HEADER
    };
    let body = animations::source(&wanted.name).ok_or_else(|| {
        tr!(
            "there is no animation called \"{name}\"",
            name = wanted.name
        )
    })?;
    gl.program = Some(linked(
        &gl.context,
        format!("{header}{VERTEX_BODY}"),
        format!("{header}{body}\n{FRAGMENT_FOOTER}"),
    )?);
    if let Some(count) = mote_count(&body) {
        let motes = linked(
            &gl.context,
            format!("{header}{body}\n{MOTE_VERTEX_FOOTER}"),
            format!("{header}{MOTE_FRAGMENT_BODY}"),
        )?;
        gl.motes = Some((motes, count));
    }
    Ok(())
}

fn mote_count(source: &str) -> Option<i32> {
    let (_, after) = source.split_once(MOTES_DECLARATION)?;
    after.split(';').next()?.trim().parse().ok()
}

fn linked(context: &glow::Context, vertex: String, fragment: String) -> Result<Program, String> {
    // SAFETY: the GL context is current while the area renders.
    unsafe {
        let program = context.create_program()?;
        let mut shaders = Vec::new();
        for (kind, source, label) in [
            (glow::VERTEX_SHADER, vertex, "vertex"),
            (glow::FRAGMENT_SHADER, fragment, "animation"),
        ] {
            let shader = context.create_shader(kind)?;
            context.shader_source(shader, &source);
            context.compile_shader(shader);
            if !context.get_shader_compile_status(shader) {
                let log = context.get_shader_info_log(shader);
                context.delete_shader(shader);
                for shader in shaders {
                    context.delete_shader(shader);
                }
                context.delete_program(program);
                return Err(tr!(
                    "the {label} shader didn't compile:\n{log}",
                    label = label,
                    log = log
                ));
            }
            context.attach_shader(program, shader);
            shaders.push(shader);
        }
        context.link_program(program);
        for shader in shaders {
            context.detach_shader(program, shader);
            context.delete_shader(shader);
        }
        if !context.get_program_link_status(program) {
            let log = context.get_program_info_log(program);
            context.delete_program(program);
            return Err(tr!("the animation didn't link:\n{log}", log = log));
        }
        Ok(Program {
            resolution: context.get_uniform_location(program, "u_resolution"),
            time: context.get_uniform_location(program, "u_time"),
            base: context.get_uniform_location(program, "u_base"),
            over_picture: context.get_uniform_location(program, "u_over_picture"),
            colors: std::array::from_fn(|slot| {
                context.get_uniform_location(program, &format!("u_color{slot}"))
            }),
            program,
        })
    }
}

fn render(area: &gtk::GLArea, inner: &Rc<Inner>) {
    let mut gl_slot = inner.gl.borrow_mut();
    let Some(gl) = gl_slot.as_mut() else {
        return;
    };
    if inner.needs_compile.replace(false) {
        forget_programs(gl);
        let compiled = inner
            .wanted
            .borrow()
            .as_ref()
            .map_or(Ok(()), |wanted| compile(area, gl, wanted));
        if let Err(error) = compiled {
            drop(gl_slot);
            eprintln!("The background animation can't run: {error}");
            turn_off(area, inner);
            return;
        }
    }
    let Some(program) = gl.program.as_ref() else {
        return;
    };
    let wanted = inner.wanted.borrow();
    let Some(wanted) = wanted.as_ref() else {
        return;
    };

    let scale = area.scale_factor();
    let size = (
        area.width() as f32 * inner.zoomed_out,
        area.height() as f32 * inner.zoomed_out,
    );
    let seconds = inner.seconds.get() as f32;
    // SAFETY: the GL context is current while the area renders.
    unsafe {
        let context = &gl.context;
        context.viewport(0, 0, area.width() * scale, area.height() * scale);
        context.clear_color(0.0, 0.0, 0.0, 0.0);
        context.clear(glow::COLOR_BUFFER_BIT);
        context.disable(glow::BLEND);
        context.bind_vertex_array(Some(gl.vertex_array));
        use_program(context, program, wanted, size, seconds);
        context.draw_arrays(glow::TRIANGLES, 0, 3);
        if let Some((motes, count)) = &gl.motes {
            context.enable(glow::BLEND);
            context.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            use_program(context, motes, wanted, size, seconds);
            context.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, *count);
            context.disable(glow::BLEND);
        }
        context.bind_vertex_array(None);
        context.use_program(None);
    }
}

fn forget_programs(gl: &mut Gl) {
    let motes = gl.motes.take().map(|(motes, _)| motes);
    for program in gl.program.take().into_iter().chain(motes) {
        // SAFETY: callers make the GL context current first.
        unsafe { gl.context.delete_program(program.program) };
    }
}

// SAFETY: callers make the GL context current first.
unsafe fn use_program(
    context: &glow::Context,
    program: &Program,
    wanted: &Wanted,
    (width, height): (f32, f32),
    seconds: f32,
) {
    unsafe {
        context.use_program(Some(program.program));
        context.uniform_2_f32(program.resolution.as_ref(), width, height);
        context.uniform_1_f32(program.time.as_ref(), seconds);
        context.uniform_1_f32(
            program.over_picture.as_ref(),
            if wanted.is_over_picture { 1.0 } else { 0.0 },
        );
        let base = std::iter::once((&program.base, &wanted.base));
        for (location, color) in base.chain(program.colors.iter().zip(&wanted.palette)) {
            context.uniform_4_f32(location.as_ref(), color.r, color.g, color.b, color.a);
        }
    }
}

fn start(area: &gtk::GLArea, inner: &Rc<Inner>) {
    let moves = inner
        .wanted
        .borrow()
        .as_ref()
        .is_some_and(|wanted| !wanted.is_still);
    if !moves || inner.tick.borrow().is_some() {
        area.queue_render();
        return;
    }
    inner.last_frame.set(0);
    let id = area.add_tick_callback(glib::clone!(
        #[strong]
        inner,
        move |area, clock| {
            let now = clock.frame_time();
            let last_frame = inner.last_frame.get();
            let passed = now - last_frame;
            if passed >= FRAME_INTERVAL_MICROS {
                inner.last_frame.set(now);
                if last_frame != 0 {
                    let seconds = inner.seconds.get() + passed as f64 / 1_000_000.0;
                    inner.seconds.set(seconds % TIME_WRAP_SECONDS);
                }
                area.queue_render();
            }
            glib::ControlFlow::Continue
        }
    ));
    inner.tick.replace(Some(id));
}

fn stop(inner: &Rc<Inner>) {
    if let Some(id) = inner.tick.take() {
        id.remove();
    }
}

fn show(area: &gtk::GLArea, inner: &Rc<Inner>, wanted: Option<Wanted>) {
    let is_unchanged = *inner.wanted.borrow() == wanted;
    if is_unchanged && area.is_visible() == wanted.is_some() {
        return;
    }
    stop(inner);
    let name_of = |wanted: &Option<Wanted>| wanted.as_ref().map(|wanted| wanted.name.clone());
    let previous = inner.wanted.replace(wanted);
    let has_animation = inner.wanted.borrow().is_some();
    if name_of(&previous) != name_of(&inner.wanted.borrow()) {
        inner.needs_compile.set(true);
    }
    area.set_visible(has_animation);
    if has_animation && area.is_mapped() {
        start(area, inner);
    }
    if !has_animation && area.is_realized() {
        area.make_current();
        if let Some(gl) = inner.gl.borrow_mut().as_mut() {
            forget_programs(gl);
        }
    }
}

fn scene_called(state: &AppState, chosen: &str) -> Option<String> {
    if chosen.is_empty() {
        return themes::shown(state).animation;
    }
    animations::source(chosen).map(|_| chosen.to_owned())
}

pub fn plays_chosen_animation(state: &AppState) -> bool {
    !state.background_animation().is_empty() && wanted_animation(state).is_some()
}

fn wanted_animation(state: &AppState) -> Option<Wanted> {
    if !state.animated_backgrounds() {
        return None;
    }
    let name = scene_called(state, &state.background_animation())?;
    Some(scene_in_look(state, name))
}

fn scene_in_look(state: &AppState, name: String) -> Wanted {
    let animations_on = gtk::Settings::default().is_none_or(|s| s.is_gtk_enable_animations());
    let theme = themes::shown(state);
    let look = Look::of(state);
    let own_colors = theme.animation_colors;
    let is_themes_own = theme.animation.as_ref() == Some(&name);
    let mut palette = look.animation_lights();
    if is_themes_own && !background_is_replaced(state) && !own_colors.is_empty() {
        palette = std::array::from_fn(|slot| own_colors[slot % own_colors.len()]);
    }
    Wanted {
        name,
        palette,
        base: look.window,
        is_over_picture: !state.background_picture().is_empty(),
        is_still: state.running() || !animations_on,
    }
}
