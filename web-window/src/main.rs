mod browser;
mod bundle;
mod connection;
mod cookies;
mod page;
mod protocol;

use anyhow::Context;
use browser::{Browser, Purpose};
use connection::Incoming;
use gtk::glib;
use std::env;
use std::path::PathBuf;

const APP_ID: &str = "org.quadrahq.Quadra";
const USAGE: &str = "Usage: quadra-web-window <socket> <data directory> [sign-in title]";

fn main() -> anyhow::Result<()> {
    unsafe { bundle::use_bundled_webkit() }.context("Couldn't prepare the bundled WebKitGTK")?;

    let mut arguments = env::args_os().skip(1);
    let (Some(socket), Some(data_directory)) = (arguments.next(), arguments.next()) else {
        anyhow::bail!(USAGE);
    };
    let (socket, data_directory) = (PathBuf::from(socket), PathBuf::from(data_directory));
    let purpose = match arguments.next() {
        Some(title) => Purpose::SignIn(title.to_string_lossy().into_owned()),
        None => Purpose::RobloxPages,
    };

    glib::set_prgname(Some(APP_ID));
    adw::init().context("Couldn't open a display for web pages")?;

    let incoming = connection::listen(&socket)
        .with_context(|| format!("Couldn't listen on {}", socket.display()))?;
    let browser = Browser::new(&data_directory, &purpose)?;
    let main_loop = glib::MainLoop::new(None, false);

    glib::spawn_future_local(async move {
        while let Ok(incoming) = incoming.recv().await {
            match incoming {
                Incoming::Connected(reply) => browser.connected(reply),
                Incoming::Request(request) => browser.handle(request),
                Incoming::Disconnected => browser.disconnected(),
            }
        }
    });

    main_loop.run();
    Ok(())
}
