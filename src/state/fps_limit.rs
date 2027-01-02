use super::{
    AppState, RobloxSetting, RobloxSettings, Runtime, SettingValue, USE_MONITOR_REFRESH_RATE,
};

pub const ROBLOX_FRAME_RATE: RobloxSetting = RobloxSetting::integer("FramerateCap");
const ROBLOX_DEFAULT_FRAME_RATE: i64 = -1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpsLimit {
    Default,
    At(u32),
    Different,
}

impl FpsLimit {
    pub const UNLIMITED: Self = Self::At(9999);

    fn of(refresh_rate: u32, roblox_frame_rate: Option<i64>) -> Self {
        let limit = match refresh_rate {
            USE_MONITOR_REFRESH_RATE => Self::Default,
            rate => Self::At(rate),
        };
        if roblox_frame_rate.is_none() || roblox_frame_rate == limit.roblox_frame_rate() {
            limit
        } else {
            Self::Different
        }
    }

    pub fn from_text(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() {
            return Some(Self::Default);
        }
        let is_whole = text.bytes().all(|byte| byte.is_ascii_digit());
        let rate: i32 = text.parse().ok().filter(|rate| is_whole && *rate > 0)?;
        u32::try_from(rate).ok().map(Self::At)
    }

    pub fn roblox_frame_rate(self) -> Option<i64> {
        match self {
            Self::Default => Some(ROBLOX_DEFAULT_FRAME_RATE),
            Self::At(rate) => Some(i64::from(rate)),
            Self::Different => None,
        }
    }

    pub fn refresh_rate(self) -> Option<u32> {
        match self {
            Self::Default => Some(USE_MONITOR_REFRESH_RATE),
            Self::At(rate) => Some(rate),
            Self::Different => None,
        }
    }
}

impl AppState {
    pub fn roblox_frame_rate(&self) -> Option<i64> {
        match self.roblox_settings().get(ROBLOX_FRAME_RATE)? {
            SettingValue::Integer(frame_rate) => Some(frame_rate),
            SettingValue::Toggle(_) | SettingValue::Decimal(_) => None,
        }
    }

    pub fn fps_limit(&self, runtime: Runtime) -> FpsLimit {
        let roblox_frame_rate = match runtime {
            Runtime::Rosemary => self.roblox_frame_rate(),
            Runtime::Tetra => None,
        };
        FpsLimit::of(self.refresh_rate(), roblox_frame_rate)
    }

    pub fn fps_limit_can_be_changed(&self, runtime: Runtime) -> bool {
        let can_be_saved = runtime == Runtime::Tetra
            || self.roblox_settings() == RobloxSettings::NotCreated
            || self.roblox_frame_rate().is_some();
        can_be_saved && !self.running()
    }

    pub fn frame_rate_roblox_awaits(&self) -> Option<i64> {
        let can_be_given =
            self.roblox_awaits_fps_limit() && self.roblox_frame_rate().is_some() && !self.running();
        FpsLimit::of(self.refresh_rate(), None)
            .roblox_frame_rate()
            .filter(|_| can_be_given)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn reads_what_was_typed_and_takes_nothing_as_the_default() {
        assert_eq!(FpsLimit::from_text("  "), Some(FpsLimit::Default));
        assert_eq!(FpsLimit::from_text(" 144 "), Some(FpsLimit::At(144)));
        for text in ["0", "-1", "+60", "fast", "60.5", "2147483648"] {
            assert_eq!(FpsLimit::from_text(text), None, "{text}");
        }
    }

    #[test]
    fn a_limit_chosen_before_the_first_game_waits_for_roblox() {
        let state = AppState::default();
        assert!(state.fps_limit_can_be_changed(Runtime::Rosemary));
        state.set_refresh_rate(144_u32);
        state.set_roblox_awaits_fps_limit(true);
        assert_eq!(state.fps_limit(Runtime::Rosemary), FpsLimit::At(144));
        assert_eq!(state.frame_rate_roblox_awaits(), None);

        state.set_roblox_settings(RobloxSettings::Found(BTreeMap::from([(
            (ROBLOX_FRAME_RATE.name.to_owned(), ROBLOX_FRAME_RATE.kind),
            SettingValue::Integer(ROBLOX_DEFAULT_FRAME_RATE),
        )])));
        assert_eq!(state.frame_rate_roblox_awaits(), Some(144));
        state.set_roblox_awaits_fps_limit(false);
        assert_eq!(state.frame_rate_roblox_awaits(), None);
    }

    #[test]
    fn one_limit_covers_roblox_and_rosemary_only_when_they_agree() {
        for (refresh_rate, roblox_frame_rate, limit) in [
            (0, Some(-1), FpsLimit::Default),
            (144, Some(144), FpsLimit::At(144)),
            (144, Some(60), FpsLimit::Different),
            (144, Some(-1), FpsLimit::Different),
            (0, Some(60), FpsLimit::Different),
            (0, None, FpsLimit::Default),
            (144, None, FpsLimit::At(144)),
        ] {
            assert_eq!(
                FpsLimit::of(refresh_rate, roblox_frame_rate),
                limit,
                "{refresh_rate} {roblox_frame_rate:?}"
            );
        }
    }
}
