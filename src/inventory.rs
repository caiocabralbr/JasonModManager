fn label(k: &str) -> String {
    let b = k.rsplit('\\').next().unwrap().to_lowercase();
    match b.as_str() {
        "sixm_host.dll" | "sixm.dll" => "FasterMP",
        "vicehook.dll" | "vicelua.asi" | "viceluau.asi" => "ViceHook",
        "vicemenu.asi" => "ViceMenu",
        "vise_core.dll" => "VISE",
        "vise-menu.asi" => "VISE Menu",
        "worldsmith.dll" => "WorldSmith",
        "variableweather.dll" => "Variable Weather",
        "achievements.dll" => "Achievements",
        "dxgi.dll" | "menyoodx12.dll" => "Menyoo DX12",
        "vimenu.asi" => "VImenu",
        "palmline.dll" | "palmline_core.dll" => "Palmline",
        "kerosene.asi" => "Kerosene",
        "gorevi.asi" => "GoreVI",
        "nativequit.asi" => "NativeQuit",
        "gpsarrows.asi" => "GPS HUD",
        "vicepatch.dll" => "Vice Patch",
        "sorryofficer.luau" => "Sorry Officer",
        "agiis_euphoria.luau" => "Agiis Euphoria",
        "fight_club.dll" => "Fight Club VI",
        "real_garages.luau" => "Real Garages VI",
        "zombiemode.asi" => "Leonida Undead",
        "dynamicweatherseasons.asi" => "Dynamic Weather and Seasons",
        "vi_rpc.asi" => "GTA VI RPC",
        "forcesaber.asi" => "Grand Theft Star Wars 6",
        _ => return k.to_owned(),
    }
    .into()
}
fn switch(root: &Path, keys: &[String], op: &str) -> Res {
    let mut moves = vec![];
    for key in keys {
        let base = key
            .trim_end_matches(".atlas-off")
            .trim_end_matches(".atlas-removed");
        let next = match op {
            "pause" => format!("{base}.atlas-off"),
            "resume" => base.into(),
            "archive" => format!("{base}.atlas-removed"),
            "restore" => format!("{base}.atlas-off"),
            _ => return Err("Ação inválida".into()),
        };
        if next == *key {
            continue;
        }
        let src = safe(root, key)?;
        let dst = safe(root, &next)?;
        if !src.is_file() || dst.exists() || moves.iter().any(|(_, d)| d == &dst) {
            return Err(format!("Conflito em {key}"));
        }
        moves.push((src, dst));
    }
    for (i, (src, dst)) in moves.iter().enumerate() {
        if let Err(e) = fs::rename(src, dst) {
            for (a, b) in moves[..i].iter().rev() {
                let _ = fs::rename(b, a);
            }
            return Err(err(e));
        }
    }
    Ok("true".into())
}
fn inventory(
    profiles: &Map<String, (String, P)>,
    all: &[(P, Obj)],
    local: &Path,
    a: &[&str],
) -> Res {
    let mut roots: Map<P, Vec<String>> = Map::new();
    for (id, (_, r)) in profiles {
        if !r.is_absolute() || !r.is_dir() {
            continue;
        }
        roots.entry(r.clone()).or_default().push(id.clone());
        if family(id) == "victory" && !safe(Path::new("destinos"), id)?.exists() {
            let v = local.join(if id == "revictory" {
                "revictory"
            } else {
                "victory"
            });
            if v.is_dir() {
                roots.entry(v).or_default().push(id.clone())
            }
        }
    }
    let mut rows = vec![];
    for (root, ids) in roots {
        let mut own = Map::new();
        let mut groups: Map<(String, bool, bool), Vec<String>> = Map::new();
        for (d, m) in all {
            let st = state(d, &root);
            if !st.exists() {
                continue;
            }
            let n = val(m, "Name").to_owned();
            let keys = groups.entry((n.clone(), true, false)).or_default();
            for k in strings(&read(st)) {
                if !module(&k) {
                    continue;
                }
                let k = k.replace('/', "\\");
                own.insert(k.to_lowercase(), n.clone());
                for suffix in ["", ".atlas-off"] {
                    let key = format!("{k}{suffix}");
                    if safe(&root, &key)?.is_file() {
                        keys.push(key)
                    }
                }
            }
        }
        let mut paths = vec![];
        for sub in [
            "mods",
            "plugins",
            "scripts",
            "bin/plugins",
            "bin/scripts",
            "bin/mods",
            "shvi/plugins",
            "bin/shvi/plugins",
        ] {
            if let Ok(dir) = safe(&root, sub) {
                walk(&dir, &mut paths)
            }
        }
        for base in [
            "vise_core.dll",
            "bin/vise_core.dll",
            "larp-hdr.addon64",
            "bin/bbc_mods.dll",
            "dxgi.dll",
        ] {
            if base == "dxgi.dll" && !root.join("menyooStuff/.menyoo_dxgi_installed").exists() {
                continue;
            }
            for suffix in ["", ".atlas-off", ".atlas-removed"] {
                let f = root.join(format!("{base}{suffix}"));
                if f.is_file() {
                    paths.push(f)
                }
            }
        }
        for f in paths {
            let key = f
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('/', "\\");
            let k = key
                .trim_end_matches(".atlas-off")
                .trim_end_matches(".atlas-removed");
            if !module(k)
                || own.contains_key(&k.to_lowercase())
                || k.contains(".disabled\\")
                || k.contains("\\lib\\")
                || k.contains("\\examples\\")
            {
                continue;
            }
            let mut name = label(k);
            if k.contains('\\') && k.ends_with("dxgi.dll") {
                name = k.to_owned()
            }
            groups
                .entry((name, false, key.ends_with(".atlas-removed")))
                .or_default()
                .push(key);
        }
        for ((name, managed, archived), mut files) in groups {
            files.sort();
            let off = files.iter().filter(|k| k.ends_with(".atlas-off")).count();
            let status = if archived {
                "Arquivado"
            } else if files.is_empty() || name == "FasterMP" && files.len() != 2 {
                "Incompleto"
            } else if off == files.len() {
                "Desativado"
            } else if off > 0 {
                "Parcial"
            } else {
                "Presente"
            };
            let sig = format!(
                "{}|{}|{}|{}|{}",
                root.display(),
                name,
                managed,
                archived,
                files.join("|")
            );
            if a[0] == "manage" && a.get(2) == Some(&sig.as_str()) {
                let op = a.get(3).copied().unwrap_or("");
                if op == "session" && !archived && ids.iter().any(|x| x == a[1]) {
                    return single_session(&root, &files, a[1]);
                }
                if op == "resume" || op == "archive" {
                    for p in children(Path::new("Sessoes")) {
                        let s = read(&p);
                        if s.lines().next() == root.to_str()
                            && s.lines().skip(2).any(|k| files.iter().any(|f| k == f))
                        {
                            let _ = fs::remove_file(&p);
                            let _ = fs::remove_file(p.with_extension("started"));
                        }
                    }
                }
                if op == "update" && !archived {
                    let id = a[1];
                    if !ids.iter().any(|v| v == id) {
                        return Err("Runner incorreto".into());
                    }
                    let (d, m) = all
                        .iter()
                        .find(|(_, m)| val(m, "Name") == name)
                        .ok_or("Importe primeiro o pacote na biblioteca")?;
                    if a.get(4).copied() != Some(val(m, "Sha256")) {
                        return Err("Pacote alterado. Confira a versão.".into());
                    }
                    if !blocking(id, &name).is_empty() {
                        return Err(blocking(id, &name).into());
                    }
                    let (_t, map) = plan(d, m, id, &root)?;
                    if managed {
                        return replace_package(
                            d,
                            &root,
                            &map,
                            &strings(&read(state(d, &root))),
                            true,
                        );
                    }
                    let mut matched = Map::new();
                    for key in &files {
                        let k = key.trim_end_matches(".atlas-off");
                        let f = map
                            .iter()
                            .find(|(rel, _)| rel.eq_ignore_ascii_case(k))
                            .ok_or(format!(
                                "O pacote não corresponde a {k}. Use o instalador do autor."
                            ))?;
                        matched.insert(k.to_owned(), f.1.clone());
                    }
                    if matched.len() != map.len() {
                        return Err("Este pacote contém outros arquivos. Use o instalador do autor para atualizar a instalação externa completa.".into());
                    }
                    return replace_package(d, &root, &matched, &files, false);
                }
                if op == "manual" && !managed && !archived && files.len() == 1 {
                    let path = P::from(a.get(4).copied().unwrap_or(""));
                    let base = files[0].trim_end_matches(".atlas-off");
                    if !path.is_absolute()
                        || !path.is_file()
                        || !file(&path).eq_ignore_ascii_case(&file(Path::new(base)))
                    {
                        return Err("Selecione o mesmo nome e extensão do módulo original.".into());
                    }
                    return replace_package(
                        Path::new("Removidos"),
                        &root,
                        &Map::from([(base.to_owned(), path)]),
                        &files,
                        false,
                    );
                }
                if op == "show" {
                    return open(&root);
                }
                if managed && op == "archive" {
                    let d = &all.iter().find(|(_, m)| val(m, "Name") == name).unwrap().0;
                    return disable(d, &root);
                }
                if archived != (op == "restore") {
                    return Err("Ação incompatível".into());
                }
                return switch(&root, &files, op);
            }
            rows.push(format!(r#"{{"name":{},"ids":{},"root":{},"managed":{},"archived":{},"status":{},"files":{},"sig":{}}}"#,quote(&name),array(&ids),quote(&root.to_string_lossy()),managed,archived,quote(status),array(&files),quote(&sig)));
        }
    }
    if a[0] == "manage" {
        return Err("Instalação mudou. Atualize a lista.".into());
    }
    Ok(format!("[{}]", rows.join(",")))
}
#[test]
fn roundtrip() {
    let t = Temp(env::temp_dir().join(token()));
    let r = &t.0;
    mkdir(&r.join("mods")).unwrap();
    let keys = vec!["mods\\sixm.dll".to_string(), "mods\\sixm_host.dll".into()];
    for k in &keys {
        fs::write(r.join(k), "teste").unwrap();
    }
    let p = Map::from([("vodka".into(), ("V".into(), r.clone()))]);
    let scan = || inventory(&p, &[], r, &["inventory"]).unwrap();
    assert!(scan().contains("FasterMP"));
    switch(r, &keys, "pause").unwrap();
    assert!(scan().contains("Desativado"));
    switch(
        r,
        &keys
            .iter()
            .map(|k| format!("{k}.atlas-off"))
            .collect::<Vec<_>>(),
        "archive",
    )
    .unwrap();
    assert!(scan().contains("Arquivado"));
    switch(
        r,
        &keys
            .iter()
            .map(|k| format!("{k}.atlas-removed"))
            .collect::<Vec<_>>(),
        "restore",
    )
    .unwrap();
    switch(
        r,
        &keys
            .iter()
            .map(|k| format!("{k}.atlas-off"))
            .collect::<Vec<_>>(),
        "resume",
    )
    .unwrap();
    assert!(keys.iter().all(|k| r.join(k).is_file()))
}
