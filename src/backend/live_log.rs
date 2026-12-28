use super::game_activity;
use crate::main_loop::spawn_local;
use crate::state::{AppState, Client, Session};
use std::fs::File;
use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

const CHECK_FOR_NEW_OUTPUT_EVERY: Duration = Duration::from_millis(200);
const LONGEST_UNWATCHED_DELAY: Duration = Duration::from_secs(5);
const READ_CHUNK_SIZE: usize = 8192;

static IS_WATCHED: AtomicBool = AtomicBool::new(false);

fn started_marker(client: Client) -> &'static str {
    match client {
        Client::Player => "[FLog::Graphics]",
        Client::Studio => "[FLog::StudioMain]",
    }
}

pub fn follow(state: &AppState, client: Client, log: File, writer_finished: Arc<AtomicBool>) {
    state.clear_log(client);

    let (output_sender, output_receiver) = async_channel::unbounded();
    std::thread::spawn(move || {
        read_until_writer_finishes(log, client, &writer_finished, &output_sender);
    });

    let state = state.clone();
    spawn_local(async move {
        while let Ok(mut output) = output_receiver.recv().await {
            while let Ok(more_output) = output_receiver.try_recv() {
                output.push_str(&more_output);
            }
            state.append_log(client, &output);
            let has_started = output.contains(started_marker(client));
            if has_started && state.session(client) == Session::Opening {
                state.set_session(client, Session::Open);
            }
        }
    });
}

pub fn set_watched(is_watched: bool) {
    IS_WATCHED.store(is_watched, Ordering::Relaxed);
}

struct HeldOutput {
    text: String,
    client: Client,
    held_since: Option<Instant>,
}

impl HeldOutput {
    fn new(client: Client) -> Self {
        Self {
            text: String::new(),
            client,
            held_since: None,
        }
    }

    fn hold(&mut self, output: &str) {
        self.held_since.get_or_insert_with(Instant::now);
        self.text.push_str(output);
    }

    fn is_due(&self, newest_output: &str) -> bool {
        IS_WATCHED.load(Ordering::Relaxed)
            || self
                .held_since
                .is_some_and(|since| since.elapsed() >= LONGEST_UNWATCHED_DELAY)
            || newest_output.contains(started_marker(self.client))
            || game_activity::events_in(newest_output).next().is_some()
    }

    fn release(&mut self, output_sender: &async_channel::Sender<String>) -> bool {
        self.held_since = None;
        let text = std::mem::take(&mut self.text);
        text.is_empty() || output_sender.send_blocking(text).is_ok()
    }
}

fn read_until_writer_finishes(
    mut log: impl Read,
    client: Client,
    writer_finished: &AtomicBool,
    output_sender: &async_channel::Sender<String>,
) {
    let mut held = HeldOutput::new(client);
    let mut unfinished_line = Vec::new();
    let mut chunk = [0; READ_CHUNK_SIZE];

    loop {
        let writer_had_finished = writer_finished.load(Ordering::Acquire);
        let read = match log.read(&mut chunk) {
            Ok(read) => read,
            Err(error) => {
                eprintln!("Stopped following the Roblox log: {error}");
                break;
            }
        };

        if read == 0 {
            if writer_had_finished {
                break;
            }
            if held.is_due("") && !held.release(output_sender) {
                return;
            }
            std::thread::sleep(CHECK_FOR_NEW_OUTPUT_EVERY);
            continue;
        }

        unfinished_line.extend_from_slice(&chunk[..read]);
        if let Some(last_newline) = unfinished_line.iter().rposition(|&byte| byte == b'\n') {
            let complete_lines: Vec<u8> = unfinished_line.drain(..=last_newline).collect();
            let complete_lines = as_text(&complete_lines);
            held.hold(&complete_lines);
            if held.is_due(&complete_lines) && !held.release(output_sender) {
                return;
            }
        }
    }

    held.hold(&as_text(&unfinished_line));
    held.release(output_sender);
}

fn as_text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deliveries(log: &str) -> Vec<String> {
        let (sender, receiver) = async_channel::unbounded();
        read_until_writer_finishes(
            log.as_bytes(),
            Client::Player,
            &AtomicBool::new(true),
            &sender,
        );
        drop(sender);
        std::iter::from_fn(|| receiver.recv_blocking().ok()).collect()
    }

    #[test]
    fn unremarkable_output_is_delivered_together_and_complete() {
        let log = format!(
            "{}unfinished",
            "[FLog::Network] nothing new\n".repeat(5_000)
        );
        assert_eq!(deliveries(&log), [log]);
    }

    #[test]
    fn roblox_starting_is_delivered_at_once() {
        let filler = "x".repeat(READ_CHUNK_SIZE - 1) + "\n";
        let log = format!("[FLog::Graphics] ready\n{filler}{filler}");
        let delivered = deliveries(&log);
        assert!(delivered.len() > 1);
        assert!(delivered[0].contains("[FLog::Graphics]"));
        assert_eq!(delivered.concat(), log);
    }
}
