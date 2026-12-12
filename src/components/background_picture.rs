use crate::state::AppState;
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

/// The picture drawn behind Quadra's pages, if the user chose one.
pub fn background_picture(state: &AppState) -> gtk::Picture {
    let picture = gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .can_shrink(true)
        .can_target(false)
        .hexpand(true)
        .vexpand(true)
        .visible(false)
        .build();

    state.follow_properties(
        &["background-picture"],
        glib::clone!(
            #[weak]
            picture,
            move |state| show(&picture, state)
        ),
    );
    picture
}

fn clear(picture: &gtk::Picture) {
    picture.set_paintable(None::<&gdk::Paintable>);
    picture.set_visible(false);
}

fn show(picture: &gtk::Picture, state: &AppState) {
    let path = state.background_picture();
    if path.is_empty() {
        clear(picture);
        return;
    }
    glib::spawn_future_local(glib::clone!(
        #[weak]
        picture,
        #[weak]
        state,
        async move {
            let file = path.clone();
            let decoded = gio::spawn_blocking(move || {
                gdk::Texture::from_filename(&file).map_err(|e| e.to_string())
            })
            .await;
            // The user may have picked something else while this decoded.
            if state.background_picture() != path {
                return;
            }
            match decoded {
                Ok(Ok(texture)) => {
                    picture.set_paintable(Some(&texture));
                    picture.set_visible(true);
                }
                Ok(Err(error)) => {
                    eprintln!("Couldn't show the background picture {path}: {error}");
                    clear(&picture);
                }
                Err(_) => clear(&picture),
            }
        }
    ));
}
