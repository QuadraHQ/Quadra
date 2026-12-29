#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartFailure {
    Offline,
    Crashed,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartProblem {
    pub place_id: Option<u64>,
    pub failure: StartFailure,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextGame {
    pub place_id: u64,
    pub job_id: Option<String>,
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeavingQuestion {
    pub next: NextGame,
    pub is_answerable: bool,
}

impl StartFailure {
    pub fn explanation(&self) -> String {
        match self {
            Self::Offline => "Couldn't join. You seem to be offline.".to_owned(),
            Self::Crashed => "Roblox closed unexpectedly.".to_owned(),
            Self::Failed(reason) => format!("Couldn't start. {reason}"),
        }
    }
}
