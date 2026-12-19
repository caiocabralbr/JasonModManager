use super::*;
use std::{collections::BTreeMap as Map, os::windows::fs::MetadataExt, path::PathBuf as P};
type Obj = Map<String, String>;
fn json(m: &Obj) -> String {
    format!(
        "{{{}}}",
        m.iter()
            .map(|(k, v)| format!("{}:{}", quote(k), quote(v)))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn array(v: &[String]) -> String {
    format!(
        "[{}]",
        v.iter().map(|x| quote(x)).collect::<Vec<_>>().join(",")
    )
}
fn read(p: impl AsRef<Path>) -> String {
    fs::read_to_string(p).unwrap_or_default()
}
fn strings(s: &str) -> Vec<String> {
    let mut it = s.chars();
    let mut v = vec![];
    while let Some(c) = it.next() {
        if c != '"' {
            continue;
        }
        let mut w = String::new();
        while let Some(c) = it.next() {
            match c {
                '"' => break,
                '\\' => match it.next() {
                    Some('u') => {
                        let hex = it.by_ref().take(4).collect::<String>();
                        w.push(
                            u32::from_str_radix(&hex, 16)
                                .ok()
                                .and_then(char::from_u32)
                                .unwrap_or('�'),
                        )
                    }
                    Some('n') => w.push('\n'),
                    Some('r') => w.push('\r'),
                    Some('t') => w.push('\t'),
                    Some(x) => w.push(x),
                    _ => break,
                },
                _ => w.push(c),
            }
        }
        v.push(w)
    }
    v
}
fn fields(s: &str) -> Obj {
    let mut m = Obj::new();
    for k in [
        "Name",
        "Category",
        "Github",
        "Source",
        "Description",
        "Package",
        "Sha256",
        "Version",
        "OneClickRunnerId","GameFolder",
        "CnfAmdFolder",
        "CnfFolder",
        "CnfCommunityFolder",
        "NvidiaFolder",
        "MiniXsFolder",
        "FoxHoundFolder",
        "ReVIctoryFolder",
        "id",
        "name",
    ] {
        if let Some((_, t)) = s.split_once(&quote(k)) {
            if let Some(t) = t.trim_start().strip_prefix(':') {
                if t.trim_start().starts_with('"') {
                    if let Some(x) = strings(t).first() {
                        m.insert(k.into(), x.clone());
                    }
                }
            }
        }
    }
    m
}
fn val<'a>(m: &'a Obj, k: &str) -> &'a str {
    m.get(k).map(String::as_str).unwrap_or("")
}
fn safe(root: &Path, k: &str) -> Result<P, String> {
    if k.is_empty()
        || k.split(['\\', '/']).any(|x| {
            x.is_empty()
                || x.ends_with(['.', ' '])
                || x.contains([':', '*', '?', '"', '<', '>', '|'])
                || x.chars().any(char::is_control)
        })
    {
        return Err("Caminho inválido".into());
    }
    let p = root.join(k);
    for a in p.ancestors() {
        if fs::symlink_metadata(a).is_ok_and(|m| m.file_attributes() & 1024 != 0) {
            return Err("Link não permitido".into());
        }
    }
    Ok(p)
}
fn file(p: &Path) -> String {
    p.file_name().unwrap_or_default().to_string_lossy().into()
}
fn children(p: &Path) -> Vec<P> {
    fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|x| fs::symlink_metadata(x).is_ok_and(|m| m.file_attributes() & 1024 == 0))
        .collect()
}
fn walk(p: &Path, v: &mut Vec<P>) {
    for f in children(p) {
        if f.is_dir() {
            walk(&f, v)
        } else {
            v.push(f)
        }
    }
}
fn mkdir(p: &Path) -> Result<(), String> {
    fs::create_dir_all(p).map_err(err)
}
fn write(p: &Path, s: &str) -> Result<(), String> {
    mkdir(p.parent().unwrap())?;
    let tmp = p.with_extension(token());
    fs::write(&tmp, s).map_err(err)?;
    fs::rename(tmp, p).map_err(err)
}
fn sys(cmd: &str) -> Command {
    let mut c = Command::new(
        P::from(env::var("SystemRoot").unwrap())
            .join("System32")
            .join(cmd),
    );
    c.creation_flags(HIDDEN);
    c
}
fn hash(p: &Path) -> Res {
    let out = sys("certutil.exe")
        .arg("-hashfile")
        .arg(p)
        .arg("SHA256")
        .output()
        .map_err(err)?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|s| s.replace(' ', ""))
        .find(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(|s| s.to_uppercase())
        .ok_or("Falha no SHA-256".into())
}
fn catalog() -> Vec<(P, Obj)> {
    let mut all = vec![];
    for c in children(Path::new("Mods")) {
        for d in children(&c) {
            let m = fields(&read(d.join("github.json")));
            if m.contains_key("Name") {
                all.push((d, m))
            }
        }
    }
    all
}
fn index() -> Result<(), String> {
    let all = catalog();
    for c in children(Path::new("Mods"))
        .into_iter()
        .filter(|c| c.is_dir())
        .chain([P::from(".")])
    {
        let rows = all
            .iter()
            .filter(|(d, _)| c == Path::new(".") || d.parent() == Some(c.as_path()))
            .map(|(_, m)| json(m))
            .collect::<Vec<_>>();
        write(&c.join("github.json"), &format!("[{}]", rows.join(",")))?
    }
    Ok(())
}
fn special(n: &str) -> bool {
    matches!(
        n,
        "VISF" | "vise-skate" | "HDR Larp" | "DeadVice" | "Grand Theft Star Wars 6"
    )
}
fn module(s: &str) -> bool {
    [".dll", ".asi", ".lua", ".luau", ".addon64"]
        .iter()
        .any(|x| s.to_lowercase().ends_with(x))
}
fn layout(n: &str, s: &str, larp: bool) -> Option<String> {
    let tail = || s.split_once('\\').map(|x| x.1);
    let mods = |v: &str| Some(format!("mods\\{v}"));
    if [
        ".exe", ".ps1", ".bat", ".cmd", ".lnk", ".msi", ".com", ".vbs", ".reg", ".url", ".scr",
    ]
    .iter()
    .any(|x| s.to_lowercase().ends_with(x))
    {
        return None;
    }
    match n {
        "VISE" => {
            let t = tail()?;
            return (matches!(
                t,
                "vise.ini" | "vise_core.dll" | "xinput1_4.dll" | "vise-bundle.json"
            ) || t.starts_with("plugins\\")
                || t.starts_with("scripts\\")
                || t.starts_with("profiles\\"))
            .then(|| t.into());
        }
        "ViceHook" => {
            return matches!(
                s,
                r"bin\ViceHook.dll" | r"bin\ViceLua.asi" | r"bin\ViceLuau.asi"
            )
            .then(|| s.replacen("bin", "mods", 1))
        }
        "ViceMenu" => return (s == r"bin\ViceMenu.asi").then(|| r"mods\ViceMenu.asi".into()),
        "FasterMP" => {
            return if matches!(s, "sixm.dll" | "sixm_host.dll") {
                mods(s)
            } else {
                None
            }
        }
        "Menyoo DX12" => {
            return match tail()? {
                "dxgi.dll" => mods("MenyooDX12.dll"),
                t if t.starts_with("menyooStuff\\") => mods(t),
                _ => None,
            }
        }
        "Palmline" => {
            return if s.ends_with(".dll") {
                mods(tail()?)
            } else {
                None
            }
        }
        "Kerosene LARP" | "Kerosene VIctory" => {
            return s.starts_with("mods\\Kerosene").then(|| s.into())
        }
        "Fight Club VI" => return if larp { Some(s.into()) } else { mods(s) },
        "GoreVI" if s.contains("BrutalFistfights") => return None,
        "Leonida Undead" if s.ends_with("ViceHook.dll") => return None,
        "Homestead" if s.starts_with("Homestead\\") => return mods(s),
        "Brian Boatworks and Marina"
            if s.starts_with("NativeUIVI-probe\\") || s == "vise-vfs.ini" =>
        {
            return Some(s.into())
        }
        _ => (),
    }
    let s = match n {
        "MyRyde" | "Voice Navigation" | "ViceDealerships" | "DEXTER" | "Leonida Undead" => tail()?,
        "ViceHustling" => tail()?.strip_prefix("bin\\")?,
        _ => s,
    };
    if n == "ViceJobs" || s.starts_with("TAMED\\") {
        return mods(s);
    }
    if ["mods\\", "plugins\\", "scripts\\"]
        .iter()
        .any(|p| s.starts_with(p))
    {
        return Some(s.into());
    }
    if s.contains('\\') {
        return None;
    }
    if s.ends_with(".luau") {
        return Some(format!("scripts\\{s}"));
    }
    if s.ends_with(".lua") {
        return mods(&format!("scripts\\{s}"));
    }
    if module(s) || s.ends_with(".ini") || s.ends_with(".json") || s.ends_with(".toml") {
        return if matches!(n, "VImenu" | "NativeQuit" | "GrooveAnywhere" | "GTA VI RPC") {
            Some(format!("plugins\\{s}"))
        } else {
            mods(s)
        };
    }
    None
}
struct Temp(P);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn extract(f: &Path, d: &Path) -> Result<(), String> {
    mkdir(d)?;
    let list = sys("tar.exe").arg("-tf").arg(f).output().map_err(err)?;
    if !list.status.success() {
        return Err("ZIP inválido".into());
    }
    for s in String::from_utf8_lossy(&list.stdout).lines() {
        safe(d, s.trim_end_matches(['/', '\\']))?;
    }
    let o = sys("tar.exe")
        .arg("-xf")
        .arg(f)
        .arg("-C")
        .arg(d)
        .output()
        .map_err(err)?;
    if !o.status.success() {
        return Err("Falha ao extrair ZIP".into());
    }
    Ok(())
}
fn plan(d: &Path, m: &Obj, id: &str, root: &Path) -> Result<(Temp, Map<String, P>), String> {
    let n = val(m, "Name");
    if special(n) {
        return Err("Use o guia do autor".into());
    }
    let pkg = safe(d, val(m, "Package"))?;
    if hash(&pkg)? != val(m, "Sha256").to_uppercase() {
        return Err("Pacote alterado".into());
    }
    let t = Temp(env::temp_dir().join(format!("Atlas-{}", token())));
    let mut dir = t.0.join("files");
    mkdir(&dir)?;
    let larp = matches!(id, "amd" | "cnf" | "community" | "minixs");
    if file(&pkg).to_lowercase().ends_with(".zip") {
        extract(&pkg, &dir)?
    } else {
        fs::copy(&pkg, dir.join(file(&pkg))).map_err(err)?;
    }
    let mut v = vec![];
    walk(&dir, &mut v);
    if n == "Fight Club VI" && dir.join("bin/mods/fight_club.dll").is_file() {
        if !larp { return Err("Este pacote do Fight Club é para LARP. Baixe a variante Vodka.".into()); }
        v.retain(|p| p.starts_with(dir.join("bin")));
    } else if n == "Fight Club VI" && !dir.join("fight_club.dll").is_file() {
        let zip = v
            .iter()
            .find(|f| {
                f.to_string_lossy()
                    .contains(if larp { "\\Larp\\" } else { "\\Vodka\\" })
                    && file(f).ends_with(".zip")
            })
            .ok_or("Variante ausente")?;
        dir = t.0.join("inner");
        extract(zip, &dir)?;
        v.clear();
        walk(&dir, &mut v)
    }
    let mut map = Map::new();
    let mut size = 0;
    for f in v {
        let rel = f.strip_prefix(&dir).unwrap().to_string_lossy();
        if let Some(mut k) = layout(n, &rel, larp) {
            if larp
                && root.join("bin").is_dir()
                && !k.starts_with("mods\\")
                && !k.starts_with("bin\\")
            {
                k = format!("bin\\{k}")
            }
            safe(root, &k)?;
            size += f.metadata().map_err(err)?.len();
            if size > 536870912 || map.insert(k, f).is_some() {
                return Err("Pacote inválido ou grande demais".into());
            }
        }
    }
    if !map.keys().any(|k| module(k)) || n == "FasterMP" && map.len() != 2 {
        return Err("Estrutura não reconhecida".into());
    }
    Ok((t, map))
}

include!("actions.rs");
include!("extras.rs");
include!("app.rs");

include!("tools.rs");
