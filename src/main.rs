//! Usage: filesutra [--demo] [--no-open] [--app: quit after the window closes] | --report [folder]  (report: JSON, changes nothing)
use std::fs::File;
use filesutra::*;
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tiny_http::{Header, Method, Request, Response, Server};

const PORT: u16 = 8770;
const PAGE: &str = include_str!("../index.html");

struct App {
    port: u16,
    token: String,
    start: Vec<String>,
    // the last plan shown; only these files can be moved or previewed
    items: Mutex<Vec<Item>>,
    suggested: Mutex<Vec<Suggestion>>,
    changing: Mutex<()>, // one sort, rename or undo at a time
    found: Mutex<Vec<String>>, // what the last search listed
    seen: Mutex<Option<Instant>>, // last sign of life from the window
}

fn header(request: &Request, name: &'static str) -> String {
    request.headers().iter().find(|h| h.field.equiv(name)).map(|h| h.value.as_str().to_string()).unwrap_or_default()
}

fn send(request: Request, code: u16, body: Vec<u8>, kind: &str) {
    let kind = Header::from_bytes("Content-Type", kind).expect("plain ASCII header");
    // no other page may put ours in a frame
    let framed = Header::from_bytes("Content-Security-Policy", "frame-ancestors 'none'").expect("plain ASCII header");
    let _ = request.respond(Response::from_data(body).with_status_code(code).with_header(kind).with_header(framed));
}

fn reply(request: Request, code: u16, body: &impl Serialize) {
    send(request, code, serde_json::to_vec(body).unwrap_or_default(), "application/json");
}

fn thumb(app: &App, query: &str) -> Option<(Vec<u8>, String)> {
    let value = |key: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|(k, v)| *k == key && !v.is_empty()).map(|(_, v)| v.to_string());
    if query.split('&').filter(|p| p.starts_with("t=")).count() != 1 || value("t")? != app.token {
        return None;
    }
    let index: usize = value("i")?.parse().ok()?;
    let path = app.items.lock().unwrap().get(index)?.path.clone();
    let path = Path::new(&path);
    let ext = path.extension()?.to_str()?.to_lowercase();
    if !["jpg", "jpeg", "png", "gif", "webp"].contains(&ext.as_str()) || online_only(path).ok()? {
        return None;
    }
    Some((std::fs::read(path).ok()?, format!("image/{}", ext.replace("jpg", "jpeg"))))
}

fn strings(data: &Value, key: &str) -> Result<Vec<String>> {
    match data.get(key) {
        None => Ok(vec![]),
        Some(v) => Ok(serde_json::from_value(v.clone())?),
    }
}

fn to_value(value: impl Serialize) -> Result<Value> {
    Ok(serde_json::to_value(value)?)
}

/// None: no such address.
fn post(app: &App, url: &str, body: &str) -> Result<Option<Value>> {
    let data: Value = serde_json::from_str(if body.is_empty() { "{}" } else { body })?;
    let start = || app.start.first().map(check_folder).transpose();
    let value = match url {
        "/places" => places(),
        "/scan" => {
            let roots = strings(&data, "folders")?.iter().filter(|f| !f.trim().is_empty()).map(check_folder).collect::<Result<Vec<PathBuf>>>()?;
            if roots.is_empty() {
                return Err(Error("Pick at least one folder or drive.".into()));
            }
            let deep = data.get("deep").and_then(Value::as_bool).unwrap_or(false);
            let items = plan(&roots, deep)?;
            *app.items.lock().unwrap() = items.clone();
            json!({ "items": items })
        }
        "/auto" => {
            let only = match data.get("folder").and_then(Value::as_str).filter(|f| !f.is_empty()) {
                Some(f) => Some(check_folder(f)?),
                None => start()?,
            };
            let quick = data.get("quick").and_then(Value::as_bool).unwrap_or(false);
            let result = scan(only.as_deref(), only.is_none() && !quick)?;
            *app.items.lock().unwrap() = result.items.clone();
            to_value(result)?
        }
        "/sort" => {
            let _one = app.changing.lock().unwrap();
            let items = app.items.lock().unwrap().clone();
            let result = apply(&items, &strings(&data, "trash")?, None, &strings(&data, "skip")?)?;
            // what is still where it was can be offered again
            app.items.lock().unwrap().retain(|i| Path::new(&i.path).exists());
            to_value(result)?
        }
        // only the installed app asks: a terminal copy uses the terminal's own access
        "/access" => json!({ "ok": !std::env::args().any(|a| a == "--app") || full_access() }),
        "/newer" => json!({ "version": newer_version() }),
        "/update" => {
            let _one = app.changing.lock().unwrap(); // never in the middle of moving files
            update()?;
            json!({})
        }
        "/allow" => {
            open_access_settings()?;
            json!({})
        }
        "/similar" => {
            let _one = app.changing.lock().unwrap();
            let groups = similar_photos();
            // what is shown is added to the plan, so only these can be previewed or sent to the Trash
            let mut items = app.items.lock().unwrap();
            let shown: Vec<Vec<Value>> = groups.into_iter().map(|group| group.into_iter().map(|photo| {
                let at = items.iter().position(|i| i.path == photo.path).unwrap_or_else(|| {
                    items.push(photo.clone());
                    items.len() - 1
                });
                json!({ "at": at, "item": photo })
            }).collect()).collect();
            json!({ "groups": shown })
        }
        "/search" => {
            let word = |k: &str| data.get(k).and_then(Value::as_str).unwrap_or("");
            let hits = search(word("q"), word("kind"), data.get("deep").and_then(Value::as_bool).unwrap_or(false));
            *app.found.lock().unwrap() = hits.iter().map(|h| h.path.clone()).collect();
            json!({ "hits": hits })
        }
        "/reveal" => {
            // only a file the last search listed, so the page cannot name any path
            let at = data.get("i").and_then(Value::as_u64).unwrap_or(u64::MAX) as usize;
            if let Some(path) = app.found.lock().unwrap().get(at) {
                if data.get("preview").and_then(Value::as_bool).unwrap_or(false) {
                    preview(path)?;
                } else {
                    reveal(path)?;
                }
            }
            json!({})
        }
        "/undo" => {
            let _one = app.changing.lock().unwrap();
            to_value(undo(data.get("id").and_then(Value::as_str).unwrap_or(""))?)?
        }
        "/names" => {
            let found = names(start()?.as_deref())?;
            *app.suggested.lock().unwrap() = found.clone();
            json!({ "names": found })
        }
        "/rename" => {
            let _one = app.changing.lock().unwrap();
            let suggested = std::mem::take(&mut *app.suggested.lock().unwrap());
            to_value(rename(&suggested, &strings(&data, "paths")?)?)?
        }
        "/history" => json!({ "history": history()? }),
        "/protected" => {
            let paths = if data.get("paths").is_some() { set_protected(&strings(&data, "paths")?)? } else { protected() };
            app.items.lock().unwrap().clear(); // an old plan may list something that is now protected
            json!({ "paths": paths })
        }
        _ => return Ok(None),
    };
    Ok(Some(value))
}

fn handle(app: &App, mut request: Request) {
    let host = header(&request, "Host");
    let local = host == format!("127.0.0.1:{}", app.port) || host == format!("localhost:{}", app.port);
    let url = request.url().to_string();
    let not_found = json!({"error": "Not found"});
    match request.method() {
        Method::Get => {
            let (path, query) = url.split_once('?').unwrap_or((&url, ""));
            // only whoever can read the key file gets the page, and with it the token
            if local && path == "/" && query == format!("k={}", app.token) {
                let start = serde_json::to_string(&app.start).unwrap_or_default().replace('<', "\\u003c");
                let page = PAGE.replace("__VERSION__", env!("CARGO_PKG_VERSION")).replace("__TOKEN__", &app.token).replace("__START__", &start);
                return send(request, 200, page.into_bytes(), "text/html; charset=utf-8");
            }
            if local && path == "/thumb" {
                if let Some((bytes, kind)) = thumb(app, query) {
                    return send(request, 200, bytes, &kind);
                }
            }
            reply(request, 404, &not_found)
        }
        Method::Post => {
            // the token stops other web pages from moving files through this server
            if !local || header(&request, "X-Token") != app.token {
                return reply(request, 403, &json!({"error": "Refresh the page and try again."}));
            }
            *app.seen.lock().unwrap() = Some(Instant::now());
            if url == "/ping" {
                return reply(request, 200, &json!({}));
            }
            let mut body = String::new();
            let result = match request.as_reader().read_to_string(&mut body) {
                Ok(_) => post(app, &url, &body),
                Err(e) => Err(e.into()),
            };
            match result {
                Ok(Some(value)) => reply(request, 200, &value),
                Ok(None) => reply(request, 404, &not_found),
                Err(e) => reply(request, 400, &json!({"error": e.0})),
            }
        }
        _ => reply(request, 501, &json!({"error": "Unsupported method"})),
    }
}

/// Its own window without tabs where Chrome or Edge allows it, else the usual browser.
fn open_browser(url: &str) {
    #[cfg(target_os = "macos")]
    {
        let own = ["Google Chrome", "Microsoft Edge", "Brave Browser"].into_iter().find(|n| Path::new(&format!("/Applications/{n}.app")).is_dir());
        let _ = match own {
            Some(name) => std::process::Command::new("open").args(["-na", name, "--args", &format!("--app={url}")]).spawn(),
            None => std::process::Command::new("open").arg(url).spawn(),
        };
    }
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd").args(["/C", "start", "", "msedge", &format!("--app={url}")]).spawn();
    #[cfg(not(any(target_os = "macos", windows)))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn run(args: &[String]) -> Result<()> {
    if let Some(at) = args.iter().position(|a| a == "--report") {
        let found = report(args.get(at + 1).map_or("", String::as_str))?;
        println!("{}", serde_json::to_string_pretty(&found)?);
        return Ok(());
    }
    let mut start = vec![];
    if args.iter().any(|a| a == "--demo") {
        start.push(demo_folder()?.to_string_lossy().into_owned());
        let data = temp_folder("sorter-demo-data-")?;
        let mut config = CONFIG.write().unwrap();
        config.history = Some(data.join("history"));
        config.protected = Some(data.join("protected.json"));
        config.log_dir = Some(data);
    }
    let windowed = args.iter().any(|a| a == "--app");
    let folder = own_folder()?;
    // the app runs once: whoever holds the lock owns the address written beside it
    let lock = File::options().create(true).write(true).truncate(false).open(folder.join("lock"))?;
    let address = folder.join("url");
    if windowed && lock.try_lock().is_err() {
        let url = std::fs::read_to_string(&address)?;
        println!("{url}");
        if !args.iter().any(|a| a == "--no-open") {
            open_browser(&url);
        }
        return Ok(());
    }
    // the app takes any free port, so no other program can be waiting on it
    let server = Server::http(("127.0.0.1", if windowed { 0 } else { PORT }))
        .map_err(|e| Error(format!("Cannot start: {e}")))?;
    let port = server.server_addr().to_ip().map_or(PORT, |a| a.port());
    let key = new_key()?;
    let url = format!("http://127.0.0.1:{port}/?k={key}");
    if windowed {
        std::fs::write(&address, &url)?;
    }
    let app = Arc::new(App {
        port,
        token: key,
        start,
        items: Mutex::default(),
        suggested: Mutex::default(),
        changing: Mutex::default(),
        seen: Mutex::default(),
        found: Mutex::default(),
    });
    // the search list: last time's at once, then fresh, again every ten minutes
    std::thread::spawn(|| {
        load_index();
        // walking folders before the switch is on would bring up a pop-up for each one
        while std::env::args().any(|a| a == "--app") && !full_access() {
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
        loop {
            refresh_index();
            std::thread::sleep(std::time::Duration::from_secs(600));
        }
    });
    if args.iter().any(|a| a == "--app") {
        let app = app.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(Duration::from_secs(10));
            // hidden windows may only check in once a minute
            let gone = app.seen.lock().unwrap().is_some_and(|at| at.elapsed() > Duration::from_secs(150));
            // never stop halfway through moving files
            if gone && app.changing.try_lock().is_ok() {
                std::process::exit(0);
            }
        });
    }
    if windowed {
        println!("{url}"); // the Mac window reads this line
    } else {
        println!("File Sutra is running: {url}  (close this window to stop)");
    }
    if !args.iter().any(|a| a == "--no-open") {
        open_browser(&url);
    }
    for request in server.incoming_requests() {
        let app = app.clone();
        std::thread::spawn(move || handle(&app, request));
    }
    Ok(())
}

fn main() {
    if let Err(e) = run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
