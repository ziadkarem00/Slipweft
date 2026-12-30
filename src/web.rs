use crate::desk::Desk;
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

struct Session {
    host: String,
    key: String,
    desk: Mutex<Desk>,
    last: Mutex<Instant>,
    quit: AtomicBool,
    clients: AtomicUsize,
}

fn respond(stream: &mut TcpStream, status: &str, mime: &str, body: &[u8]) {
    let _=write!(stream,"HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nContent-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n\r\n",body.len());
    let _ = stream.write_all(body);
}
fn request(stream: &mut TcpStream, state: &Session) -> Option<()> {
    // Winsock may inherit the listener's nonblocking mode. Wait for the browser's
    // first bytes even if the TCP handshake completes before the request arrives.
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(5)))
        .ok()?;
    let mut reader = BufReader::new(&mut *stream);
    let mut head = String::new();
    let mut limit = (&mut reader).take(16384);
    while !head.ends_with("\r\n\r\n") {
        if limit.read_line(&mut head).ok()? == 0 {
            return None;
        }
    }
    let mut lines = head.lines();
    let mut first = lines.next()?.split_whitespace();
    let (method, path) = (first.next()?, first.next()?);
    let mut headers = std::collections::HashMap::new();
    for line in lines.filter(|l| !l.is_empty()) {
        let (k, v) = line.split_once(':')?;
        if headers.insert(k.to_ascii_lowercase(), v.trim()).is_some() {
            return None;
        }
    }
    let header = |key: &str| headers.get(key).copied().unwrap_or("");
    if header("host") != state.host || headers.contains_key("transfer-encoding") {
        return None;
    }
    if method == "GET" {
        let (mime, body): (&str, &[u8]) = match path {
            "/" => (
                "text/html; charset=utf-8",
                include_bytes!("../ui/index.html"),
            ),
            "/style.css" => ("text/css", include_bytes!("../ui/style.css")),
            "/desk.js" => ("text/javascript", include_bytes!("../ui/desk.js")),
            "/mark.svg" => ("image/svg+xml", include_bytes!("../ui/mark.svg")),
            "/example.csv" => ("text/csv", include_bytes!("../examples/inbox/01.csv")),
            _ => return None,
        };
        respond(stream, "200 OK", mime, body);
        return Some(());
    }
    let size = header("content-length").parse::<usize>().ok()?;
    if method != "POST"
        || header("origin") != format!("http://{}", state.host)
        || header("x-slipweft") != state.key
        || header("content-type") != "application/json"
    {
        // Drain tiny rejected requests so Windows can deliver the 403 before closing.
        if size <= 4096 {
            let mut discard = [0u8; 4096];
            reader.read_exact(&mut discard[..size]).ok()?;
        }
        return None;
    }
    if size > 5_000_000 {
        return None;
    }
    let mut bytes = vec![0; size];
    reader.read_exact(&mut bytes).ok()?;
    let data: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    *state.last.lock().ok()? = Instant::now();
    let mut desk = state.desk.lock().ok()?;
    let result = match path {
        "/process" => desk.process(&data),
        "/export" => desk.export(&data),
        "/clear" => {
            desk.clear();
            Ok(vec![])
        }
        "/quit" | "/ping" => Ok(vec![]),
        _ => return None,
    };
    drop(desk);
    match result {
        Ok(bytes) => respond(stream, "200 OK", "application/octet-stream", &bytes),
        Err(e) => respond(
            stream,
            "422 Unprocessable Entity",
            "text/plain; charset=utf-8",
            e.as_bytes(),
        ),
    }
    if path == "/quit" {
        state.quit.store(true, Relaxed);
    }
    Some(())
}

#[cfg(windows)]
fn open(url: &str) -> bool {
    use std::ptr::null;
    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteW(
            hwnd: isize,
            verb: *const u16,
            file: *const u16,
            args: *const u16,
            dir: *const u16,
            show: i32,
        ) -> isize;
    }
    let path: Vec<_> = url.encode_utf16().chain([0]).collect();
    // The only target is the loopback URL generated below. No shell command line.
    unsafe { ShellExecuteW(0, null(), path.as_ptr(), null(), null(), 1) > 32 }
}
#[cfg(not(windows))]
fn open(url: &str) -> bool {
    std::process::Command::new(if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    })
    .arg(url)
    .spawn()
    .is_ok()
}
pub fn serve(auto: bool) -> Result<(), String> {
    let server = TcpListener::bind(("127.0.0.1", 0)).map_err(|_| "Cannot open local port.")?;
    server
        .set_nonblocking(true)
        .map_err(|_| "Cannot start local server.")?;
    let host = server
        .local_addr()
        .map_err(|_| "No local address.")?
        .to_string();
    let mut token = [0; 16];
    getrandom::fill(&mut token).map_err(|_| "Cannot initialize session.")?;
    let key = format!("{:032x}", u128::from_ne_bytes(token));
    let url = format!("http://{host}/#{key}");
    let state = Arc::new(Session {
        host,
        key,
        desk: Mutex::default(),
        last: Mutex::new(Instant::now()),
        quit: AtomicBool::new(false),
        clients: AtomicUsize::new(0),
    });
    if !auto || !open(&url) {
        println!("{url}");
    } else {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            extern "system" {
                fn FreeConsole() -> i32;
            }
            // Detach this process only after a successful browser launch.
            unsafe {
                FreeConsole();
            }
        }
    }
    while !state.quit.load(Relaxed)
        && state.last.lock().unwrap().elapsed() < Duration::from_secs(600)
    {
        match server.accept() {
            Ok((mut stream, _)) => {
                if state.clients.load(Relaxed) >= 8 {
                    continue;
                }
                state.clients.fetch_add(1, Relaxed);
                let shared = state.clone();
                thread::spawn(move || {
                    if request(&mut stream, &shared).is_none() {
                        respond(
                            &mut stream,
                            "403 Forbidden",
                            "text/plain",
                            b"Request refused. Reopen Slipweft.",
                        );
                    }
                    shared.clients.fetch_sub(1, Relaxed);
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(20))
            }
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::ConnectionAborted
                        | std::io::ErrorKind::ConnectionReset
                        | std::io::ErrorKind::Interrupted
                ) =>
            {
                continue
            }
            Err(_) => return Err("Local connection failed.".into()),
        }
    }
    Ok(())
}
