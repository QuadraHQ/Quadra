use crate::i18n::tr;
use gtk::glib;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartFailure {
    Offline,
    Crashed,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraStartProblem", nullable)]
pub struct StartProblem {
    pub place_id: u64,
    pub failure: StartFailure,
}

#[derive(Debug, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraNextGame", nullable)]
pub struct NextGame {
    pub place_id: u64,
    pub job_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraLeavingQuestion", nullable)]
pub struct LeavingQuestion {
    pub next: NextGame,
    pub is_answerable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, glib::Boxed)]
#[boxed_type(name = "QuadraRunningPlace", nullable)]
pub struct RunningPlace {
    pub place_id: u64,
    pub has_joined: bool,
}

impl NextGame {
    pub fn any_server(place_id: u64) -> Self {
        Self {
            place_id,
            job_id: None,
        }
    }

    pub fn server(place_id: u64, job_id: String) -> Self {
        Self {
            place_id,
            job_id: Some(job_id),
        }
    }
}

impl StartFailure {
    pub fn explanation(&self) -> String {
        match self {
            Self::Offline => tr!("Couldn't join. You seem to be offline.").to_owned(),
            Self::Crashed => tr!("Roblox closed unexpectedly.").to_owned(),
            Self::Failed(reason) => tr!("Couldn't start. {reason}", reason = reason),
        }
    }
}
