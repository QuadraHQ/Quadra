use gtk::glib;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RosemaryVersion {
    pub name: String,
    pub installed: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraRosemaryVersions")]
pub struct RosemaryVersions(pub Vec<RosemaryVersion>);

impl RosemaryVersions {
    pub fn newest_installed(&self) -> Option<&str> {
        self.0
            .iter()
            .find(|version| version.installed)
            .map(|version| version.name.as_str())
    }
}
