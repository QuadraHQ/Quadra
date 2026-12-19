mod app;
mod cli;
mod data;
mod dock;
mod kwin;
mod layer;
mod mock;
mod notes;
mod panels;
mod theme;

fn main() -> gtk::glib::ExitCode {
    app::run()
}
