use serde_json::json;
use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    time::{Duration, Instant},
};
#[cfg(windows)]
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: usize,
        op: usize,
        file: *const u16,
        params: usize,
        dir: usize,
        show: i32,
    ) -> isize;
}
#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn FreeConsole() -> i32;
}
fn open(url: &str) {
    #[cfg(windows)]
    {
        let w: Vec<u16> = url.encode_utf16().chain([0]).collect();
        if unsafe { ShellExecuteW(0, 0, w.as_ptr(), 0, 0, 1) } > 32 {
            unsafe { FreeConsole() };
        }
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("/usr/bin/open")
        .arg(url)
        .status();
}
pub enum Mode {
    Desktop,
    Browser,
    Server,
}
fn preferences(language: &str, theme: &str) -> Option<String> {
    if matches!(language, "auto" | "zh-CN" | "zh-TW" | "en" | "ja")
        && matches!(theme, "system" | "light" | "dark")
    {
        Some(format!("{language}/{theme}"))
    } else {
        None
    }
}
fn preference_path() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        super::macos::support().map(|base| base.join("KeyScope/appearance.txt"))
    }
    #[cfg(windows)]
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("KeyScope")
            .join("appearance.txt"),
    )
}
#[test]
fn appearance_accepts_only_supported_values() {
    assert_eq!(preferences("ja", "dark").as_deref(), Some("ja/dark"));
    assert_eq!(
        preferences("auto", "system").as_deref(),
        Some("auto/system")
    );
    assert!(preferences("en", "dark/light").is_none());
    assert!(preferences("invalid", "light").is_none());
}
fn page() -> String {
    let value = preference_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|raw| {
            raw.split_once('/')
                .and_then(|(lang, theme)| preferences(lang, theme))
        })
        .unwrap_or_else(|| "auto/system".to_owned());
    include_str!("ui.html")
        .replace("APP_VERSION", env!("CARGO_PKG_VERSION"))
        .replace("APP_PREFS", &value)
        .replace("APP_PLATFORM", std::env::consts::OS)
}
fn reply(
    mut socket: TcpStream,
    base: &str,
    host: &str,
    #[cfg(windows)] guard: &mut super::guard::Guard,
    scan: &mut super::Scan,
) -> io::Result<bool> {
    // Empty browser preconnects should not stall the recorder heartbeat.
    socket.set_read_timeout(Some(Duration::from_millis(110)))?;
    socket.set_write_timeout(Some(Duration::from_secs(3)))?;
    let mut input = BufReader::new((&socket).take(16384));
    let mut req = String::new();
    input.read_line(&mut req)?;
    let mut parts = req.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");
    let mut ok = false;
    let mut same_origin = false;
    let mut intent = false;
    for l in input.lines() {
        let l = l?;
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            match k.to_ascii_lowercase().as_str() {
                "host" => ok = v.trim() == host,
                "origin" => same_origin = v.trim() == format!("http://{host}"),
                "x-keyscope" => intent = v.trim() == "focus",
                _ => {}
            }
        }
    }
    let route = path.strip_prefix(base).unwrap_or("invalid");
    let (mime, body) = match (ok, method, route) {
        (true, "POST", s)
            if same_origin
                && intent
                && let Some((lang, theme)) = s
                    .strip_prefix("appearance/")
                    .and_then(|v| v.split_once('/'))
                && let Some(value) = preferences(lang, theme) =>
        {
            let saved = preference_path().is_some_and(|path| {
                path.parent()
                    .is_some_and(|dir| std::fs::create_dir_all(dir).is_ok())
                    && std::fs::write(path, value).is_ok()
            });
            ("application/json", json!({"saved":saved}).to_string())
        }
        #[cfg(windows)]
        (true, "POST", s)
            if same_origin
                && intent
                && let Some((op, id)) = s.split_once('/') =>
        {
            ("application/json", guard.handle(op, id).to_string())
        }
        (true, "GET", "") => ("text/html", page()),
        (true, "GET", "locale.js") => ("text/javascript", include_str!("locale.js").to_owned()),
        (true, "GET", "style.css") => ("text/css", include_str!("style.css").to_string()),
        (true, "GET", "app.js") => ("text/javascript", include_str!("app.js").to_string()),
        (true, "GET", "keyboard.js") => {
            ("text/javascript", include_str!("keyboard.js").to_string())
        }
        (true, "GET", "scan") => ("application/json", {
            *scan = super::Scan::current();
            scan.report().to_string()
        }),
        (true, "GET", "ping") => ("application/json", "{}".into()),
        (true, "GET", s) if s.starts_with("map/") && s.len() < 45 => {
            let v = scan.layout(&s[4..]).unwrap_or_else(|e| json!({"error":e}));
            ("application/json", v.to_string())
        }
        (true, "GET", "config") => (
            "application/json",
            json!({"mcpServers":{"keyscope":{"command":std::env::current_exe()?,"args":["mcp"]}}})
                .to_string(),
        ),
        (true, "GET", s) if s.starts_with("check/") && s.len() < 260 => {
            let key = s[6..]
                .split('.')
                .filter_map(|a| a.parse::<u8>().ok())
                .map(char::from)
                .collect::<String>();
            let v = scan.analyze(&key).unwrap_or_else(|e| json!({"error":e}));
            ("application/json", v.to_string())
        }
        _ => {
            socket.write_all(
                b"HTTP/1.1 404 Not Found\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
            )?;
            return Ok(false);
        }
    };
    write!(
        socket,
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'; style-src 'self' 'unsafe-inline'; script-src 'self'; img-src data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )?;
    Ok(true)
}
pub fn serve(mode: Mode) -> io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let host = listener.local_addr()?.to_string();
    let mut bytes = [0u8; 20];
    #[cfg(target_os = "macos")]
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    #[cfg(windows)]
    {
        #[link(name = "bcrypt")]
        unsafe extern "system" {
            fn BCryptGenRandom(h: usize, out: *mut u8, n: u32, flags: u32) -> i32;
        }
        if unsafe { BCryptGenRandom(0, bytes.as_mut_ptr(), bytes.len() as u32, 2) } != 0 {
            return Err(io::Error::other("RNG unavailable"));
        }
    }
    let base = format!(
        "/{}/",
        bytes.iter().map(|x| format!("{x:02x}")).collect::<String>()
    );
    let url = format!("http://{host}{base}");
    println!("{url}");
    io::stdout().flush()?;
    match mode {
        Mode::Desktop => {
            #[cfg(windows)]
            unsafe {
                FreeConsole();
            }
            let _worker = std::thread::spawn(move || server(listener, base, host, true));
            match super::desktop::show(&url) {
                Ok(()) => return Ok(()),
                Err(err) => {
                    eprintln!("Desktop unavailable: {err}. Starting browser.");
                    #[cfg(windows)]
                    {
                        open(&url);
                        return _worker
                            .join()
                            .unwrap_or_else(|_| Err(io::Error::other("Local UI exited")));
                    }
                    #[cfg(target_os = "macos")]
                    {
                        // Without the AppKit loop the worker cannot dispatch to the main
                        // thread. Restart in browser mode so Carbon calls run there.
                        use std::os::unix::process::CommandExt;
                        return Err(std::process::Command::new(std::env::current_exe()?)
                            .arg("web")
                            .exec());
                    }
                }
            }
        }
        Mode::Browser => open(&url),
        Mode::Server => {}
    }
    server(listener, base, host, false)
}
fn server(listener: TcpListener, base: String, host: String, native: bool) -> io::Result<()> {
    listener.set_nonblocking(true)?;
    let mut last = Instant::now();
    #[cfg(windows)]
    let mut guard = super::guard::Guard::default();
    let mut scan = super::Scan::current();
    // Chromium opens speculative connections before it has a request to send.
    // Poll them without blocking the recorder or closing sockets about to be used.
    let mut pending: Vec<(Instant, TcpStream)> = Vec::new();
    while (native && super::desktop::handle() != 0) || last.elapsed() < Duration::from_secs(150) {
        while pending.len() < 32 {
            match listener.accept() {
                Ok((s, _)) => {
                    s.set_nonblocking(true)?;
                    pending.push((Instant::now(), s));
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            }
        }
        let mut i = 0;
        while i < pending.len() {
            let (opened, s) = &pending[i];
            match s.peek(&mut [0u8; 1]) {
                Ok(0) => {}
                Ok(_) => {
                    let (_, s) = pending.remove(i);
                    s.set_nonblocking(false)?;
                    if reply(
                        s,
                        &base,
                        &host,
                        #[cfg(windows)]
                        &mut guard,
                        &mut scan,
                    )
                    .unwrap_or(false)
                    {
                        last = Instant::now();
                    }
                    continue;
                }
                Err(e)
                    if e.kind() == io::ErrorKind::WouldBlock
                        && opened.elapsed() < Duration::from_secs(30) =>
                {
                    i += 1;
                    continue;
                }
                Err(_) => {}
            }
            pending.remove(i);
        }
        std::thread::sleep(Duration::from_millis(6));
    }
    Ok(())
}
