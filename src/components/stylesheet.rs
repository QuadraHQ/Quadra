use super::look::Look;
use super::palette::{Color, background_is_replaced, mix};
use crate::backend::themes;
use crate::state::AppState;

const STYLES: &str = include_str!("../styles/quadra.css");
const BOX_ROUNDNESS: f32 = 1.15;
const OUTLINED_BOX_OPACITY: f32 = 0.82;
const OVER_ART_OPACITY: f32 = 0.82;
const DEFAULT_MONO_FONT: &str = "JetBrains Mono";

pub fn stylesheet(state: &AppState, look: &Look) -> String {
    let scale = state.text_size() as f32 / 100.0;
    let shadow = |light: f32, dark: f32| {
        let strength = if look.dark { dark } else { light };
        Color::BLACK
            .with_alpha(if look.is_soft { strength } else { 0.0 })
            .css()
    };
    let light = |strength: f32| {
        Color::WHITE
            .with_alpha(if look.is_soft { strength } else { 0.0 })
            .css()
    };
    let font = look.font.as_deref().filter(|family| is_plain(family));
    let mono_font = look.mono_font.as_deref().filter(|family| is_plain(family));
    let variables = [
        ("window", look.window.css()),
        ("surface", look.surface.css()),
        ("border", look.border.css()),
        ("strong-border", look.strong_border.css()),
        ("text", look.text.css()),
        ("dimmed", look.dimmed.css()),
        ("accent", look.accent.css()),
        ("on-accent", look.on_accent.css()),
        ("accent-text", look.accent_text.css()),
        ("raised", look.raised.css()),
        ("hovered", look.hovered.css()),
        ("pressed", look.pressed.css()),
        ("edge", look.edge.css()),
        ("dialog", look.dialog.css()),
        ("shade", look.shade.css()),
        ("destructive", look.destructive.css()),
        ("success", look.success.css()),
        ("warning", look.warning.css()),
        ("accent-lit", mix(look.accent, Color::WHITE, 0.12).css()),
        ("box", look.window.with_alpha(OUTLINED_BOX_OPACITY).css()),
        ("over-art", look.surface.with_alpha(OVER_ART_OPACITY).css()),
        ("sunk", shadow(0.09, 0.34)),
        ("small-shadow", shadow(0.2, 0.36)),
        ("large-shadow", shadow(0.14, 0.3)),
        ("raised-light", light(if look.dark { 0.07 } else { 0.5 })),
        ("accent-light", light(0.2)),
        ("radius", format!("{}px", look.radius)),
        ("box-radius", format!("{}px", look.radius * BOX_ROUNDNESS)),
        (
            "small-radius",
            format!("{}px", (look.radius * 0.7).min(9.0)),
        ),
        ("row-padding", format!("{}px", look.row_padding)),
        ("scale", scale.to_string()),
    ];

    let mut css = String::from(":root {\n");
    for (name, value) in variables {
        css.push_str(&format!("  --look-{name}: {value};\n"));
    }
    css.push_str("}\n");
    if let Some(family) = font {
        css.push_str(&format!(
            "window, popover, tooltip {{ font-family: \"{family}\", sans-serif; }}\n"
        ));
    }
    css.push_str(&format!(
        ".monospace, textview.monospace {{ font-family: \"{}\", monospace; }}\n",
        mono_font.unwrap_or(DEFAULT_MONO_FONT)
    ));
    css.push_str(STYLES);
    let background = themes::shown(state).background;
    if let Some(background) = background.filter(|_| !background_is_replaced(state)) {
        css.push_str(&format!(
            ".theme-backdrop {{ background: {background}; }}\n"
        ));
    }
    css
}

fn is_plain(family: &str) -> bool {
    family
        .chars()
        .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_name_cannot_add_rules_of_its_own() {
        assert!(is_plain("Atkinson Hyperlegible"));
        assert!(!is_plain("Inter\"; } window { opacity: 0"));
    }
}
