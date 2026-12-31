use super::content_files::ContentFiles;
use super::icon_font;
use super::quadra_logo;
use super::settings::ModSettings;
use image::{ImageFormat, RgbaImage};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};

const CONTENT_ICONS: &str = include_str!("../../../data/mods/icons/content.txt");
const EXTRA_CONTENT_ICONS: &str = include_str!("../../../data/mods/icons/extra_content.txt");
const CONTENT_LOGOS: [&str; 6] = [
    "textures/loading/robloxTilt.png",
    "textures/loading/robloxTiltRed.png",
    "textures/loading/robloxlogo.png",
    "textures/ui/RobloxNameIcon.png",
    "textures/ui/ScreenshotHud/RobloxLogo.png",
    "textures/ui/TopBar/coloredlogo.png",
];
const EXTRA_CONTENT_LOGO: &str = "textures/ui/InGameMenu/roblox_logo.png";
const WHITE: Rgb = [255; 3];
const SCALES: [&str; 3] = ["", "@2x", "@3x"];
const ICON_FONTS_DIRECTORY: &str = "LuaPackages/Packages/_Index/BuilderIcons/BuilderIcons/Font";

pub type Rgb = [u8; 3];

pub fn apply(
    content: &mut ContentFiles,
    extra_content: &mut ContentFiles,
    settings: &ModSettings,
) -> io::Result<()> {
    let color = settings.icon_color;
    let has_quadra_logo = settings.quadra_logo;
    if color.is_none() && !has_quadra_logo {
        return Ok(());
    }
    if let Some(color) = color {
        for icon in CONTENT_ICONS.lines() {
            change_icon(content, icon, |png| tinted_picture(png, color))?;
        }
        for icon in EXTRA_CONTENT_ICONS.lines() {
            change_icon(extra_content, icon, |png| tinted_picture(png, color))?;
        }
    }
    if has_quadra_logo {
        let logo = |png: &[u8]| logo_like(png, color.unwrap_or(WHITE));
        for icon in CONTENT_LOGOS {
            change_icon(content, icon, logo)?;
        }
        change_icon(extra_content, EXTRA_CONTENT_LOGO, logo)?;
    }
    for font in extra_content.list(Path::new(ICON_FONTS_DIRECTORY)) {
        let bytes = extra_content.read(&font)?;
        if let Some(restyled) = icon_font::restyled(&bytes, color, has_quadra_logo) {
            extra_content.place_bytes(&font, &restyled)?;
        }
    }
    Ok(())
}

fn change_icon(
    files: &mut ContentFiles,
    icon: &str,
    change: impl Fn(&[u8]) -> Option<Vec<u8>>,
) -> io::Result<()> {
    for scale in SCALES {
        let icon = PathBuf::from(icon.replace(".png", &format!("{scale}.png")));
        if !files.exists(&icon) {
            continue;
        }
        if let Some(changed) = change(&files.read(&icon)?) {
            files.place_bytes(&icon, &changed)?;
        }
    }
    Ok(())
}

fn tinted_picture(png: &[u8], color: Rgb) -> Option<Vec<u8>> {
    let mut picture = image::load_from_memory_with_format(png, ImageFormat::Png)
        .ok()?
        .into_rgba8();
    tint(&mut picture, color);
    encoded(&picture)
}

fn logo_like(png: &[u8], color: Rgb) -> Option<Vec<u8>> {
    let picture = image::load_from_memory_with_format(png, ImageFormat::Png).ok()?;
    encoded(&quadra_logo::picture(
        picture.width(),
        picture.height(),
        color,
    )?)
}

fn encoded(picture: &RgbaImage) -> Option<Vec<u8>> {
    let mut encoded = Cursor::new(Vec::new());
    picture.write_to(&mut encoded, ImageFormat::Png).ok()?;
    Some(encoded.into_inner())
}

fn tint(picture: &mut RgbaImage, color: Rgb) {
    for pixel in picture.pixels_mut() {
        let [red, green, blue, alpha] = pixel.0;
        let brightness = u16::from(red.max(green).max(blue));
        let [red, green, blue] = color.map(|channel| (u16::from(channel) * brightness / 255) as u8);
        pixel.0 = [red, green, blue, alpha];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn tinting_keeps_the_shape_and_the_shadows() {
        let mut picture = RgbaImage::new(3, 1);
        picture.put_pixel(0, 0, Rgba([255, 255, 255, 90]));
        picture.put_pixel(1, 0, Rgba([0, 0, 0, 255]));
        picture.put_pixel(2, 0, Rgba([0, 162, 255, 255]));

        tint(&mut picture, [200, 100, 0]);

        assert_eq!(picture.get_pixel(0, 0).0, [200, 100, 0, 90]);
        assert_eq!(picture.get_pixel(1, 0).0, [0, 0, 0, 255]);
        assert_eq!(picture.get_pixel(2, 0).0, [200, 100, 0, 255]);
    }

    #[test]
    fn the_logo_takes_the_size_of_the_picture_it_replaces() {
        let wide = encoded(&RgbaImage::new(90, 30)).unwrap();
        let logo = logo_like(&wide, [255, 0, 0]).unwrap();
        let logo = image::load_from_memory(&logo).unwrap().into_rgba8();

        assert_eq!(logo.dimensions(), (90, 30));
        assert_eq!(logo.get_pixel(5, 15).0[3], 0);
        assert!(logo.pixels().any(|pixel| pixel.0 == [255, 0, 0, 255]));
    }

    #[test]
    fn a_broken_picture_is_left_alone() {
        assert_eq!(tinted_picture(b"not a picture", WHITE), None);
        assert_eq!(logo_like(b"not a picture", WHITE), None);
    }
}
