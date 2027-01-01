use overlay_config::{Appearance, ThemePreset, ThemeSettings};

pub fn preset(preset: ThemePreset, current: &ThemeSettings) -> ThemeSettings {
    overlay_config::theme_preset(preset, current)
}

pub fn css(theme: &ThemeSettings, appearance: &Appearance) -> String {
    let font = if appearance.font_family.trim().is_empty() {
        "Inter, sans-serif".to_owned()
    } else {
        format!(
            "\"{}\", sans-serif",
            appearance.font_family.trim().replace('"', "")
        )
    };
    let shadow = if appearance.shadow {
        "0 6px 24px alpha(@overlay_shadow, 0.55)"
    } else {
        "none"
    };
    format!(
        r#"
@define-color overlay_panel {panel};
@define-color overlay_card {card};
@define-color overlay_border {border};
@define-color overlay_text {text};
@define-color overlay_secondary {secondary};
@define-color overlay_accent {accent};
@define-color overlay_button {button};
@define-color overlay_button_hover {button_hover};
@define-color overlay_dock {dock};
@define-color overlay_notification {notification};
@define-color overlay_shadow {shadow_color};

window.quadra-overlay-root {{
  background: transparent;
  box-shadow: none;
  border-radius: 0;
  margin: 0;
  padding: 0;
  border: none;
  box-shadow: none;
  color: @overlay_text;
  font-family: {font};
  font-size: {font_size}pt;
}}
.overlay-panel {{
  background-color: alpha(@overlay_panel, {opacity});
  border: {border_width}px solid alpha(@overlay_border, {border_opacity});
  border-radius: {radius}px;
  box-shadow: {shadow};
}}
.overlay-header {{
  background-color: alpha(@overlay_card, 0.45);
  border-radius: {header_radius}px {header_radius}px 0 0;
  min-height: {header_height}px;
}}
.overlay-dock {{
  background-color: alpha(@overlay_dock, {dock_opacity});
  border: 1px solid alpha(@overlay_border, {border_opacity});
  border-radius: {dock_radius}px;
  box-shadow: {shadow};
}}
.overlay-card {{
  background-color: alpha(@overlay_card, 0.55);
  border-radius: {card_radius}px;
}}
.overlay-button {{
  background-color: @overlay_button;
  background-image: none;
  box-shadow: none;
  color: @overlay_text;
  border-radius: {button_radius}px;
  padding: 4px 9px;
  border: none;
}}
.overlay-button:hover {{ background-color: @overlay_button_hover; }}
.overlay-button:checked {{ background-color: alpha(@overlay_accent, 0.28); color: @overlay_text; }}
.overlay-accent {{ color: @overlay_accent; }}
.overlay-secondary {{ color: @overlay_secondary; }}
.overlay-toast {{
  background-color: alpha(@overlay_notification, {toast_opacity});
  border: 1px solid alpha(@overlay_border, {border_opacity});
  border-radius: {toast_radius}px;
  box-shadow: {shadow};
  padding: 10px 14px;
}}
.overlay-entry {{
  background-color: alpha(@overlay_card, 0.55);
  background-image: none;
  box-shadow: none;
  border: 1px solid alpha(@overlay_border, {border_opacity});
  border-radius: {button_radius}px;
  color: @overlay_text;
  padding: 5px 8px;
}}
dropdown.overlay-entry button {{
  background-color: alpha(@overlay_card, 0.55);
  background-image: none;
  box-shadow: none;
  border: none;
  color: @overlay_text;
}}
.overlay-separator {{ background-color: alpha(@overlay_border, 0.16); min-height: 1px; }}
.overlay-title {{ font-weight: 700; }}
.overlay-caption {{ font-size: 0.85em; color: @overlay_secondary; }}
.overlay-keys-card {{
  background-color: alpha(@overlay_panel, 0.94);
  border: 1px solid alpha(@overlay_border, 0.35);
  border-radius: 12px;
  padding: 14px;
  box-shadow: 0 8px 28px alpha(@overlay_shadow, 0.5);
}}
.overlay-edit-toolbar {{
  background-color: alpha(@overlay_panel, 0.92);
  border: 1px solid alpha(@overlay_border, 0.35);
  border-radius: 10px;
  padding: 8px 12px;
  box-shadow: 0 6px 20px alpha(@overlay_shadow, 0.45);
}}
.overlay-edit-hint {{ font-size: 0.82em; color: @overlay_secondary; }}
.overlay-segmented button {{
  background-color: alpha(@overlay_card, 0.55);
  background-image: none;
  box-shadow: none;
  border: none;
  border-radius: 0;
  color: @overlay_secondary;
  padding: 4px 6px;
  min-height: 0;
  font-weight: 600;
}}
.overlay-segmented button:hover {{ background-color: alpha(@overlay_card, 0.8); color: @overlay_text; }}
.overlay-segmented button:checked {{ background-color: alpha(@overlay_text, 0.18); color: @overlay_text; }}
.overlay-segmented button:first-child {{ border-top-left-radius: 6px; border-bottom-left-radius: 6px; }}
.overlay-segmented button:last-child {{ border-top-right-radius: 6px; border-bottom-right-radius: 6px; }}
"#,
        panel = css_color(&theme.panel),
        card = css_color(&theme.card),
        border = css_color(&theme.border),
        text = css_color(&theme.text),
        secondary = css_color(&theme.secondary_text),
        accent = css_color(&theme.accent),
        button = css_color(&theme.button),
        button_hover = css_color(&theme.button_hover),
        dock = css_color(&theme.dock),
        notification = css_color(&theme.notification),
        shadow_color = css_color(&theme.shadow),
        font = font,
        font_size = 10.0 * appearance.text_scale,
        opacity = appearance.opacity,
        border_width = appearance.border_width,
        border_opacity = appearance.border_opacity,
        radius = appearance.corner_radius,
        header_radius = (appearance.corner_radius - 1.0).max(0.0),
        header_height = appearance.header_height,
        dock_opacity = 0.92,
        dock_radius = 14.0,
        card_radius = (appearance.corner_radius - 2.0).max(0.0),
        button_radius = 6.0,
        toast_opacity = 0.92,
        toast_radius = appearance.corner_radius,
        shadow = shadow,
    )
}

fn css_color(value: &str) -> String {
    gtk::gdk::RGBA::parse(value)
        .map(|color| color.to_string())
        .unwrap_or_else(|_| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translucent_theme_colors_are_css_rgba() {
        assert!(css_color("#ffffff14").starts_with("rgba("));
        assert!(css_color("#17181b").starts_with("rgb("));
    }

    #[test]
    fn overlay_controls_reset_theme_background_images() {
        let css = css(&ThemeSettings::default(), &Appearance::default());
        for selector in [".overlay-button", ".overlay-entry"] {
            let section = css.split(selector).nth(1).unwrap_or_default();
            assert!(section.contains("background-image: none;"), "{selector}");
        }
    }
}
