use crate::i18n::tr;
use gtk::glib;
use gtk::prelude::*;

const DEFAULT_LAYOUT: &str = ":minimize,maximize,close";

#[derive(Clone, Copy)]
pub enum Side {
    Start,
    End,
}

pub fn window_buttons(window: &impl IsA<gtk::Window>, side: Side) -> gtk::Box {
    let buttons = gtk::Box::builder()
        .css_classes(["window-buttons"])
        .spacing(8)
        .valign(gtk::Align::Center)
        .build();
    let layout = gtk::Settings::default()
        .and_then(|settings| settings.gtk_decoration_layout())
        .map_or(DEFAULT_LAYOUT.to_owned(), String::from);
    for name in names_on(&layout, side) {
        if let Some(button) = window_button(window.as_ref(), name) {
            buttons.append(&button);
        }
    }
    buttons.set_visible(buttons.first_child().is_some());
    buttons
}

fn names_on(layout: &str, side: Side) -> impl Iterator<Item = &str> {
    let (start, end) = layout.split_once(':').unwrap_or((layout, ""));
    match side {
        Side::Start => start,
        Side::End => end,
    }
    .split(',')
    .map(str::trim)
}

fn window_button(window: &gtk::Window, name: &str) -> Option<gtk::Button> {
    let (icon, label) = match name {
        "minimize" => ("quadra-minus-symbolic", tr!("Minimize")),
        "maximize" => ("quadra-stop-symbolic", tr!("Maximize")),
        "close" => ("quadra-x-symbolic", tr!("Close")),
        _ => return None,
    };
    let button = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(label)
        .css_classes(["window-button"])
        .build();
    match name {
        "minimize" => button.connect_clicked(glib::clone!(
            #[weak]
            window,
            move |_| window.minimize()
        )),
        "maximize" => {
            window
                .bind_property("maximized", &button, "icon-name")
                .transform_to(|_, is_maximized: bool| {
                    Some(if is_maximized {
                        "quadra-copy-symbolic"
                    } else {
                        "quadra-stop-symbolic"
                    })
                })
                .sync_create()
                .build();
            button.connect_clicked(glib::clone!(
                #[weak]
                window,
                move |_| window.set_maximized(!window.is_maximized())
            ))
        }
        _ => button.connect_clicked(glib::clone!(
            #[weak]
            window,
            move |_| window.close()
        )),
    };
    Some(button)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_are_on_the_side_the_desktop_puts_them() {
        let names = |layout, side| names_on(layout, side).collect::<Vec<_>>();
        assert_eq!(
            names("icon:minimize,close", Side::End),
            ["minimize", "close"]
        );
        assert_eq!(names("close,minimize:", Side::Start), ["close", "minimize"]);
        assert_eq!(names("close,minimize:", Side::End), [""]);
    }
}
