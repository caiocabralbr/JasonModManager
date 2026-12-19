fn state(d: &Path, r: &Path) -> P {
    let mut h = 14695981039346656037u64;
    for b in r.to_string_lossy().to_uppercase().bytes() {
        h = (h ^ b as u64).wrapping_mul(1099511628211)
    }
    d.join(format!("estado/{h:x}.json"))
}
fn locked(d: &Path) -> bool {
    !children(&d.join("estado")).is_empty()
}
fn enable(d: &Path, r: &Path, map: &Map<String, P>) -> Res {
    let st = state(d, r);
    if st.exists() {
        return Err("Já habilitado".into());
    }
    let mut done = vec![];
    let result = (|| {
        for (k, f) in map {
            let p = safe(r, k)?;
            mkdir(p.parent().unwrap())?;
            let mut target = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&p)
                .map_err(|_| format!("Conflito ou acesso negado: {k}"))?;
            done.push(p);
            let mut src = fs::File::open(f).map_err(err)?;
            std::io::copy(&mut src, &mut target).map_err(err)?;
        }
        write(&st, &array(&map.keys().cloned().collect::<Vec<_>>()))?;
        Ok("true".into())
    })();
    if result.is_err() {
        for p in done {
            let _ = fs::remove_file(p);
        }
    }
    result
}
fn disable(d: &Path, r: &Path) -> Res {
    let st = state(d, r);
    let out = d.join("historico").join(token());
    let mut done = vec![];
    let result = (|| {
        for k in strings(&read(&st)) {
            let mut f = safe(r, &k)?;
            if !f.exists() && module(&k) {
                f = safe(r, &format!("{k}.atlas-off"))?;
            }
            if !f.exists() {
                continue;
            }
            let dest = safe(&out, &k)?;
            mkdir(dest.parent().unwrap())?;
            fs::copy(&f, &dest).map_err(err)?;
            fs::remove_file(&f).map_err(err)?;
            done.push((dest, f));
        }
        fs::remove_file(st).map_err(err)?;
        Ok("true".into())
    })();
    if result.is_err() {
        for (a, b) in done {
            let _ = fs::copy(a, b);
        }
    }
    result
}
fn open(p: &Path) -> Res {
    if !p.exists() {
        return Err("Caminho ausente".into());
    }
    if p.is_dir() {
        Command::new("explorer.exe").arg(p).spawn().map_err(err)?;
    } else {
        Command::new(p)
            .current_dir(p.parent().unwrap())
            .spawn()
            .map_err(err)?;
    }
    Ok("true".into())
}
pub fn run(a: &[&str]) -> Res {
    let g = |i| a.get(i).copied().unwrap_or("");
    let (act, n) = (g(0), g(2));
    let user = P::from(env::var("USERPROFILE").map_err(err)?);
    let local = user.join("AppData/Local");
    let app = local.join("AmericasLauncher");
    let cfg = fields(&read(app.join("config.json")));
    let quick = val(&cfg, "OneClickRunnerId");
    let launcher = launcher_dir(&cfg);
    let mut profiles = Map::new();
    for s in read(launcher.join("Data/runners.json"))
        .split("\"id\"")
        .skip(1)
    {
        let m = fields(&format!("\"id\"{s}"));
        let k = val(&m, "id");
        if k.is_empty() {
            continue;
        }
        let mut root = app.join("sources").join(k).join("target/release");
        if k == "nvidia" {
            root = P::from(val(&cfg, "NvidiaFolder"))
        }
        profiles.insert(k.to_owned(), (val(&m, "name").to_owned(), root));
    }
    for (id, name, key, dir) in [
        ("amd", "LARP AMD", "CnfAmdFolder", "CNF-Larp-AMD"),
        ("cnf", "CNF", "CnfFolder", "CNF-Larp"),
        (
            "community",
            "LARP Community",
            "CnfCommunityFolder",
            "CNF-Larp-Community",
        ),
        ("minixs", "MiniXS", "MiniXsFolder", "MiniXS"),
        ("foxhound", "FoxHound", "FoxHoundFolder", "FoxHound"),
        ("revictory", "ReVIctory", "ReVIctoryFolder", "ReVIctory"),
        ("shared", "LARP compartilhado", "", "larp"),
        (
            "vodka",
            "VODKA",
            "",
            "AmericasLauncher/sources/vodka/target/release",
        ),
        (
            "vodka-rdna",
            "VODKA RDNA",
            "",
            "AmericasLauncher/sources/vodka-rdna/target/release",
        ),
    ] {
        profiles.entry(id.into()).or_insert((
            name.into(),
            cfg.get(key)
                .map(P::from)
                .filter(|p| p.is_absolute())
                .unwrap_or(local.join(dir)),
        ));
    }
    for d in children(&user.join("AppData/Roaming")) {
        if file(&d).contains("vodka") && d.join("mods").exists() {
            profiles.insert(file(&d), (format!("{} • dados", file(&d)), d));
        }
    }
    for (k, (_, p)) in &mut profiles {
        let v = read(safe(Path::new("destinos"), k)?);
        if !v.is_empty() {
            *p = P::from(v)
        }
    }
    let id = if g(1) != "" {
        g(1)
    } else if profiles.contains_key(quick) {
        quick
    } else {
        "vodka"
    };
    let r = &profiles.get(id).ok_or("Runner ausente")?.1;
    let mods = if family(id) == "victory" && !safe(Path::new("destinos"), id)?.exists() {
        local.join(if id == "revictory" {
            "revictory"
        } else {
            "victory"
        })
    } else {
        r.clone()
    };
    let target = |m: &Obj| {
        if val(m, "Name") == "VISE" || required(val(m, "Name")).contains("VISE") {
            r.clone()
        } else {
            mods.clone()
        }
    };
    let all = catalog();
    let found = all.iter().find(|(_, m)| val(m, "Name") == n);
    let q = |p: &Path| quote(&p.to_string_lossy());

    if act == "root" {
        return open(r);
    }
    if act == "folder" {
        return open(
            &found
                .map(|x| x.0.clone())
                .unwrap_or(env::current_dir().map_err(err)?),
        );
    }
    if act == "choose" {
        let p = Path::new(g(3));
        if !p.is_absolute() || !p.is_dir() {
            return Err("Pasta inválida".into());
        }
        write(&safe(Path::new("destinos"), id)?, g(3))?;
        return Ok("true".into());
    }
    if matches!(act, "enable" | "disable" | "external" | "manage") {
        let out = sys("tasklist.exe").arg("/NH").output().map_err(err)?;
        if !out.status.success()
            || String::from_utf8_lossy(&out.stdout).lines().any(|s| {
                [
                    "vodka.exe",
                    "larp.exe",
                    "victory.exe",
                    "darner.exe",
                    "game_scarlett_master.exe",
                    "minixs.exe",
                    "foxhound.exe",
                ]
                .contains(
                    &s.split_whitespace()
                        .next()
                        .unwrap_or("")
                        .to_lowercase()
                        .as_str(),
                )
            })
        {
            return Err("Feche o jogo e o runner primeiro.".into());
        }
    }
    if matches!(act, "inventory" | "manage") {
        return inventory(&profiles, &all, &local, a);
    }
    if act == "list" || act == "external" {
        let mut owned = vec![];
        let mut items = vec![];
        for (d, m) in &all {
            let root = target(m);
            let st = state(d, &root);
            let mut complete = true;
            for k in strings(&read(&st)) {
                let f = safe(&root, &k)?;
                complete &= f.is_file();
                owned.push(safe(&root, &format!("{k}.atlas-off"))?);
                owned.push(f)
            }
            items.push(format!(r#"{{"mod":{},"root":{},"active":{},"complete":{},"manual":{},"present":{},"locked":{}}}"#,json(m),q(&root),st.exists(),complete,special(val(m,"Name")),d.join(val(m,"Package")).is_file(),locked(d)));
        }
        let mut ext = vec![];
        let mut roots = vec![r];
        if mods != *r {
            roots.push(&mods)
        }
        for root in roots {
            if !root.is_absolute() {
                continue;
            }
            let mut v = vec![];
            for sub in [
                "mods",
                "scripts",
                "plugins",
                "bin/plugins",
                "bin/scripts",
                "shvi/plugins",
                "bin/mods",
            ] {
                walk(&safe(root, sub)?, &mut v)
            }
            for k in [
                "vise_core.dll",
                "bin/vise_core.dll",
                "larp-hdr.addon64",
                "bin/bbc_mods.dll",
            ] {
                for suffix in ["", ".atlas-off"] {
                    let f = root.join(format!("{k}{suffix}"));
                    if f.exists() {
                        v.push(f)
                    }
                }
            }
            for f in v {
                if owned.contains(&f) {
                    continue;
                }
                let k = f
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('/', "\\");
                if !module(k.trim_end_matches(".atlas-off")) || k.contains(".disabled\\") {
                    continue;
                }
                if act == "external" && n == k && Path::new(g(3)) == root {
                    let dst = safe(
                        root,
                        &if k.ends_with(".atlas-off") {
                            k.trim_end_matches(".atlas-off").into()
                        } else {
                            format!("{k}.atlas-off")
                        },
                    )?;
                    if dst.exists() {
                        return Err("Conflito".into());
                    }
                    fs::rename(safe(root, &k)?, dst).map_err(err)?;
                    return Ok("true".into());
                }
                ext.push(format!(r#"{{"root":{},"path":{}}}"#, q(root), quote(&k)));
            }
        }
        if act == "external" {
            return Err("Arquivo ausente".into());
        }
        let ps = profiles
            .iter()
            .map(|(k, (name, p))| {
                format!(
                    r#"{{"Id":{},"Name":{},"Root":{},"ready":{}}}"#,
                    quote(k),
                    quote(name),
                    q(p),
                    p.is_dir()
                )
            })
            .collect::<Vec<_>>();
        let other = profiles
            .values()
            .filter(|(_, p)| p != r && p.join("mods/sixm.dll").exists())
            .map(|(_, p)| q(p))
            .collect::<Vec<_>>();
        return Ok(format!(
            r#"{{"items":[{}],"external":[{}],"other":[{}],"quick":{},"selected":{},"profiles":[{}],"mods":{},"baseDir":{}}}"#,
            items.join(","),
            ext.join(","),
            other.join(","),
            quote(quick),
            quote(id),
            ps.join(","),
            q(&mods),
            q(&env::current_dir().map_err(err)?)
        ));
    }
    if act == "commit" || act == "import" {
        let src = if act == "commit" {
            safe(Path::new("Cache"), g(3))?
        } else {
            P::from(g(3))
        };
        let mut fname = if act == "commit" {
            g(4).to_string()
        } else {
            file(&src)
        };
        if fname.contains(['\\', '/'])
            || !(module(&fname) || fname.to_lowercase().ends_with(".zip"))
        {
            return Err("Formato inválido".into());
        }
        let h = hash(&src)?;
        let repo = format!("https://github.com/{}", g(7));
        if act == "commit" && h != g(6).to_uppercase() {
            return Err("SHA-256 divergente".into());
        }
        let (d, mut m) = if let Some((d, m)) = found {
            if act == "commit" && !val(m,"Github").is_empty() && !val(m, "Github").trim_end_matches('/').trim_end_matches(".git").eq_ignore_ascii_case(&repo) {
                return Err("Desabilite nos destinos e verifique a origem.".into());
            }
            (d.clone(), m.clone())
        } else {
            let title = if n == "" {
                fname.rsplit_once('.').unwrap().0
            } else {
                n
            };
            if title.contains(['/', '\\']) {
                return Err("Nome inválido".into());
            }
            let d = safe(Path::new("Mods/10  Adicionados"), title)?;
            if d.exists() {
                return Err("Nome em uso".into());
            }
            let mut m = Obj::new();
            m.insert("Name".into(), title.into());
            m.insert("Description".into(), "Importado".into());
            m.insert("Category".into(), match title {"VISE"|"ViceHook"=>"11  Dependências","ViceMenu"=>"13  Menus","FasterMP"=>"12  Multijogador",_=>"10  Adicionados"}.into());
            if act=="import" && site_allowed(g(4)){m.insert("Source".into(),g(4).into());}
            if act == "commit" {
                m.insert("Github".into(), repo.clone());
            }
            (d, m)
        };
        if act=="commit"{m.insert("Github".into(),repo.clone());}
        mkdir(&d)?;
        if safe(&d, &fname)?.exists() {
            fname = format!("{}-{fname}", token())
        }
        let dest = safe(&d, &fname)?;
        fs::copy(src, &dest).map_err(err)?;
        if hash(&dest)? != h {
            return Err("Cópia inválida".into());
        }
        if m.contains_key("Package") {
            write(&d.join(format!("versoes/{}.json", token())), &json(&m))?
        }
        m.insert("Package".into(), fname);
        m.insert("Version".into(), g(5).into());
        m.insert("Sha256".into(), h);
        write(&d.join("github.json"), &json(&m))?;
        index()?;
        return Ok("true".into());
    }
    let (d, m) = found.ok_or("Mod ausente")?;
    if act == "remove" {
        if locked(d) {
            return Err("Desative antes".into());
        }
        let dest = P::from("Removidos").join(token());
        mkdir(&dest)?;
        fs::rename(d, dest.join(file(d))).map_err(err)?;
        index()?;
        return Ok("true".into());
    }
    if !r.is_dir() {
        return Err("Configure o runner".into());
    }
    let root = target(m);
    if act == "disable" {
        return disable(d, &root);
    }
    let (_t, map) = plan(d, m, id, &root)?;
    if act == "preview" {
        let files = map.keys().cloned().collect::<Vec<_>>();
        let conflicts = files
            .iter()
            .filter(|s| root.join(s).exists())
            .cloned()
            .collect::<Vec<_>>();
        return Ok(format!(
            r#"{{"target":{},"files":{},"conflicts":{}}}"#,
            q(&root),
            array(&files),
            array(&conflicts)
        ));
    }
    if act == "enable" && g(3) == val(m, "Sha256") && Path::new(g(4)) == root {
        return enable(d, &root, &map);
    }
    Err("Confira a prévia".into())
}
#[test]
fn packages() {
    let t = Temp(env::temp_dir().join(token()));
    let root = t.0.join("runner");
    let mut count = 0;
    for (d, m) in catalog() {
        let n = val(&m, "Name");
        if special(n) {
            continue;
        }
        let id = if n=="Fight Club VI" && val(&m,"Package").to_lowercase().contains("larp") {
            assert!(plan(&d,&m,"vodka",&root).is_err());
            "amd"
        } else {"vodka"};
        let (_tmp, map) = plan(&d, &m, id, &root).expect(n);
        let dir = t.0.join(n);
        enable(&dir, &root, &map).expect(n);
        assert!(map.keys().all(|k| root.join(k).exists()));
        disable(&dir, &root).expect(n);
        count += 1;
    }
    assert!(count >= 39);
}
include!("inventory.rs");

include!("update.rs");
