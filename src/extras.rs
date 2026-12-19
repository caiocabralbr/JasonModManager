fn watch(p: &Path) {
    let lines = read(p);
    let mut it = lines.lines();
    let Some(root) = it.next() else { return };
    let Some(id) = it.next() else { return };
    let keys = it.map(String::from).collect::<Vec<_>>();
    let exe = match id {
        "vodka" | "vodka-rdna" => "vodka.exe",
        "amd" | "community" | "cnf" | "shared" => "larp.exe",
        "minixs" => "minixs.exe",
        "nvidia" => "darner.exe",
        "foxhound" => "foxhound.exe",
        "revictory" => "revictory.exe",
        _ => "victory.exe",
    };
    let Ok(out) = sys("tasklist.exe").arg("/NH").output() else {
        return;
    };
    if !out.status.success() {
        return;
    }
    let running = String::from_utf8_lossy(&out.stdout).lines().any(|s| {
        s.split_whitespace()
            .next()
            .unwrap_or("")
            .eq_ignore_ascii_case(exe)
    });
    let flag = p.with_extension("started");
    if running {
        let _ = fs::write(flag, "1");
        return;
    }
    if !flag.exists() {
        return;
    }
    let root = Path::new(root);
    if keys
        .iter()
        .all(|k| safe(root, k).is_ok_and(|p| p.is_file()))
        && switch(root, &keys, "resume").is_err()
    {
        return;
    }
    if keys.iter().any(|k| safe(root, k).is_ok_and(|p| p.exists())) {
        return;
    }
    let _ = fs::remove_file(p);
    let _ = fs::remove_file(flag);
}
pub fn monitor() {
    for p in children(Path::new("Sessoes")) {
        if p.extension().is_some_and(|e| e == "wait") {
            let _guard = WRITES.lock().unwrap();
            watch(&p)
        }
    }
}
fn single_session(root: &Path, files: &[String], id: &str) -> Res {
    if files.is_empty() || files.iter().any(|k| k.ends_with(".atlas-off")) {
        return Err("Ative o grupo inteiro antes.".into());
    }
    if !matches!(
        id,
        "vodka"
            | "vodka-rdna"
            | "amd"
            | "community"
            | "cnf"
            | "minixs"
            | "nvidia"
            | "foxhound"
            | "revictory"
            | "sandbar"
            | "victory-bogdy"
    ) {
        return Err("Selecione um runner com executável conhecido.".into());
    }
    let p = P::from("Sessoes").join(format!("{}.wait", token()));
    let text = format!(
        "{}\n{}\n{}",
        root.display(),
        id,
        files
            .iter()
            .map(|s| format!("{s}.atlas-off"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    write(&p, &text)?;
    if let Err(e) = switch(root, files, "pause") {
        let _ = fs::remove_file(p);
        return Err(e);
    }
    Ok("true".into())
}
pub fn compile(r: &str, tag: &str) -> Res {
    if !repo(r)
        || tag.is_empty()
        || tag.starts_with('-')
        || tag.contains("..")
        || !tag
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b".-_".contains(&c))
    {
        return Err("Repositório ou tag inválida".into());
    }
    let dir = env::current_dir()
        .map_err(err)?
        .join("Compilados")
        .join(token());
    mkdir(&dir)?;
    let run = |tool: &str, args: &[&str]| -> Res {
        let output = Command::new(tool)
            .creation_flags(HIDDEN)
            .args(args)
            .current_dir(&dir)
            .output()
            .map_err(|_| format!("Instale {tool} e confira o PATH."))?;
        let log = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        fs::write(dir.join(format!("{tool}-{}.log", token())), log).map_err(err)?;
        if !output.status.success() {
            return Err(format!(
                "Falha em {tool}. Consulte os logs em {}",
                dir.display()
            ));
        }
        Ok("true".into())
    };
    let url=format!("https://github.com/{r}.git");
    let mut args=vec!["clone","--depth","1"];
    if tag!="HEAD" {args.extend(["--branch", tag]);}
    args.extend(["--",&url,"src"]);
    run("git",&args)?;
    let out = if dir.join("src/Cargo.toml").exists() {
        run(
            "cargo",
            &[
                "build",
                "--release",
                "--locked",
                "--manifest-path",
                "src/Cargo.toml",
                "--target-dir",
                "build",
            ],
        )?;
        dir.join("build/release")
    } else if dir.join("src/CMakeLists.txt").exists() {
        run("cmake", &["-S", "src", "-B", "build", "-A", "x64"])?;
        run("cmake", &["--build", "build", "--config", "Release"])?;
        dir.join("build")
    } else {
        return Err(format!(
            "Fonte em {}. Requer o processo de compilação do autor.",
            dir.display()
        ));
    };
    let mut files = vec![];
    walk(&out, &mut files);
    let files = files
        .iter()
        .filter(|p| module(&file(p)) && !p.to_string_lossy().contains("\\deps\\"))
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<String>>();
    if files.is_empty() {
        return Err(format!("Sem módulo compatível. Confira {}", out.display()));
    }
    Ok(array(&files))
}
