fn app_root()->P{P::from(env::var_os("USERPROFILE").unwrap()).join("AppData/Local/AmericasLauncher")}
fn launcher_dir(cfg:&Obj)->P{
 let game=P::from(val(cfg,"GameFolder"));
 [P::from(read("launcher-dir.txt").trim()),game.clone(),game.parent().unwrap_or(Path::new("")).to_owned(),app_root()]
 .into_iter().find(|d|d.is_absolute()&&d.join("AmericasLauncher.exe").is_file()).unwrap_or_default()
}
pub(super) fn platform(op:&str,id:&str,arg:&str)->Res{
 let _lock=WRITES.lock().map_err(err)?;
 let mut v=arg.to_owned();
 if op=="launcher"{
 let p=if arg.is_empty(){launcher_dir(&fields(&read(app_root().join("config.json")))).join("AmericasLauncher.exe")}else{P::from(arg)};
 if !p.is_absolute()||!p.is_file()||!file(&p).eq_ignore_ascii_case("AmericasLauncher.exe"){return Err("Localize AmericasLauncher.exe".into())}
 v=p.display().to_string();
 if !arg.is_empty(){fs::write("launcher-dir.txt",p.parent().unwrap().to_string_lossy().as_bytes()).map_err(err)?;}
 }
 let o=sys("WindowsPowerShell/v1.0/powershell.exe").env("JMM_ACTION",op).env("JMM_ID",id).env("JMM_VALUE",v)
 .args(["-NoProfile","-NonInteractive","-Command",include_str!("platform.ps1")]).output().map_err(err)?;
 if !o.status.success(){return Err(String::from_utf8_lossy(&o.stderr).lines().next().unwrap_or("Falha no Windows").into())}
 Ok(String::from_utf8_lossy(&o.stdout).trim_start_matches('\u{feff}').trim().into())
}
pub(super) fn site_allowed(url:&str)->bool{
 let Some((host,_))=url.strip_prefix("https://").and_then(|x|x.split_once('/')) else{return false};
 url.len()<4096&&!url.chars().any(|x|x.is_control()||x.is_whitespace()||"\\{}[]#".contains(x))
 && matches!(host,"libertycity.net"|"www.libertycity.net"|"vicemods.net"|"vicemods6.com"|"gtavimods.org"|"portwatch-vi.xyz")
}
pub(super) fn site_zip(id:&str,n:&str,url:&str)->Res{
 if !site_allowed(url)||n.trim().is_empty(){return Err("Confira a origem do arquivo".into())}
 let tmp=Temp(env::temp_dir().join(token()));mkdir(&tmp.0)?;
 let p=tmp.0.join("pacote.zip");
 curl(url,Some(&p))?;
 let mut magic=[0;4];
 fs::File::open(&p).map_err(err)?.read_exact(&mut magic).map_err(err)?;
 if &magic!=b"PK\x03\x04"{return Err("O site não enviou um ZIP. Abra a página e importe o arquivo.".into())}
 let _lock=WRITES.lock().map_err(err)?;
 if catalog().iter().any(|(_,m)|val(m,"Name").eq_ignore_ascii_case(n)){return Err("Nome em uso. Abra o mod na biblioteca para atualizar.".into())}
 run(&["import",id,n,&p.to_string_lossy(),url])
}
pub(super) fn runner_op(op:&str,id:&str,sha:&str)->Res{
 let (repo,pkg,exe)=match id{"vodka"=>("skuza-oss/vodka","larp","vodka.exe"),"vodka-rdna"=>("VGLALALA/vodka-rdna","larp","vodka.exe"),"sandbar"=>("SandBar-developer/VIctory-SandBar","victory","victory.exe"),_=>return Err("Runner desconhecido".into())};
 let root=app_root().join("sources").join(id);
 let dest=safe(&root,&format!("target/release/{exe}"))?;
 let stage=safe(&root,&format!("target/release/{exe}.jmm"))?;
 let stamp=safe(&root,&format!("target/release/{exe}.revision"))?;
 let version=safe(&root,&format!("target/release/{exe}.installed"))?;
 if op=="runner-info"{
 let local=Command::new("git").creation_flags(HIDDEN).arg("-C").arg(&root).args(["rev-parse","HEAD"]).output().ok().filter(|o|o.status.success()).map(|o|String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_default();
 return Ok(format!(r#"{{"path":{},"exists":{},"local":{},"installed":{},"pending":{}}}"#,quote(&dest.display().to_string()),dest.is_file(),quote(&local),quote(&read(version)),quote(&read(stamp))))}
 if sha.len()!=40||!sha.bytes().all(|b|b.is_ascii_hexdigit())||!dest.is_file(){return Err("Instale o runner pelo Americas Launcher primeiro.".into())}
 if op=="runner-build"{
 let tmp=Temp(env::temp_dir().join(token()));mkdir(&tmp.0)?;
 let src=tmp.0.join("src");
 let exec=|cmd:&str,args:&[&str],dir:&Path|->Res{
 let o=Command::new(cmd).current_dir(dir).args(args).env("GIT_TERMINAL_PROMPT","0").env("CARGO_TARGET_DIR",tmp.0.join("build")).env("RUSTFLAGS",if pkg=="larp"{"-C target-cpu=x86-64-v3"}else{""}).creation_flags(HIDDEN).output().map_err(err)?;
 if !o.status.success(){let msg=String::from_utf8_lossy(&o.stderr);return Err(format!("{cmd}: {}",msg.chars().rev().take(900).collect::<String>().chars().rev().collect::<String>()))}Ok(String::from_utf8_lossy(&o.stdout).trim().into())};
 exec("git",&["clone","--depth","1",&format!("https://github.com/{repo}.git"),"src"],&tmp.0)?;
 if exec("git",&["rev-parse","HEAD"],&src)?!=sha{return Err("Revisão mudou. Consulte novamente.".into())}
 exec("cargo",&["build","--release","--locked","-p",pkg],&src)?;
 let _lock=WRITES.lock().map_err(err)?;
 let built=tmp.0.join("build/release").join(exe);
 let tmpfile=dest.with_extension(token());fs::copy(&built,&tmpfile).map_err(err)?;
 if hash(&built)?!=hash(&tmpfile)?{return Err("Falha de cópia".into())}
 fs::rename(tmpfile,&stage).map_err(err)?;
 fs::write(stamp,format!("{sha} {}",hash(&stage)?)).map_err(err)?;
 return Ok("true".into())}
 let _lock=WRITES.lock().map_err(err)?;
 let o=sys("tasklist.exe").args(["/NH","/FO","CSV"]).output().map_err(err)?;
 if !o.status.success()||String::from_utf8_lossy(&o.stdout).to_lowercase().contains(exe){return Err("Feche o jogo antes de continuar".into())}
 if read(&stamp)!=format!("{sha} {}",hash(&stage)?){return Err("Compile novamente".into())}
 let backup=dest.with_extension(format!("{}.bak",token()));
 fs::rename(&dest,&backup).map_err(err)?;
 if let Err(e)=fs::rename(stage,&dest){fs::rename(&backup,&dest).map_err(err)?;return Err(err(e))}
 fs::write(version,sha).map_err(err)?;let _=fs::remove_file(stamp);Ok(quote(&backup.display().to_string()))
}
#[test]fn origins(){
 assert!(site_allowed("https://vicemods.net/mods"));
 assert!(!site_allowed("https://vicemods.net@localhost/x"));
 assert!(runner_op("runner-build","../bad","").is_err())
}
#[test] fn platform_smoke(){
 let t=Temp(env::temp_dir().join(token()));
 let base=t.0.join("AppData/Local/larp/data/7952987A/saves/0009000000000001/00000000-0000-0000-0000-00007952987a/SARC0015~f3ad35e1a05a7da0/v1");
 mkdir(&base).unwrap();
 mkdir(&t.0.join("AppData/Roaming")).unwrap();
 fs::write(base.join("0"),b"ASAVa").unwrap();fs::write(base.join("1"),[0u8;296]).unwrap();fs::write(base.join("manifest"),"test").unwrap();
 let o=sys("WindowsPowerShell/v1.0/powershell.exe").env("JMM_ACTION","saves").env("USERPROFILE",&t.0)
 .args(["-NoProfile","-NonInteractive","-Command",include_str!("platform.ps1")]).output().unwrap();
 assert!(o.status.success(),"{}",String::from_utf8_lossy(&o.stderr));
 let data=String::from_utf8_lossy(&o.stdout);
 assert!(data.trim().starts_with('{')&&data.contains("SARC0015"),"{data}")
}
