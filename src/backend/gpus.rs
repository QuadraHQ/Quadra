use super::background::run_quietly;
use crate::i18n::tr;
use crate::state::{AUTOMATIC_GPU, AppState};
use anyhow::Context;
use ash::vk;

pub fn refresh(state: &AppState) {
    let state = state.clone();
    run_quietly(vulkan_gpus, move |gpus| match gpus {
        Ok(gpus) => state.set_available_gpus(
            std::iter::once(AUTOMATIC_GPU.to_owned())
                .chain(gpus)
                .collect::<Vec<_>>(),
        ),
        Err(error) => eprintln!("Couldn't list the Vulkan GPUs: {error:#}"),
    });
}

pub fn device_select_value(gpu: &str) -> Option<&str> {
    gpu.strip_suffix(')')?.rsplit_once(" (").map(|(_, ids)| ids)
}

fn vulkan_gpus() -> anyhow::Result<Vec<String>> {
    let entry = unsafe { ash::Entry::load() }.context(tr!("Vulkan isn't installed"))?;
    let instance = unsafe { entry.create_instance(&vk::InstanceCreateInfo::default(), None) }?;
    let devices = unsafe { instance.enumerate_physical_devices() };
    let gpus = devices.map(|devices| {
        devices
            .into_iter()
            .map(|device| unsafe { instance.get_physical_device_properties(device) })
            .filter(|properties| properties.device_type != vk::PhysicalDeviceType::CPU)
            .map(|properties| gpu_label(&properties))
            .collect()
    });
    unsafe { instance.destroy_instance(None) };
    Ok(gpus?)
}

fn gpu_label(properties: &vk::PhysicalDeviceProperties) -> String {
    let name = properties
        .device_name_as_c_str()
        .map_or_else(|_| tr!("Unknown GPU").into(), |name| name.to_string_lossy());
    format!(
        "{name} ({:04x}:{:04x})",
        properties.vendor_id, properties.device_id
    )
}

#[cfg(test)]
mod tests {
    use super::device_select_value;

    #[test]
    fn reads_the_vendor_and_device_from_the_label() {
        assert_eq!(
            device_select_value("AMD Radeon RX 7800 XT (RADV NAVI32) (1002:747e)"),
            Some("1002:747e")
        );
        assert_eq!(device_select_value("Automatic"), None);
    }
}
