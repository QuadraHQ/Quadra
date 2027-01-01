use super::{flatpak_override, native_arm64};
use crate::utils::is_running_in_flatpak;
use std::path::Path;

const DEVICE_LISTED_BY_THE_KERNEL: &str = "/sys/class/misc/rosemary";
const EVERY_DEVICE: &str = "all";

pub fn missing() -> Option<String> {
    let is_loaded = Path::new(DEVICE_LISTED_BY_THE_KERNEL).exists();
    let is_visible = Path::new(native_arm64::DEVICE).exists();
    if !is_running_in_flatpak() || !is_loaded || is_visible {
        return None;
    }
    Some(flatpak_override::device_command(
        &flatpak_override::quadra_id(),
        EVERY_DEVICE,
        true,
    ))
}
