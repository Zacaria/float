use crate::PersistedState;
use serde::Serialize;
use std::time::Duration;

pub const DEFAULT_ENDPOINT: &str = "https://havesome-feedback.havesomecode.io/v1/usage";

// Contract: code slug a-z0-9_- max 32; French plural label max 60, shown after a number, never user text.
#[derive(Serialize)]
pub struct UseCase {
    code: &'static str,
    label: &'static str,
}

pub const FILE_OPENED: UseCase = UseCase {
    code: "file-opened",
    label: "ouvertures de fichiers",
};
pub const REMINDER_STARTED: UseCase = UseCase {
    code: "reminder-started",
    label: "rappels activés",
};
pub const REMINDER_DONE: UseCase = UseCase {
    code: "reminder-done",
    label: "rappels terminés",
};
pub const SLIDESHOW_STARTED: UseCase = UseCase {
    code: "slideshow-started",
    label: "diaporamas lancés",
};

#[derive(Serialize)]
pub struct UsagePing {
    project: &'static str,
    install_id: String,
    event: String,
    version: String,
    os: &'static str,
    features: Vec<&'static str>,
    #[serde(flatten)]
    pub use_case: Option<UseCase>,
}

pub fn endpoint() -> String {
    std::env::var("FLOAT_USAGE_ENDPOINT").unwrap_or_else(|_| DEFAULT_ENDPOINT.to_string())
}

pub fn build_ping(settings: &PersistedState, event: &str, version: &str) -> Option<UsagePing> {
    if !settings.usage_stats_enabled {
        return None;
    }
    let install_id = settings.install_id.clone()?;
    let mut features = Vec::new();
    for (enabled, name) in [
        (settings.reminder_enabled, "reminder"),
        (settings.reminder_require_done, "reminder_done"),
        (settings.slideshow_enabled, "slideshow"),
        (settings.click_through, "click_through"),
        (settings.aspect_lock, "aspect_lock"),
        (settings.blur_enabled, "blur"),
    ] {
        if enabled {
            features.push(name);
        }
    }
    Some(UsagePing {
        project: "float",
        install_id,
        event: event.into(),
        version: version.into(),
        os: std::env::consts::OS,
        features,
        use_case: None,
    })
}

pub fn daily_due(last_ping_ms: Option<u64>, now_ms: u64) -> bool {
    last_ping_ms.is_none_or(|last| now_ms.saturating_sub(last) >= 24 * 60 * 60 * 1000)
}

pub fn post(endpoint: &str, ping: &UsagePing) -> Result<u16, Box<ureq::Error>> {
    let response = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(10))
        .build()
        .post(endpoint)
        .send_json(ping)?;
    Ok(response.status())
}

pub fn send(endpoint: String, ping: UsagePing) {
    std::thread::spawn(move || {
        let _ = post(&endpoint, &ping);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
        time::Instant,
    };

    fn fixture() -> PersistedState {
        PersistedState {
            install_id: Some("550e8400-e29b-41d4-a716-446655440000".into()),
            reminder_enabled: true,
            reminder_folder: Some("/Users/someone/Secret Exercises/jifa".into()),
            ..Default::default()
        }
    }

    #[test]
    fn payload_is_minimal_and_never_contains_paths() {
        let json =
            serde_json::to_value(build_ping(&fixture(), "launch", "0.3.0").unwrap()).unwrap();
        let mut keys: Vec<_> = json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "event",
                "features",
                "install_id",
                "os",
                "project",
                "version"
            ]
        );
        assert_eq!(json["project"], "float");
        let serialized = json.to_string();
        assert!(serialized.contains("reminder"));
        for forbidden in ["Secret", "someone", "/"] {
            assert!(!serialized.contains(forbidden));
        }
    }

    #[test]
    fn click_use_cases_have_stable_valid_codes_and_labels() {
        let cases = [
            (FILE_OPENED, "file-opened", "ouvertures de fichiers"),
            (REMINDER_STARTED, "reminder-started", "rappels activés"),
            (REMINDER_DONE, "reminder-done", "rappels terminés"),
            (SLIDESHOW_STARTED, "slideshow-started", "diaporamas lancés"),
        ];
        let mut codes = std::collections::HashSet::new();
        for (use_case, code, label) in cases {
            let mut ping = build_ping(&fixture(), "click", "0.3.0").unwrap();
            ping.use_case = Some(use_case);
            let json = serde_json::to_value(ping).unwrap();
            assert_eq!(json["event"], "click");
            assert_eq!(json["code"], code);
            assert_eq!(json["label"], label);
            assert!(!code.is_empty() && code.len() <= 32);
            assert!(code
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'_' || c == b'-'));
            assert!(!label.is_empty() && label.chars().count() <= 60);
            assert!(codes.insert(code));
        }
    }

    #[test]
    fn disabled_or_missing_id_has_no_ping() {
        let mut settings = fixture();
        settings.usage_stats_enabled = false;
        assert!(build_ping(&settings, "launch", "0.3.0").is_none());
        settings.usage_stats_enabled = true;
        settings.install_id = None;
        assert!(build_ping(&settings, "launch", "0.3.0").is_none());
    }

    #[test]
    fn daily_boundaries() {
        let hour = 60 * 60 * 1000;
        assert!(daily_due(None, 0));
        assert!(!daily_due(Some(0), 23 * hour));
        assert!(daily_due(Some(0), 24 * hour));
    }

    #[test]
    fn post_captures_json_and_204() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 4096];
            loop {
                let size = stream.read(&mut buffer).unwrap();
                assert!(size > 0);
                request.extend_from_slice(&buffer[..size]);
                if let Some(end) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&request[..end]);
                    let length: usize = headers
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse().unwrap())
                        })
                        .unwrap();
                    if request.len() >= end + 4 + length {
                        break;
                    }
                }
            }
            stream
                .write_all(b"HTTP/1.1 204 No Content\r\n\r\n")
                .unwrap();
            let end = request.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
            serde_json::from_slice::<serde_json::Value>(&request[end..]).unwrap()
        });
        let ping = build_ping(&fixture(), "launch", "0.3.0").unwrap();
        assert_eq!(
            post(&format!("http://{address}/v1/usage"), &ping).unwrap(),
            204
        );
        let captured = server.join().unwrap();
        println!("captured body: {captured}");
        assert_eq!(captured, serde_json::to_value(ping).unwrap());
    }

    #[test]
    fn disabled_gate_makes_no_connection() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let mut settings = fixture();
        settings.usage_stats_enabled = false;
        if let Some(ping) = build_ping(&settings, "launch", "0.3.0") {
            send(
                format!("http://{}/v1/usage", listener.local_addr().unwrap()),
                ping,
            );
        }
        let deadline = Instant::now() + Duration::from_millis(150);
        while Instant::now() < deadline {
            assert!(
                matches!(listener.accept(), Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock)
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
