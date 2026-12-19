fn stable(tag: &str) -> Option<[u32; 3]> {
    let v = tag
        .strip_prefix('v')?
        .split('.')
        .map(|x| {
            let n = x.parse::<u32>().ok()?;
            (n.to_string() == x).then_some(n)
        })
        .collect::<Option<Vec<_>>>()?;
    v.try_into().ok()
}
pub(super) fn install_app(tag: &str, digest: &str) -> Res {
    let current = stable(concat!("v", env!("CARGO_PKG_VERSION"))).unwrap();
    if stable(tag).is_none_or(|v| v <= current)
        || digest.len() != 64
        || !digest.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("Versão ou SHA-256 inválido".into());
    }
    let _lock = WRITES.lock().map_err(err)?;
    let me = env::current_exe().map_err(err)?;
    let tmp = Temp(me.with_file_name(format!("jmm-{}", token())));
    fs::create_dir(&tmp.0).map_err(err)?;
    let candidate = tmp.0.join("JasonModManager.exe");
    curl(&format!("https://github.com/caiocabralbr/JasonModManager/releases/download/{tag}/JasonModManager.exe"),Some(&candidate))?;
    if hash(&candidate)? != digest.to_uppercase()
        || !fs::read(&candidate).map_err(err)?.starts_with(b"MZ")
    {
        return Err("Arquivo inválido. A versão instalada foi mantida.".into());
    }
    let backup = me.with_extension(format!("{}.{}.bak", env!("CARGO_PKG_VERSION"), token()));
    fs::rename(&me, &backup).map_err(err)?;
    if let Err(e) = fs::rename(&candidate, &me) {
        fs::rename(&backup, &me).map_err(|_| format!("Restaure {}", backup.display()))?;
        return Err(err(e));
    }
    UPDATED.store(true,std::sync::atomic::Ordering::Release);
    Ok(quote(&backup.display().to_string()))
}
#[test]
fn app_versions() {
    assert!(stable("v2.10.0") > stable("v2.9.9"));
    for s in ["v2.3", "v3.0.0-beta", "v4.0.0/other", "v03.0.0"] {
        assert!(stable(s).is_none())
    }
    assert!(install_app("v1.0.0", &"1".repeat(64)).is_err());
    assert!(install_app("v99.0.0", "bad").is_err());
}

static UPDATED:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
pub(super) fn restart()->Res{if !UPDATED.swap(false,std::sync::atomic::Ordering::AcqRel){return Err("Sem atualização pendente".into())} Command::new(env::current_exe().map_err(err)?).spawn().map_err(err)?; Ok("true".into())}
