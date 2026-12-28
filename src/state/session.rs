#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Session {
    #[default]
    Closed,
    Opening,
    Open,
    Stopping,
}
