use super::{PreferredPackage, RosemaryPackage};
use gtk::glib;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosemaryVersion {
    pub name: String,
    pub installed: Option<RosemaryPackage>,
    pub released: Vec<RosemaryPackage>,
}

impl RosemaryVersion {
    pub fn can_be_installed_as(&self, preferred: PreferredPackage) -> bool {
        match preferred.package() {
            Some(package) => self.installed != Some(package) && self.released.contains(&package),
            None => self.installed.is_none(),
        }
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraRosemaryVersions")]
pub struct RosemaryVersions(pub Vec<RosemaryVersion>);

impl RosemaryVersions {
    pub fn newest_installed(&self) -> Option<&str> {
        self.0
            .iter()
            .find(|version| version.installed.is_some())
            .map(|version| version.name.as_str())
    }
}
