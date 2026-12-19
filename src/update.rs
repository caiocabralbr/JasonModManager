fn replace_package(
    d: &Path,
    root: &Path,
    map: &Map<String, P>,
    existing: &[String],
    managed: bool,
) -> Res {
    let st = state(d, root);
    let mut previous = Map::new();
    let mut off = false;
    let mut on = false;
    for k in existing {
        let base = k.trim_end_matches(".atlas-off");
        let live = safe(root, base)?;
        let paused = safe(root, &format!("{base}.atlas-off"))?;
        if live.exists() && paused.exists() {
            return Err(format!("Duplicado: {base}"));
        }
        if paused.is_file() {
            off = true;
            previous.insert(base.to_lowercase(), paused);
        } else if live.is_file() {
            on |= module(base);
            previous.insert(base.to_lowercase(), live);
        }
    }
    if off && on {
        return Err("Reative ou desabilite o grupo inteiro antes de atualizar.".into());
    }
    let mut next = map.clone();
    for (k, src) in &mut next {
        let key = k.to_lowercase();
        let live = safe(root, k)?;
        let paused = safe(root, &format!("{k}.atlas-off"))?;
        if (live.exists() || paused.exists()) && !previous.contains_key(&key) {
            return Err(format!("Conflito: {k}"));
        }
        if let Some(old) = previous.get(&key) {
            if key.ends_with(".ini") || key.ends_with(".toml") || key.ends_with(".cfg") {
                *src = old.clone()
            }
        }
    }
    let backup = d.join("historico").join(token());
    mkdir(&backup)?;
    let mut copies = vec![];
    for p in previous.values() {
        let dst = backup.join(p.strip_prefix(root).map_err(err)?);
        mkdir(dst.parent().unwrap())?;
        fs::copy(p, &dst).map_err(err)?;
        for src in next.values_mut() {
            if src == p {
                *src = dst.clone()
            }
        }
        copies.push((p.clone(), dst))
    }
    let manifest = if managed {
        Some(fs::read(&st).map_err(err)?)
    } else {
        None
    };
    let mut installed = vec![];
    let res = (|| {
        for (p, _) in &copies {
            fs::remove_file(p).map_err(err)?;
        }
        for (k, src) in &next {
            let p = safe(
                root,
                &if off && module(k) {
                    format!("{k}.atlas-off")
                } else {
                    k.clone()
                },
            )?;
            mkdir(p.parent().unwrap())?;
            let mut out = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&p)
                .map_err(err)?;
            installed.push(p);
            std::io::copy(&mut fs::File::open(src).map_err(err)?, &mut out).map_err(err)?;
        }
        if managed {
            write(&st, &array(&next.keys().cloned().collect::<Vec<_>>()))?;
        }
        Ok("true".into())
    })();
    if res.is_err() {
        for p in installed {
            let _ = fs::remove_file(p);
        }
        for (p, b) in copies {
            if !p.exists() {
                fs::copy(b, p).map_err(err)?;
            }
        }
        if let Some(s) = manifest {
            fs::write(st, s).map_err(err)?
        }
    }
    res
}
#[test]
fn update_one() {
    let tmp = Temp(env::temp_dir().join(token()));
    let r = tmp.0.join("runner");
    let d = tmp.0.join("mod");
    mkdir(&r).unwrap();
    let src = tmp.0.join("a");
    fs::write(&src, "old").unwrap();
    let map = Map::from([("mods\\a.dll".to_string(), src.clone())]);
    enable(&d, &r, &map).unwrap();
    let keys = strings(&read(state(&d, &r)));
    switch(&r, &keys, "pause").unwrap();
    fs::write(&src, "new").unwrap();
    replace_package(&d, &r, &map, &keys, true).unwrap();
    assert_eq!(read(r.join("mods/a.dll.atlas-off")), "new");
    assert!(!r.join("mods/a.dll").exists());
    let mut conflict = map.clone();
    conflict.insert("mods\\b.dll".into(), src);
    fs::write(r.join("mods/b.dll"), "keep").unwrap();
    assert!(replace_package(&d, &r, &conflict, &keys, true).is_err());
    assert_eq!(read(r.join("mods/b.dll")), "keep");
}
