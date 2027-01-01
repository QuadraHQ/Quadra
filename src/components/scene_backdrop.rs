//! A theme's background animation: a GLSL fragment shader drawn behind the
//! pages by a `GtkGLArea`. See `backend/animations.rs` for where shaders come
//! from.
//!
//! Off by default. While it is off, or the theme has no animation, or Roblox
//! is running, the area is hidden, owns no GL objects and nothing ticks.
//! While it plays it redraws at about 30 frames a second, and only while it
//! is on screen.

use crate::backend::{animations, themes};
use crate::i18n::tr;
use crate::state::{AppState, DEFAULT_THEME_NAME, Theme};
use glow::HasContext;
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::rc::Rc;

const FRAME_INTERVAL_MICROS: i64 = 33_000;
const TIME_WRAP_SECONDS: f64 = 3600.0;
const PALETTE_SIZE: usize = 3;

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
uniform vec2 u_resolution;
in vec2 v_uv;
out vec4 o_color;
void main() {
  vec4 color = vec4(0.0);
  mainImage(color, v_uv * u_resolution, u_resolution, v_uv);
  o_color = color;
}";

/// What the theme asked for.
struct Wanted {
    name: String,
    palette: [gdk::RGBA; PALETTE_SIZE],
}

struct Program {
    program: glow::Program,
    resolution: Option<glow::UniformLocation>,
    time: Option<glow::UniformLocation>,
    colors: [Option<glow::UniformLocation>; PALETTE_SIZE],
}

struct Gl {
    context: glow::Context,
    vertex_array: glow::VertexArray,
    program: Option<Program>,
}

#[derive(Default)]
struct Inner {
    gl: RefCell<Option<Gl>>,
    wanted: RefCell<Option<Wanted>>,
    needs_compile: Cell<bool>,
    seconds: Cell<f64>,
    last_frame: Cell<i64>,
    tick: RefCell<Option<gtk::TickCallbackId>>,
}

/// Looks GL functions up in libepoxy, which GTK already loads.
fn loader() -> Option<libloading::Library> {
    // SAFETY: loading a shared library GTK itself depends on.
    unsafe { libloading::Library::new("libepoxy.so.0").ok() }
}

pub fn scene_backdrop(state: &AppState) -> gtk::GLArea {
    let area = gtk::GLArea::builder()
        .has_depth_buffer(false)
        .auto_render(false)
        .hexpand(true)
        .vexpand(true)
        .can_target(false)
        .visible(false)
        .build();
    let inner = Rc::new(Inner::default());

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

    state.follow_properties(
        &["animated-backgrounds", "theme", "imported-theme", "running"],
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
    // GTK just made current; the library is leaked so they stay valid.
    let context = unsafe {
        let library: &'static libloading::Library = Box::leak(Box::new(library));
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
        if let Some(program) = gl.program {
            gl.context.delete_program(program.program);
        }
        gl.context.delete_vertex_array(gl.vertex_array);
    }
}

/// Says why once, then hides the area until the theme or settings change.
fn turn_off(area: &gtk::GLArea, inner: &Rc<Inner>) {
    inner.wanted.replace(None);
    stop(inner);
    glib::idle_add_local_once(glib::clone!(
        #[weak]
        area,
        move || area.set_visible(false)
    ));
}

fn compile(area: &gtk::GLArea, gl: &mut Gl, wanted: &Wanted) -> Result<Program, String> {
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
    let vertex = format!("{header}{VERTEX_BODY}");
    let fragment = format!("{header}{body}\n{FRAGMENT_FOOTER}");

    // SAFETY: the GL context is current while the area renders.
    unsafe {
        let context = &gl.context;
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
        if let Some(old) = gl.program.take() {
            // SAFETY: the GL context is current while the area renders.
            unsafe { gl.context.delete_program(old.program) };
        }
        let compiled = inner
            .wanted
            .borrow()
            .as_ref()
            .map(|wanted| compile(area, gl, wanted));
        match compiled {
            Some(Ok(program)) => gl.program = Some(program),
            Some(Err(error)) => {
                drop(gl_slot);
                eprintln!("The background animation can't run: {error}");
                turn_off(area, inner);
                return;
            }
            None => {}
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
    // SAFETY: the GL context is current while the area renders.
    unsafe {
        let context = &gl.context;
        context.viewport(0, 0, area.width() * scale, area.height() * scale);
        context.clear_color(0.0, 0.0, 0.0, 0.0);
        context.clear(glow::COLOR_BUFFER_BIT);
        context.disable(glow::BLEND);
        context.use_program(Some(program.program));
        context.uniform_2_f32(
            program.resolution.as_ref(),
            area.width() as f32,
            area.height() as f32,
        );
        context.uniform_1_f32(program.time.as_ref(), inner.seconds.get() as f32);
        for (location, color) in program.colors.iter().zip(&wanted.palette) {
            context.uniform_4_f32(
                location.as_ref(),
                color.red(),
                color.green(),
                color.blue(),
                color.alpha(),
            );
        }
        context.bind_vertex_array(Some(gl.vertex_array));
        context.draw_arrays(glow::TRIANGLES, 0, 3);
        context.bind_vertex_array(None);
        context.use_program(None);
    }
}

fn start(area: &gtk::GLArea, inner: &Rc<Inner>) {
    if inner.tick.borrow().is_some() || inner.wanted.borrow().is_none() {
        return;
    }
    inner.last_frame.set(0);
    let id = area.add_tick_callback(glib::clone!(
        #[strong]
        inner,
        move |area, clock| {
            let now = clock.frame_time();
            if now - inner.last_frame.get() >= FRAME_INTERVAL_MICROS {
                inner.last_frame.set(now);
                inner
                    .seconds
                    .set((now as f64 / 1_000_000.0) % TIME_WRAP_SECONDS);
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
    stop(inner);
    let has_animation = wanted.is_some();
    inner.wanted.replace(wanted);
    inner.needs_compile.set(true);
    area.set_visible(has_animation);
    if has_animation && area.is_mapped() {
        start(area, inner);
    }
    if !has_animation && area.is_realized() {
        // Give the GPU objects back while nothing is animating.
        area.make_current();
        if let Some(gl) = inner.gl.borrow_mut().as_mut()
            && let Some(program) = gl.program.take()
        {
            // SAFETY: the GL context was just made current.
            unsafe { gl.context.delete_program(program.program) };
        }
    }
}

fn wanted_animation(state: &AppState) -> Option<Wanted> {
    let animations_on = gtk::Settings::default().is_none_or(|s| s.is_gtk_enable_animations());
    // Nothing animates behind a running game: it needs every cycle.
    if !state.animated_backgrounds()
        || !animations_on
        || state.running()
        || state.theme() != Theme::Imported
    {
        return None;
    }
    let theme =
        themes::find(&state.imported_theme()).or_else(|| themes::find(DEFAULT_THEME_NAME))?;
    let name = theme.scene?;
    let mut palette = [gdk::RGBA::WHITE; PALETTE_SIZE];
    for (slot, color) in palette.iter_mut().enumerate() {
        if let Some(chosen) = theme.palette.get(slot % theme.palette.len().max(1)) {
            *color = *chosen;
        }
    }
    Some(Wanted { name, palette })
}
