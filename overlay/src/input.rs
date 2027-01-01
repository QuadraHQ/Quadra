use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

pub const KEY_COUNT: usize = 19;
pub const PAD_BUTTON_COUNT: usize = 14;

pub const KEY_W: usize = 0;
pub const KEY_A: usize = 1;
pub const KEY_S: usize = 2;
pub const KEY_D: usize = 3;
pub const KEY_Q: usize = 4;
pub const KEY_E: usize = 5;
pub const KEY_R: usize = 6;
pub const KEY_F: usize = 7;
pub const KEY_ONE: usize = 8;
pub const KEY_TWO: usize = 9;
pub const KEY_THREE: usize = 10;
pub const KEY_FOUR: usize = 11;
pub const KEY_TAB: usize = 12;
pub const KEY_SPACE: usize = 13;
pub const KEY_SHIFT: usize = 14;
pub const KEY_CTRL: usize = 15;
pub const MOUSE_LEFT: usize = 16;
pub const MOUSE_MIDDLE: usize = 17;
pub const MOUSE_RIGHT: usize = 18;

pub const PAD_A: usize = 0;
pub const PAD_B: usize = 1;
pub const PAD_X: usize = 2;
pub const PAD_Y: usize = 3;
pub const PAD_LB: usize = 4;
pub const PAD_RB: usize = 5;
pub const PAD_SELECT: usize = 6;
pub const PAD_START: usize = 7;
pub const PAD_L3: usize = 8;
pub const PAD_R3: usize = 9;
pub const PAD_UP: usize = 10;
pub const PAD_DOWN: usize = 11;
pub const PAD_LEFT: usize = 12;
pub const PAD_RIGHT: usize = 13;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastDevice {
    Keys,
    Controller,
}

pub struct Taken {
    pub held: u32,
    pub tapped: u32,
    pub dx: f32,
    pub dy: f32,
    pub pad_held: u32,
    pub pad_tapped: u32,
    pub left_stick: (f32, f32),
    pub right_stick: (f32, f32),
    pub device: LastDevice,
}

pub struct Feed {
    held: AtomicU32,
    tapped: AtomicU32,
    dx: AtomicI32,
    dy: AtomicI32,
    pad_held: AtomicU32,
    pad_tapped: AtomicU32,
    left_x: AtomicI32,
    left_y: AtomicI32,
    right_x: AtomicI32,
    right_y: AtomicI32,
    device: AtomicU32,
    pub available: AtomicBool,
    pub devices: AtomicU32,
}

impl Feed {
    pub fn start() -> Arc<Self> {
        let feed = Arc::new(Self {
            held: AtomicU32::new(0),
            tapped: AtomicU32::new(0),
            dx: AtomicI32::new(0),
            dy: AtomicI32::new(0),
            pad_held: AtomicU32::new(0),
            pad_tapped: AtomicU32::new(0),
            left_x: AtomicI32::new(0),
            left_y: AtomicI32::new(0),
            right_x: AtomicI32::new(0),
            right_y: AtomicI32::new(0),
            device: AtomicU32::new(0),
            available: AtomicBool::new(false),
            devices: AtomicU32::new(0),
        });
        #[cfg(target_os = "linux")]
        start_evdev(feed.clone());
        feed
    }

    fn use_device(&self, device: LastDevice) {
        self.device.store(
            u32::from(device == LastDevice::Controller),
            Ordering::Relaxed,
        );
    }

    pub fn last_device(&self) -> LastDevice {
        match self.device.load(Ordering::Relaxed) {
            1 => LastDevice::Controller,
            _ => LastDevice::Keys,
        }
    }

    pub fn key(&self, key: usize, down: bool) {
        if key >= KEY_COUNT {
            return;
        }
        let bit = 1_u32 << key;
        if down {
            self.held.fetch_or(bit, Ordering::Relaxed);
            self.tapped.fetch_or(bit, Ordering::Relaxed);
        } else {
            self.held.fetch_and(!bit, Ordering::Relaxed);
        }
        self.use_device(LastDevice::Keys);
    }

    pub fn motion(&self, dx: f32, dy: f32) {
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        self.dx
            .fetch_add((dx * 64.0).round() as i32, Ordering::Relaxed);
        self.dy
            .fetch_add((dy * 64.0).round() as i32, Ordering::Relaxed);
        self.use_device(LastDevice::Keys);
    }

    pub fn pad_button(&self, button: usize, down: bool) {
        if button >= PAD_BUTTON_COUNT {
            return;
        }
        let bit = 1_u32 << button;
        if down {
            self.pad_held.fetch_or(bit, Ordering::Relaxed);
            self.pad_tapped.fetch_or(bit, Ordering::Relaxed);
        } else {
            self.pad_held.fetch_and(!bit, Ordering::Relaxed);
        }
        self.use_device(LastDevice::Controller);
    }

    fn set_stick(&self, left: bool, x: Option<i32>, y: Option<i32>) {
        let (x_slot, y_slot) = if left {
            (&self.left_x, &self.left_y)
        } else {
            (&self.right_x, &self.right_y)
        };
        if let Some(x) = x {
            x_slot.store(x, Ordering::Relaxed);
        }
        if let Some(y) = y {
            y_slot.store(y, Ordering::Relaxed);
        }
        let pushed = x.is_some_and(|value| value.abs() > 11_000)
            || y.is_some_and(|value| value.abs() > 11_000);
        if pushed {
            self.use_device(LastDevice::Controller);
        }
    }

    pub fn take(&self) -> Taken {
        let stick = |x: &AtomicI32, y: &AtomicI32| {
            (
                (x.load(Ordering::Relaxed) as f32 / 32_767.0).clamp(-1.0, 1.0),
                (y.load(Ordering::Relaxed) as f32 / 32_767.0).clamp(-1.0, 1.0),
            )
        };
        Taken {
            held: self.held.load(Ordering::Relaxed),
            tapped: self.tapped.swap(0, Ordering::Relaxed),
            dx: self.dx.swap(0, Ordering::Relaxed) as f32 / 64.0,
            dy: self.dy.swap(0, Ordering::Relaxed) as f32 / 64.0,
            pad_held: self.pad_held.load(Ordering::Relaxed),
            pad_tapped: self.pad_tapped.swap(0, Ordering::Relaxed),
            left_stick: stick(&self.left_x, &self.left_y),
            right_stick: stick(&self.right_x, &self.right_y),
            device: self.last_device(),
        }
    }

    pub fn release_all(&self) {
        self.held.store(0, Ordering::Relaxed);
        self.pad_held.store(0, Ordering::Relaxed);
        self.left_x.store(0, Ordering::Relaxed);
        self.left_y.store(0, Ordering::Relaxed);
        self.right_x.store(0, Ordering::Relaxed);
        self.right_y.store(0, Ordering::Relaxed);
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashSet;
    use std::fs::{self, File, OpenOptions};
    use std::io::Read;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::Ordering;
    use std::thread;
    use std::time::Duration;

    use super::{
        Feed, KEY_A, KEY_CTRL, KEY_D, KEY_E, KEY_F, KEY_FOUR, KEY_ONE, KEY_Q, KEY_R, KEY_S,
        KEY_SHIFT, KEY_SPACE, KEY_TAB, KEY_THREE, KEY_TWO, KEY_W, MOUSE_LEFT, MOUSE_MIDDLE,
        MOUSE_RIGHT, PAD_A, PAD_B, PAD_DOWN, PAD_L3, PAD_LB, PAD_LEFT, PAD_R3, PAD_RB, PAD_RIGHT,
        PAD_SELECT, PAD_START, PAD_UP, PAD_X, PAD_Y,
    };

    const EVENT_SIZE: usize = 24;
    const EV_KEY: u16 = 1;
    const EV_REL: u16 = 2;
    const EV_ABS: u16 = 3;

    pub fn start(feed: Arc<Feed>) {
        let _ = thread::Builder::new()
            .name("quadra-overlay-input".to_owned())
            .spawn(move || scan(feed));
    }

    fn scan(feed: Arc<Feed>) {
        let mut opened: HashSet<PathBuf> = HashSet::new();
        loop {
            if let Ok(entries) = fs::read_dir("/dev/input") {
                for entry in entries.flatten() {
                    let path = entry.path();
                    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                        continue;
                    };
                    if !name.starts_with("event") || opened.contains(&path) {
                        continue;
                    }
                    if let Ok(file) = OpenOptions::new().read(true).open(&path) {
                        let thread_name = format!("quadra-input-{name}");
                        opened.insert(path);
                        let feed = feed.clone();
                        let _ = thread::Builder::new().name(thread_name).spawn(move || {
                            read_device(file, feed);
                        });
                    }
                }
            }
            feed.available.store(!opened.is_empty(), Ordering::Relaxed);
            feed.devices.store(opened.len() as u32, Ordering::Relaxed);
            thread::sleep(Duration::from_secs(2));
        }
    }

    fn read_device(mut file: File, feed: Arc<Feed>) {
        let mut buffer = [0_u8; EVENT_SIZE];
        let mut hat = (0_i32, 0_i32);
        loop {
            if file.read_exact(&mut buffer).is_err() {
                return;
            }
            let kind = u16::from_ne_bytes([buffer[16], buffer[17]]);
            let code = u16::from_ne_bytes([buffer[18], buffer[19]]);
            let value = i32::from_ne_bytes([buffer[20], buffer[21], buffer[22], buffer[23]]);
            match kind {
                EV_KEY => {
                    if let Some(key) = key_of(code) {
                        feed.key(key, value == 1);
                    } else if let Some(button) = pad_of(code) {
                        feed.pad_button(button, value == 1);
                    }
                }
                EV_REL => match code {
                    0 => feed.motion(value as f32, 0.0),
                    1 => feed.motion(0.0, value as f32),
                    _ => {}
                },
                EV_ABS => match code {
                    0 => feed.set_stick(true, Some(value), None),
                    1 => feed.set_stick(true, None, Some(value)),
                    3 => feed.set_stick(false, Some(value), None),
                    4 => feed.set_stick(false, None, Some(value)),
                    16 => {
                        hat.0 = value;
                        update_hat(&feed, hat);
                    }
                    17 => {
                        hat.1 = value;
                        update_hat(&feed, hat);
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn update_hat(feed: &Feed, hat: (i32, i32)) {
        feed.pad_button(PAD_LEFT, hat.0 < 0);
        feed.pad_button(PAD_RIGHT, hat.0 > 0);
        feed.pad_button(PAD_UP, hat.1 < 0);
        feed.pad_button(PAD_DOWN, hat.1 > 0);
    }

    fn key_of(code: u16) -> Option<usize> {
        Some(match code {
            2 => KEY_ONE,
            3 => KEY_TWO,
            4 => KEY_THREE,
            5 => KEY_FOUR,
            15 => KEY_TAB,
            16 => KEY_Q,
            17 => KEY_W,
            18 => KEY_E,
            19 => KEY_R,
            30 => KEY_A,
            31 => KEY_S,
            32 => KEY_D,
            33 => KEY_F,
            42 | 54 => KEY_SHIFT,
            29 | 97 => KEY_CTRL,
            57 => KEY_SPACE,
            272 => MOUSE_LEFT,
            274 => MOUSE_MIDDLE,
            273 => MOUSE_RIGHT,
            _ => return None,
        })
    }

    fn pad_of(code: u16) -> Option<usize> {
        Some(match code {
            304 => PAD_A,
            305 => PAD_B,
            307 => PAD_Y,
            308 => PAD_X,
            310 => PAD_LB,
            311 => PAD_RB,
            314 => PAD_SELECT,
            315 => PAD_START,
            317 => PAD_L3,
            318 => PAD_R3,
            _ => return None,
        })
    }
}

#[cfg(target_os = "linux")]
use linux::start as start_evdev;

#[cfg(not(target_os = "linux"))]
fn start_evdev(_feed: std::sync::Arc<Feed>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feed_tracks_keys_mouse_and_pads() {
        let feed = Feed::start();
        feed.key(KEY_W, true);
        feed.motion(4.0, -2.0);
        let taken = feed.take();
        assert_eq!(taken.held & (1 << KEY_W), 1 << KEY_W);
        assert_eq!(taken.tapped & (1 << KEY_W), 1 << KEY_W);
        assert_eq!(taken.dx, 4.0);
        assert_eq!(taken.dy, -2.0);
        assert_eq!(taken.device, LastDevice::Keys);
        let again = feed.take();
        assert_eq!(again.tapped, 0);
        assert_eq!(again.held & (1 << KEY_W), 1 << KEY_W);
        feed.key(KEY_W, false);
        assert_eq!(feed.take().held & (1 << KEY_W), 0);

        feed.pad_button(PAD_A, true);
        feed.set_stick(true, Some(32_767), None);
        let pad = feed.take();
        assert_eq!(pad.pad_held & (1 << PAD_A), 1 << PAD_A);
        assert_eq!(pad.left_stick.0, 1.0);
        assert_eq!(pad.device, LastDevice::Controller);
        feed.release_all();
        assert_eq!(feed.take().pad_held, 0);
    }
}
