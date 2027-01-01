use crate::backend::background::Progress;
use crate::backend::launch::end_when_quadra_ends;
use crate::backend::web_window::{self, RunningWebWindow, WebWindow};
use crate::i18n::tr;
use anyhow::{Context, bail};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::process::Stdio;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

const SIGN_IN_PAGE: &str = "https://secure.oculus.com/";
const TOKEN_COOKIE: &str = "oc_ac_at";
const TOKEN_DOMAIN: &str = "oculus.com";
const VIEW: u64 = 1;
const WINDOW_OPENS_WITHIN: Duration = Duration::from_secs(15);
const TRY_AGAIN_AFTER: Duration = Duration::from_millis(100);
const LOOK_FOR_TOKEN_EVERY: Duration = Duration::from_secs(1);

#[derive(Deserialize)]
#[serde(tag = "event", rename_all = "kebab-case")]
enum Event {
    Navigation {
        decision: u64,
    },
    Response {
        decision: u64,
    },
    NewWindow {
        url: String,
    },
    Reply {
        #[serde(default)]
        value: Vec<Cookie>,
    },
    Closed,
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Cookie {
    name: Option<String>,
    value: Option<String>,
    domain: Option<String>,
}

pub struct MetaToken {
    pub value: String,
    pub was_saved: bool,
}

struct SignInWindow {
    requests: UnixStream,
    events: Receiver<Event>,
    _process: RunningWebWindow,
}

pub fn is_signed_in() -> bool {
    web_window::has_meta_sign_in()
}

pub fn sign_out() -> anyhow::Result<()> {
    web_window::forget_meta_sign_in()
}

pub fn access_token(progress: &Progress) -> anyhow::Result<MetaToken> {
    let token = sign_in(progress);
    if token.is_err() {
        sign_out()?;
    }
    token
}

fn sign_in(progress: &Progress) -> anyhow::Result<MetaToken> {
    let mut window = SignInWindow::open()?;
    if let Some(value) = window.saved_token()? {
        return Ok(MetaToken {
            value,
            was_saved: true,
        });
    }
    progress.step(tr!("Waiting for you to sign in to Meta"));
    Ok(MetaToken {
        value: window.ask_for_token()?,
        was_saved: false,
    })
}

impl SignInWindow {
    fn open() -> anyhow::Result<Self> {
        let window = WebWindow::for_meta_sign_in(tr!("Sign in to Meta")).context(tr!(
            "This build of Quadra doesn't include the web page window, so it can't sign in to Meta. Use Roblox from Google Play instead."
        ))?;
        let mut command = window.command();
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        end_when_quadra_ends(&mut command);
        let started = command
            .spawn()
            .context(tr!("Couldn't open the Meta sign-in"))?;
        let socket = window.socket().to_owned();
        let mut process = window.running(started);

        let deadline = Instant::now() + WINDOW_OPENS_WITHIN;
        let requests = loop {
            match UnixStream::connect(&socket) {
                Ok(requests) => break requests,
                Err(_) if process.is_running() && Instant::now() < deadline => {
                    thread::sleep(TRY_AGAIN_AFTER);
                }
                Err(error) => {
                    return Err(error).context(tr!(
                        "Couldn't open the Meta sign-in. It needs WebKitGTK 6.0"
                    ));
                }
            }
        };
        let events = events_from(requests.try_clone()?);
        Ok(Self {
            requests,
            events,
            _process: process,
        })
    }

    fn saved_token(&mut self) -> anyhow::Result<Option<String>> {
        self.look_for_token()?;
        loop {
            if let Event::Reply { value } = self.events.recv().context(stopped())? {
                return Ok(token_in(value));
            }
        }
    }

    fn ask_for_token(&mut self) -> anyhow::Result<String> {
        self.load(SIGN_IN_PAGE)?;
        self.send(&json!({ "op": "visible", "view": VIEW, "visible": true }))?;
        loop {
            match self.events.recv_timeout(LOOK_FOR_TOKEN_EVERY) {
                Ok(Event::Navigation { decision } | Event::Response { decision }) => {
                    self.send(&json!({ "op": "policy", "decision": decision, "allow": true }))?;
                }
                Ok(Event::NewWindow { url }) => self.load(&url)?,
                Ok(Event::Reply { value }) => {
                    if let Some(token) = token_in(value) {
                        return Ok(token);
                    }
                }
                Ok(Event::Closed) => bail!(tr!(
                    "Roblox for Meta Quest needs your Meta account, and the sign-in was closed."
                )),
                Ok(Event::Other) => {}
                Err(RecvTimeoutError::Timeout) => self.look_for_token()?,
                Err(RecvTimeoutError::Disconnected) => bail!(stopped()),
            }
        }
    }

    fn load(&mut self, url: &str) -> anyhow::Result<()> {
        self.send(&json!({ "op": "load", "view": VIEW, "url": url, "headers": {} }))
    }

    fn look_for_token(&mut self) -> anyhow::Result<()> {
        self.send(&json!({ "op": "cookies-get", "request": 0 }))
    }

    fn send(&mut self, request: &Value) -> anyhow::Result<()> {
        self.requests
            .write_all(format!("{request}\n").as_bytes())
            .context(stopped())
    }
}

fn stopped() -> &'static str {
    tr!("The Meta sign-in stopped unexpectedly.")
}

fn events_from(stream: UnixStream) -> Receiver<Event> {
    let (sender, events) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            let event = serde_json::from_str(&line).unwrap_or(Event::Other);
            if sender.send(event).is_err() {
                break;
            }
        }
    });
    events
}

fn token_in(cookies: Vec<Cookie>) -> Option<String> {
    cookies
        .into_iter()
        .filter(|cookie| cookie.name.as_deref() == Some(TOKEN_COOKIE))
        .filter(|cookie| cookie.domain.as_deref().is_some_and(is_token_domain))
        .filter_map(|cookie| cookie.value)
        .find(|value| !value.is_empty())
}

fn is_token_domain(domain: &str) -> bool {
    let domain = domain.trim_start_matches('.');
    domain == TOKEN_DOMAIN || domain.ends_with(&format!(".{TOKEN_DOMAIN}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token_in_reply(cookies: &Value) -> Option<String> {
        let line = json!({ "event": "reply", "request": 0, "value": cookies }).to_string();
        match serde_json::from_str(&line).unwrap() {
            Event::Reply { value } => token_in(value),
            _ => panic!("a reply is read as a reply"),
        }
    }

    #[test]
    fn takes_the_token_only_from_metas_own_domain() {
        let cookie = |name: &str, domain: &str, value: &str| json!({ "name": name, "domain": domain, "value": value, "path": "/", "secure": true, "expires": null });

        assert_eq!(
            token_in_reply(&json!([
                cookie("oc_ac_at", ".evil-oculus.com", "wrong"),
                cookie("locale", ".oculus.com", "en"),
                cookie("oc_ac_at", ".oculus.com", "right"),
            ])),
            Some("right".to_owned())
        );
        assert_eq!(
            token_in_reply(&json!([cookie("oc_ac_at", ".oculus.com", "")])),
            None
        );
        assert_eq!(token_in_reply(&json!([])), None);
    }

    #[test]
    fn an_unknown_event_or_a_failed_reply_is_harmless() {
        let read = |line: &str| serde_json::from_str::<Event>(line).unwrap_or(Event::Other);
        assert!(matches!(
            read(r#"{"event":"load","view":1,"stage":3}"#),
            Event::Other
        ));
        assert!(matches!(
            read(r#"{"event":"reply","request":0,"error":"broken"}"#),
            Event::Reply { value } if value.is_empty()
        ));
        assert!(matches!(
            read(r#"{"event":"closed","view":1}"#),
            Event::Closed
        ));
    }
}
