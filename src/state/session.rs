use gtk::glib;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum)]
#[enum_type(name = "QuadraSession")]
pub enum Session {
    #[default]
    Closed,
    Opening,
    Open,
    Stopping,
}
