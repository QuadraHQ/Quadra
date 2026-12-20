mod app;
mod data;
mod dock;
mod kwin;
mod layer;
mod mock;
mod notes;
mod panels;
mod theme;

pub use app::{
    hide, initialize, install_kwin_script, open, preview, set_prefix, shutdown, stop, toggle,
};
