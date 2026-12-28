#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Client {
    #[default]
    Player,
    Studio,
}

impl Client {
    pub const ALL: [Self; 2] = [Self::Player, Self::Studio];

    pub fn name(self) -> &'static str {
        match self {
            Self::Player => "Roblox",
            Self::Studio => "Roblox Studio",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::Player => "Roblox",
            Self::Studio => "Studio",
        }
    }

    pub fn page_name(self) -> &'static str {
        match self {
            Self::Player => "roblox",
            Self::Studio => "studio",
        }
    }

    pub fn with_page_name(page_name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|client| client.page_name() == page_name)
    }

    pub fn home_title(self) -> &'static str {
        match self {
            Self::Player => "Quadra",
            Self::Studio => "Quadra Studio",
        }
    }
}

#[derive(Debug, Default)]
pub struct PerClient<T> {
    player: T,
    studio: T,
}

impl<T> PerClient<T> {
    pub fn new(mut value: impl FnMut(Client) -> T) -> Self {
        Self {
            player: value(Client::Player),
            studio: value(Client::Studio),
        }
    }

    pub fn of(&self, client: Client) -> &T {
        match client {
            Client::Player => &self.player,
            Client::Studio => &self.studio,
        }
    }

    pub fn of_mut(&mut self, client: Client) -> &mut T {
        match client {
            Client::Player => &mut self.player,
            Client::Studio => &mut self.studio,
        }
    }
}
