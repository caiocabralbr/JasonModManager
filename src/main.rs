#![cfg_attr(not(test), windows_subsystem = "windows")]
use std::{
    env, fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    os::windows::process::CommandExt,
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
type Res = Result<String, String>;
const FEED: &str = "https://raw.githubusercontent.com/4lwayz/portwatch-vi/main/data/mods.json";
const UI: &str = include_str!("index.html");
const HIDDEN: u32 = 0x08000000;
static WRITES: Mutex<()> = Mutex::new(());
fn err<T: ToString>(e: T) -> String {
    e.to_string()
}
fn quote(s: &str) -> String {
    let mut r = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => r.push_str("\\\\"),
            '"' => r.push_str("\\\""),
            c if c.is_control() => r.push_str(&format!("\\u{:04x}", c as u32)),
            _ => r.push(c),
        }
    }
    r.push('"');
    r
}
fn token() -> String {
    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(h: usize, p: *mut u8, n: u32, f: u32) -> i32;
    }
    let mut x = [0u8; 24];
    assert_eq!(unsafe { BCryptGenRandom(0, x.as_mut_ptr(), 24, 2) }, 0);
    x.iter().map(|v| format!("{v:02x}")).collect()
}
fn repo(s: &str) -> bool {
    s.len() <= 160
        && s.split('/').count() == 2
        && s.split('/').all(|v| {
            !v.is_empty()
                && v != "."
                && v != ".."
                && v.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        })
}
mod local;
use local::run as bridge;
fn curl(url: &str, dest: Option<&Path>) -> Res {
    let mut c = Command::new(
        Path::new(&env::var("SystemRoot").unwrap_or("C:\\Windows".into()))
            .join("System32/curl.exe"),
    );
    c.creation_flags(HIDDEN).args([
        "-q",
        "--globoff","--fail",
        "--silent",
        "--show-error",
        "--location",
        "--max-redirs",
        "5",
        "--proto",
        "=https",
        "--proto-redir",
        "=https",
        "--connect-timeout",
        "10",
        "-A",
        "JasonModManager/2.4",
        "--retry",
        "1",
    ]);
    if let Some(d) = dest {
        c.args([
            "--max-time",
            "360",
            "--max-filesize",
            "536870912",
            "--output",
        ])
        .arg(d);
    } else {
        c.args(["--max-time", "24", "--max-filesize", "12582912"]);
    }
    let o = {if url.ends_with("/readme"){c.args(["-H","Accept: application/vnd.github.raw+json"]);}c.arg(url)}.output().map_err(err)?;
    if !o.status.success() {
        let msg = String::from_utf8_lossy(&o.stderr);
        return Err(if msg.contains("403") || msg.contains("429") {
            "Limite do GitHub. Aguarde antes de consultar novamente."
        } else if msg.contains("404") {
            "Sem versão estável pública neste endereço."
        } else {
            "Falha de conexão ou resposta inválida. Verifique a rede e tente novamente."
        }
        .into());
    }
    String::from_utf8(o.stdout).map_err(err)
}
fn version(s: &str) -> Vec<u64> {
    s.trim_start_matches(|c: char| !c.is_ascii_digit())
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .next()
        .unwrap_or("")
        .split('.')
        .filter_map(|v| v.parse().ok())
        .collect()
}
fn compare(old: &str, new: &str) -> &'static str {
    let (a, b) = (version(old), version(new));
    if old.is_empty() || a.is_empty() || b.is_empty() {
        "revisar"
    } else if b > a {
        "atualizar"
    } else if b < a {
        "local"
    } else if old.trim_start_matches('v') == new.trim_start_matches('v') {
        "atual"
    } else {
        "revisar"
    }
}
fn family(id: &str) -> &'static str {
    match id {
        "sandbar" | "victory-bogdy" | "nvidia" | "foxhound" | "revictory" => "victory",
        "amd" | "cnf" | "community" | "minixs" | "vodka" | "vodka-rdna" => "larp",
        _ => "custom",
    }
}
fn required(name: &str) -> &'static str {
    match name {
        "ViceMenu"
        | "Kerosene LARP"
        | "Kerosene VIctory"
        | "ViceGarage"
        | "TAMED"
        | "Enhanced Triggers"
        | "Dynamic Weather and Seasons"
        | "Leonida Undead"
        | "Brutal Fistfights VI"
        | "GoreVI"
        | "Auto Drive"
        | "JasonPiss" => "ViceHook",
        "Any Pet Companion" | "MyRyde" | "ViceJobs" => "ViceHook,ViceMenu",
        "VImenu" | "VI-Emotes" | "Voice Navigation" | "Fire" | "NativeQuit" | "GTA VI RPC"
        | "GrooveAnywhere" | "GPS HUD" | "Agiis Euphoria" | "Real Garages VI" | "ViceHustling"
        | "Sorry Officer" | "ViceDealerships" | "VI DualSense Audio" => "VISE",
        "Brian Boatworks and Marina" => "VISE,ViceHook",
        _ => "",
    }
}
fn blocking(id: &str, name: &str) -> &'static str {
    match name {
        "Kerosene VIctory" if family(id) == "larp" => "Escolha Kerosene LARP para este runner.",
        "Kerosene LARP" if family(id) == "victory" => "Escolha Kerosene VIctory para este runner.",
        "Vice Patch" if !id.contains("vodka") => "Este patch requer VODKA.",
        "VISE" | "VImenu" if id == "shared" || id.starts_with("app.") => {
            "Selecione a pasta do executável do runner."
        }
        _ => "",
    }
}
fn download(a: &[&str]) -> Res {
    let [_, id, name, r, tag, file, url, hash] = a else {
        return Err("Pedido incompleto".into());
    };
    if !repo(r)
        || !url.to_ascii_lowercase().starts_with(&format!("https://github.com/{r}/releases/download/").to_ascii_lowercase())
        || url.contains("..")
        || url.contains(['\\', '?', '#', ' ', '\r', '\n'])
        || file.contains(['\\', '/', ':'])
        || !["zip", "asi", "lua", "luau", "dll"].contains(
            &file
                .rsplit('.')
                .next()
                .unwrap_or("")
                .to_lowercase()
                .as_str(),
        )
        || hash.len() != 64
        || !hash.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return Err(
            "Ativo sem SHA-256 ou endereço incompatível. Confira a página do autor.".into(),
        );
    }
    let tmp = format!("{}.part", token());
    fs::create_dir_all("Cache").map_err(err)?;
    let p = Path::new("Cache").join(&tmp);
    let result = curl(url, Some(&p)).and_then(|_| {
        let _lock = WRITES.lock().unwrap();
        bridge(&["commit", id, name, &tmp, file, tag, hash, r])
    });
    let _ = fs::remove_file(p);
    result
}
fn route(body: &str) -> Res {
    let a: Vec<_> = body.split('\n').collect();
    let get = |i| a.get(i).copied().unwrap_or("");
    let act = get(0);
    let id = get(1);
    let name = get(2);
    if body.contains(['\0', '\r']) || a.len() > 1024 {
        return Err("Entrada inválida".into());
    }
    match act {
        "launcher"|"wide"|"saves"|"transfer"=>local::platform(act,id,name),
        "runner-info"|"runner-build"|"runner-apply"=>local::runner_op(act,id,name),
        "site" if local::site_allowed(id)=>curl(id,None).map(|s|quote(&s)),
        "site-zip"=>local::site_zip(id,name,get(3)),
        "history" if repo(id)=>curl(&format!("https://api.github.com/repos/{id}/releases?per_page=8"),None),
        "commits" if repo(id)=>curl(&format!("https://api.github.com/repos/{id}/commits?per_page=8"),None),
        "restart"=>local::restart(),

        "app-install"=>local::install_app(id,name),
        "readme" if repo(id)=>curl(&format!("https://api.github.com/repos/{id}/readme"),None).map(|s|quote(&s)),
"liberty" if id.starts_with("https://libertycity.net/files/")&&id.ends_with(".html")&&!id.contains(['{','}','[',']'])=>curl(id,None).map(|s|quote(&s)),
"compile"=>local::compile(id,name),"ping" => Ok("true".into()),
        "offline" => fs::read_to_string("portwatch.json")
            .map(|s| s.trim_start_matches('\u{feff}').into())
            .map_err(err),
        "feed" => {
            let data = curl(FEED, None)?;
            if data.trim_start().starts_with('{')
                && data.contains("\"mods\"")
                && data.contains("\"listedAt\"")
            {
                let _lock = WRITES.lock().unwrap();
                fs::write("portwatch.tmp", &data).map_err(err)?;
                fs::rename("portwatch.tmp", "portwatch.json").map_err(err)?;
                Ok(data)
            } else {
                Err("Catálogo inválido".into())
            }
        }
        "release" if repo(id) => curl(
            &format!("https://api.github.com/repos/{id}/releases/latest"),
            None,
        ),
        "compare" => Ok(quote(compare(id, name))),
        "rules" => {
            let v = a
                .iter()
                .skip(2)
                .map(|k| {
                    format!(
                        "[{},{},{}]",
                        quote(k),
                        quote(required(k)),
                        quote(blocking(id, k))
                    )
                })
                .collect::<Vec<_>>();
            Ok(format!("[{}]", v.join(",")))
        }
        "download" => download(&a),
        "inventory" | "manage" | "list" | "folder" | "root" | "preview" | "enable" | "disable" | "external"
        | "import" | "remove" | "choose" => {
            if matches!(act, "enable" | "preview") && !blocking(id, name).is_empty() {
                return Err(blocking(id, name).into());
            }
            let _lock = WRITES.lock().unwrap();
            bridge(&a)
        }
        _ => Err("Operação desconhecida".into()),
    }
}
fn handle(
    mut stream: TcpStream,
    key: &str,
    addr: &str,
    alive: Arc<Mutex<Instant>>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(6)))?;
    let mut data = Vec::new();
    let mut buf = [0; 4096];
    let end = loop {
        let n = stream.read(&mut buf)?;
        if n == 0 || data.len() > 24576 {
            return Ok(());
        }
        data.extend_from_slice(&buf[..n]);
        if let Some(i) = data.windows(4).position(|x| x == b"\r\n\r\n") {
            break i + 4;
        }
    };
    let head = String::from_utf8_lossy(&data[..end]).to_lowercase();
    let header = |n: &str| {
        head.lines()
            .find_map(|s| s.strip_prefix(n))
            .unwrap_or("")
            .trim()
    };
    if header("host:") != addr {
        return Ok(());
    }
    let (mime, code, s) = if head.starts_with("get / http/") {
        ("text/html", "200 OK", UI.replace("__VERSION__",env!("CARGO_PKG_VERSION")))
    } else if head.starts_with("post /api http/")
        && header("origin:") == format!("http://{addr}")
        && header("x-atlas:") == key
    {
        let len = header("content-length:").parse::<usize>().unwrap_or(0);
        if len > 24000 {
            return Ok(());
        }
        while data.len() < end + len {
            let n = stream.read(&mut buf)?;
            if n == 0 {
                return Ok(());
            }
            data.extend_from_slice(&buf[..n]);
        }
        *alive.lock().unwrap() = Instant::now();
        let r = route(&String::from_utf8_lossy(&data[end..end + len]));
        match r {
            Ok(v) => ("application/json", "200 OK", v),
            Err(e) => ("application/json", "400 Bad Request", quote(&e)),
        }
    } else {
        return Ok(());
    };
    write!(stream,"HTTP/1.1 {code}\r\nContent-Type: {mime}; charset=utf-8\r\nCache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'; img-src data: https:; frame-ancestors 'none'; base-uri 'none'\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",s.len())?;
    stream.write_all(s.as_bytes())
}
fn main() -> std::io::Result<()> {
    let me = env::current_exe()?;
    let dir = me.parent().unwrap();
    env::set_current_dir(dir)?;
    if env::args().nth(1).as_deref() == Some("--diagnostic") {
        fs::write(
            "diagnostico.json",
            route("inventory").unwrap_or_else(|e| e),
        )?;
        return Ok(());
    }
    thread::spawn(||loop{local::monitor();thread::sleep(Duration::from_secs(3));});let server = TcpListener::bind("127.0.0.1:0")?;
    server.set_nonblocking(true)?;
    let addr = server.local_addr()?.to_string();
    let key = token();
    let url = format!("http://{addr}/#{key}");
    let alive = Arc::new(Mutex::new(Instant::now()));
    let browser = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    ]
    .into_iter()
    .find(|p| Path::new(p).exists())
    .ok_or(std::io::ErrorKind::NotFound)?;
    if env::args().nth(1).as_deref() == Some("--preview") {
        fs::write("preview-url.txt", &url)?;
    } else {
        Command::new(browser)
            .arg(format!("--app={url}"))
            .arg("--window-size=1290,850")
            .spawn()?;
    }
    while alive.lock().unwrap().elapsed() < Duration::from_secs(300) || Path::new("Sessoes").read_dir().is_ok_and(|mut it|it.any(|f|f.is_ok_and(|x|x.path().extension().is_some_and(|e|e=="wait")))) {
        if let Ok((s, _)) = server.accept() {
            let (k, ad, alive) = (key.clone(), addr.clone(), alive.clone());
            thread::spawn(move || {
                let _ = handle(s, &k, &ad, alive);
            });
        } else {
            thread::sleep(Duration::from_millis(35));
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semver() {
        assert_eq!(compare("v0.9.0", "v0.10.0"), "atualizar");
        assert_eq!(compare("p11.200", "p11.199"), "local");
        assert_eq!(compare("", "v1"), "revisar");
        assert_eq!(compare("v1.1", "1.1"), "atual");
    }
    #[test]
    fn repos() {
        assert!(!repo("../bad"));
        assert!(repo("0x000NULL/vicehook"));
        assert!(!repo("a/b?x"));
    }
    #[test]
    fn runners() {
        assert_ne!(blocking("vodka", "Kerosene VIctory"), "");
        assert_eq!(blocking("vodka-rdna", "Kerosene LARP"), "");
        assert_eq!(required("Any Pet Companion"), "ViceHook,ViceMenu");
    }
    #[test]
    fn invalid() {
        assert!(route("commit").is_err());
        assert!(route("release\nbad").is_err());
        assert!(route("download\nvodka\nA\na/b\nv1\nx.zip\nhttps://example.com\nnone").is_err());
    }
}


