// The engine's web console, hosted live from the engine's own address.
// Nothing is copied or reimplemented here: the webview points at the engine's
// URL so the console stays exact and version-synced with the engine that
// serves it. Navigation is allowed only to that origin, and devtools stay off
// in release builds.
//
// The URL comes from the Manager's server state (`GET /m/v1/server` ->
// `{state, port, pid, engine, health, error, command}`, see docs/protocol.md):
// `port` is the API port, and the console is served on the same port unless the
// engine was started with `--web-port`, which the Manager reports on `command`.

/// The engine's console URL on `host`, or None while the engine is not running.
/// `host` is where the engine runs: `127.0.0.1` for the local machine, the
/// machine's address for one reached over the network.
pub fn console_url(server: &serde_json::Value, host: &str) -> Option<String> {
    if server["state"] != "running" {
        return None;
    }
    // Host comes from machine state (discovery/pairing), so reject anything
    // that could smuggle a path, scheme, or whitespace into the URL.
    if host.is_empty()
        || host.starts_with('[')
        || host.contains(|c: char| c.is_whitespace() || matches!(c, '/' | '?' | '#' | '@'))
    {
        return None;
    }
    let port = u16::try_from(server["port"].as_u64()?).ok()?;
    let web_port = web_port_from_command(&server["command"]);
    let host = if host.contains(':') { format!("[{host}]") } else { host.to_owned() };
    Some(format!("http://{host}:{}/", web_port.unwrap_or(port)))
}

/// The port from a `--web-port N` argument, when present. The Manager reports
/// `command` as an argv array (`Vec<String>`), not a string, so both forms
/// are accepted.
fn web_port_from_command(command: &serde_json::Value) -> Option<u16> {
    let args: Vec<&str> = match command {
        serde_json::Value::Array(items) => items.iter().filter_map(|v| v.as_str()).collect(),
        serde_json::Value::String(s) => s.split_whitespace().collect(),
        _ => return None,
    };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        if *arg == "--web-port" {
            return it.next().and_then(|v| v.parse().ok());
        }
        if let Some(value) = arg.strip_prefix("--web-port=") {
            return value.parse().ok();
        }
    }
    None
}

/// The origin of a console URL, e.g. `http://127.0.0.1:8080`.
/// Parsed by hand: the app has no URL crate, and the console URL is always a
/// plain `http://host:port` built by the app itself.
pub fn engine_origin(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let host_port = rest.split(['/', '?', '#']).next()?;
    if host_port.is_empty() {
        return None;
    }
    let (host, port) = if let Some(rest) = host_port.strip_prefix('[') {
        let (host, rest) = rest.split_once(']')?;
        let port = rest.strip_prefix(':').and_then(|p| p.parse::<u16>().ok());
        if !rest.is_empty() && port.is_none() {
            return None;
        }
        (format!("[{host}]"), port)
    } else {
        match host_port.rsplit_once(':') {
            Some((host, port)) => {
                // A bare IPv6 literal with a port is ambiguous; only accept it
                // when the trailing segment parses as a port.
                let port = port.parse::<u16>().ok()?;
                (host.to_owned(), Some(port))
            }
            None => (host_port.to_owned(), None),
        }
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    let host = if host.contains(':') && !host.starts_with('[') { format!("[{host}]") } else { host };
    if host.is_empty() {
        return None;
    }
    let mut origin = format!("{scheme}://{host}");
    if let Some(port) = port {
        origin.push(':');
        origin.push_str(&port.to_string());
    }
    Some(origin)
}

/// True when a navigation target stays on the engine origin.
pub fn allowed(url: &str, origin: &str) -> bool {
    if url.is_empty() {
        return true;
    }
    url == origin || url.starts_with(&format!("{origin}/"))
}

/// The webview that hosts the console. Available wherever wry is: macOS
/// (WKWebView), Windows (WebView2) and Linux (WebKitGTK, X11 child windows).
#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub fn builder(origin: &str, url: &str) -> wry::WebViewBuilder<'static> {
    let origin = origin.to_owned();
    let url = url.to_owned();
    wry::WebViewBuilder::new()
        .with_url(url)
        .with_devtools(cfg!(debug_assertions))
        .with_autoplay(false)
        .with_back_forward_navigation_gestures(false)
        .with_navigation_handler(move |target| allowed(&target, &origin))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_console_url_follows_the_manager_server_state() {
        let server = json!({"state": "running", "port": 8080});
        assert_eq!(console_url(&server, "127.0.0.1").as_deref(), Some("http://127.0.0.1:8080/"));
        let stopped = json!({"state": "stopped", "port": 8080});
        assert_eq!(console_url(&stopped, "127.0.0.1"), None);
        let starting = json!({"state": "starting", "port": 8080});
        assert_eq!(console_url(&starting, "127.0.0.1"), None);
        let no_port = json!({"state": "running"});
        assert_eq!(console_url(&no_port, "127.0.0.1"), None);
    }

    #[test]
    fn the_console_url_uses_the_machine_host() {
        let server = json!({"state": "running", "port": 8080});
        assert_eq!(console_url(&server, "100.90.24.61").as_deref(), Some("http://100.90.24.61:8080/"));
        let split = json!({"state": "running", "port": 8080, "command": ["serve", "--web-port", "9090"]});
        assert_eq!(console_url(&split, "10.0.0.2").as_deref(), Some("http://10.0.0.2:9090/"));
    }

    #[test]
    fn web_port_splits_the_console_from_the_api() {
        let server = json!({"state": "running", "port": 8080, "command": ["serve", "--web-port", "9090"]});
        assert_eq!(console_url(&server, "127.0.0.1").as_deref(), Some("http://127.0.0.1:9090/"));
        let server = json!({"state": "running", "port": 8080, "command": ["serve", "--web-port=9091", "--gpu", "0"]});
        assert_eq!(console_url(&server, "127.0.0.1").as_deref(), Some("http://127.0.0.1:9091/"));
        let server = json!({"state": "running", "port": 8080, "command": ["serve", "--gpu", "0"]});
        assert_eq!(console_url(&server, "127.0.0.1").as_deref(), Some("http://127.0.0.1:8080/"));
        let server = json!({"state": "running", "port": 8080, "command": ["serve"]});
        assert_eq!(console_url(&server, "127.0.0.1").as_deref(), Some("http://127.0.0.1:8080/"));
    }

    #[test]
    fn ipv6_hosts_are_bracketed_and_bad_hosts_rejected() {
        let server = json!({"state": "running", "port": 8080});
        assert_eq!(
            console_url(&server, "fd7a:115c:a1e0::6b3a:183e").as_deref(),
            Some("http://[fd7a:115c:a1e0::6b3a:183e]:8080/")
        );
        assert_eq!(console_url(&server, "evil.com/path"), None);
        assert_eq!(console_url(&server, ""), None);
        assert_eq!(engine_origin("http://[::1]:8080/").as_deref(), Some("http://[::1]:8080"));
        assert_eq!(engine_origin("http://::1:8080").as_deref(), Some("http://[::1]:8080"));
    }

    #[test]
    fn origin_normalises_scheme_host_and_port() {
        assert_eq!(engine_origin("http://127.0.0.1:8080/").as_deref(), Some("http://127.0.0.1:8080"));
        assert_eq!(engine_origin("http://localhost:8080").as_deref(), Some("http://localhost:8080"));
        assert_eq!(engine_origin("HTTP://127.0.0.1.:8080").as_deref(), Some("http://127.0.0.1:8080"));
        assert_eq!(engine_origin("http://127.0.0.1").as_deref(), Some("http://127.0.0.1"));
        assert_eq!(engine_origin("http://127.0.0.1:8080/api-monitor").as_deref(), Some("http://127.0.0.1:8080"));
    }

    #[test]
    fn non_http_schemes_and_garbage_are_rejected() {
        assert_eq!(engine_origin("file:///C:/web/index.html"), None);
        assert_eq!(engine_origin("ftp://127.0.0.1:8080"), None);
        assert_eq!(engine_origin("http://"), None);
        assert_eq!(engine_origin("http://127.0.0.1:notaport"), None);
        assert_eq!(engine_origin("https://example.com:8080").as_deref(), Some("https://example.com:8080"));
    }

    #[test]
    fn only_the_engine_origin_is_allowed() {
        let origin = "http://127.0.0.1:8080";
        assert!(allowed("", origin));
        assert!(allowed("http://127.0.0.1:8080/", origin));
        assert!(allowed("http://127.0.0.1:8080/api-monitor", origin));
        assert!(allowed("http://127.0.0.1:8080/api/state/stream", origin));
        assert!(!allowed("http://evil.com", origin));
        assert!(!allowed("http://127.0.0.1:8081", origin));
        assert!(!allowed("http://127.0.0.1:8080.evil.com", origin));
        assert!(!allowed("file:///C:/web/index.html", origin));
        assert!(!allowed("https://127.0.0.1:8080", origin));
    }
}
