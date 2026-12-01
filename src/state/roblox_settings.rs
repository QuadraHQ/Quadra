use gtk::glib;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SettingKind {
    Toggle,
    Integer,
    Token,
    Decimal,
    VectorX,
    VectorY,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RobloxSetting {
    pub name: &'static str,
    pub kind: SettingKind,
}

impl RobloxSetting {
    pub const fn toggle(name: &'static str) -> Self {
        Self::of(name, SettingKind::Toggle)
    }

    pub const fn integer(name: &'static str) -> Self {
        Self::of(name, SettingKind::Integer)
    }

    pub const fn token(name: &'static str) -> Self {
        Self::of(name, SettingKind::Token)
    }

    pub const fn decimal(name: &'static str) -> Self {
        Self::of(name, SettingKind::Decimal)
    }

    pub const fn vector_x(name: &'static str) -> Self {
        Self::of(name, SettingKind::VectorX)
    }

    pub const fn vector_y(name: &'static str) -> Self {
        Self::of(name, SettingKind::VectorY)
    }

    const fn of(name: &'static str, kind: SettingKind) -> Self {
        Self { name, kind }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SettingValue {
    Toggle(bool),
    Integer(i64),
    Decimal(f64),
}

#[derive(Debug, Default, Clone, PartialEq, glib::Boxed)]
#[boxed_type(name = "QuadraRobloxSettings")]
pub enum RobloxSettings {
    #[default]
    NotCreated,
    Unreadable(String),
    Found(BTreeMap<(String, SettingKind), SettingValue>),
}

impl RobloxSettings {
    pub fn get(&self, setting: RobloxSetting) -> Option<SettingValue> {
        match self {
            Self::Found(values) => values
                .get(&(setting.name.to_owned(), setting.kind))
                .copied(),
            Self::NotCreated | Self::Unreadable(_) => None,
        }
    }
}
