pub fn toggle_only() -> bool {
    has_argument("--toggle")
}

pub fn show_only() -> bool {
    has_argument("--show")
}

pub fn quit_only() -> bool {
    has_argument("--quit")
}

pub fn install_kwin_script() -> bool {
    has_argument("--install-kwin-script")
}

pub fn preview() -> bool {
    has_argument("--preview")
}

fn has_argument(expected: &str) -> bool {
    std::env::args()
        .skip(1)
        .any(|argument| argument == expected)
}
