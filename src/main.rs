mod adb;
mod model;
mod report;
mod localize;
mod wizard;
mod brief;
use localize::Lang;
use model::{Snapshot, MANUAL, MAX_FILE};
use std::collections::{BTreeMap,BTreeSet};
use std::fs::{File,OpenOptions};
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path,PathBuf};
use std::process::ExitCode;
use std::time::Duration;

const HELP: &str = r#"
╭──────────────────────────────────────────────────────────╮
│  ROM QA  /  Android firmware evidence           v0.2.0   │
╰──────────────────────────────────────────────────────────╯

  Record what Android reports. Verify hardware separately.
  Compare stock, GSI or custom ROM snapshots without changes.

  CAPTURE    romqa capture --serial ID --out FILE [--adb PATH]
                           [--timeout-ms 100..10000]
  INSPECT    romqa show FILE
  COMPARE    romqa compare BEFORE AFTER [--out REPORT.md] [--strict]
  ATTEST     romqa mark FILE --set CHECK=pass|fail|unknown|not-tested|not-applicable
                        [--set CHECK=STATUS ...] --out NEW_FILE
  WIZARD     romqa wizard FILE --out NEW_FILE [--lang ru|en] [--plain]
  BRIEF      romqa brief BEFORE AFTER [--lang ru|en] [--out REPORT.txt]
  DEMO       romqa demo [--dir EXISTING_DIRECTORY]
  HELP       romqa checks [--lang ru|en] | romqa --help [--lang ru|en]
             romqa --version

  Use 'adb devices' yourself to identify the explicit selector.
  The tool never flashes, reboots, roots, grants permissions or
  modifies device settings. It creates new files only.
  No device serial, raw ADB output or free-form notes in snapshots.
  Review build metadata before sharing; no hardware guarantee.

  Exit: 0 success | 2 input/operation error | 3 strict signal
        | 4 strict identity warning | 5 strict incomplete evidence
        | 6 wizard cancelled (no file written)
"#;
type R<T>=Result<T,String>;
fn read_snapshot(path:&Path)->R<Snapshot> {
    if !path.symlink_metadata().map_err(|_|"Cannot inspect snapshot")?.is_file() {return Err("Snapshot must be a regular non-symlink file".into());}
    let f=File::open(path).map_err(|_| "Cannot open snapshot")?;
    if !f.metadata().map_err(|_|"Cannot inspect snapshot")?.is_file() {return Err("Snapshot must be a regular file".into());}
    let mut data=Vec::new();
    f.take((MAX_FILE+1) as u64).read_to_end(&mut data).map_err(|_|"Cannot read snapshot")?;
    if data.len()>MAX_FILE {return Err("Snapshot exceeds size limit".into());}
    Snapshot::parse(std::str::from_utf8(&data).map_err(|_|"Snapshot is not UTF-8")?)
}
fn new_file(path:&Path, content:&str)->R<()> {
    let mut f=OpenOptions::new().write(true).create_new(true).open(path)
        .map_err(|_|"Cannot create new output (already exists or inaccessible)")?;
    f.write_all(content.as_bytes()).map_err(|_|"Output write failed; incomplete file may remain")?;
    f.sync_all().map_err(|_|"Output sync failed; incomplete file may remain")?;
    Ok(())
}
fn stdout(s:&str)->R<()> { io::stdout().lock().write_all(s.as_bytes()).map_err(|_|"Cannot write report".into()) }
fn display_report(markdown:&str)->R<()> {
    if !io::stdout().is_terminal() { return stdout(markdown); }
    let columns=std::env::var("COLUMNS").ok().and_then(|v|v.parse::<usize>().ok()).unwrap_or(100).clamp(60,160);
    let mut out=String::new();
    let mut widths=Vec::new();
    for line in markdown.lines() {
        if line.starts_with("| ") && line.ends_with(" |") {
            let cells:Vec<_>=line[2..line.len()-2].split(" | ").collect();
            if cells.iter().all(|c|*c=="---") {out.push_str(&format!("{}\n",widths.iter().map(|w|"-".repeat(*w)).collect::<Vec<_>>().join("-+-")));continue;}
            if widths.len()!=cells.len() {
                let avail=columns.saturating_sub((cells.len()-1)*3);
                widths=vec![avail/cells.len();cells.len()];
            }
            let entries:Vec<_>=cells.iter().zip(&widths).map(|(c,w)|{
                let c=c.replace("\\_","_").replace("\\*","*");
                let len=c.chars().count();
                let clipped=if len>*w {format!("{}…",c.chars().take(w-1).collect::<String>())} else {c};
                format!("{clipped:<width$}",width=*w)
            }).collect();
            out.push_str(&entries.join(" | "));out.push('\n');
        } else {
            if line.starts_with("## "){widths.clear();}
            out.push_str(&line.trim_start_matches('#').trim_start().replace("**",""));
            out.push('\n');
        }
    }
    out.push_str("Terminal preview may shorten values; redirect stdout or use compare --out for complete Markdown.\n");
    stdout(&out)
}
fn parse_options(args:&[String], allowed:&[&str])->R<BTreeMap<String,String>> {
    let mut m=BTreeMap::new();
    let mut i=0;
    while i<args.len() {
        let a=&args[i];
        if !allowed.contains(&a.as_str()) { return Err("Unexpected option; see --help".into()); }
        if a=="--strict" || a=="--plain" {
            if m.insert(a.clone(),String::new()).is_some() {return Err("Duplicate option".into());}
            i+=1;
        } else {
            let v=args.get(i+1).ok_or("Missing option value")?;
            if v.is_empty() || v.starts_with("--") {return Err("Missing option value".into());}
            if m.insert(a.clone(),v.clone()).is_some() {return Err("Duplicate option".into());}
            i+=2;
        }
    }
    Ok(m)
}
fn required<'a>(m:&'a BTreeMap<String,String>,k:&str)->R<&'a str> {
    m.get(k).map(String::as_str).ok_or_else(||format!("Missing required {k}"))
}
fn get_lang(m:&BTreeMap<String,String>)->R<Lang>{
    Lang::parse(m.get("--lang").map(String::as_str))
}
fn run(a:Vec<String>)->R<u8>{
    let cmd=a.first().map(String::as_str).unwrap_or("--help");
    let rest=a.get(1..).unwrap_or(&[]);
    match cmd {
        "--help"|"help"=>{
            let m=parse_options(rest,&["--lang"])?;
            stdout(get_lang(&m)?.text(HELP,localize::HELP_RU))?;
        }
        "--version" if rest.is_empty()=>stdout("ROM QA 0.2.0\n")?,
        "checks"=>{
            let m=parse_options(rest,&["--lang"])?;
            let lang=get_lang(&m)?;
            for (k,desc) in MANUAL {
                stdout(&format!("{k:18} {}\n", if lang==Lang::En {*desc}else{lang.check(k).1}))?;
            }
        }
        "wizard" if !rest.is_empty()=>{
            let m=parse_options(&rest[1..],&["--out","--lang","--plain"])?;
            let lang=get_lang(&m)?;
            let destination=Path::new(required(&m,"--out")?);
            if destination.symlink_metadata().is_ok(){return Err("Output already exists / Файл уже существует".into());}
            if !m.contains_key("--plain") && (!io::stdin().is_terminal() || !io::stdout().is_terminal()){
                return Err("Wizard requires a terminal; use --plain for explicit redirected input / Для мастера нужен терминал; перенаправление только с --plain".into());
            }
            let mut s=read_snapshot(Path::new(&rest[0]))?;
            let saved=wizard::run(&mut s,lang,&mut io::stdin().lock(),&mut io::stdout().lock())?;
            if !saved {
                stdout(lang.text("\nCancelled; no file written.\n","\nОтменено; файл не создан.\n"))?;
                return Ok(6);
            }
            new_file(destination,&s.serialize())?;
            stdout(lang.text("\nSaved new snapshot. Original unchanged.\n","\nНовый снимок сохранён. Исходный не изменён.\n"))?;
        }
        "brief" if rest.len()>=2=>{
            let m=parse_options(&rest[2..],&["--out","--lang"])?;
            let lang=get_lang(&m)?;
            let result=brief::render(&read_snapshot(Path::new(&rest[0]))?,&read_snapshot(Path::new(&rest[1]))?,lang);
            if let Some(path)=m.get("--out"){
                new_file(Path::new(path),&result)?;
                stdout(lang.text("Review brief saved.\n","Краткие факты сохранены.\n"))?;
            }else{stdout(&result)?;}
        }
        "capture"=>{
            let m=parse_options(rest,&["--serial","--out","--adb","--timeout-ms"])?;
            let serial=required(&m,"--serial")?;
            if !adb::valid_serial(serial) {return Err("Invalid explicit device selector".into());}
            let out=Path::new(required(&m,"--out")?);
            // Preflight only; create_new still enforces no overwrite in a race.
            if out.symlink_metadata().is_ok() {return Err("Output already exists".into());}
            let adb=m.get("--adb").map(PathBuf::from).unwrap_or_else(||PathBuf::from("adb"));
            let millis=m.get("--timeout-ms").map(|v|v.parse::<u64>()).transpose().map_err(|_|"Invalid timeout")?.unwrap_or(3000);
            if !(100..=10000).contains(&millis){return Err("Timeout must be 100..10000 ms".into());}
            let s=adb::collect(&adb,serial,Duration::from_millis(millis))?;
            new_file(out,&s.serialize())?;
            let pc=model::PROPS.iter().filter(|(n,_)|s.get("prop",n).starts_with("ok:")).count();
            let fc=model::FEATURES.iter().filter(|(n,_)|!s.get("feature",n).starts_with("unknown:")).count();
            stdout(&format!("Snapshot saved. Observed properties {pc}/{}; resolved feature evidence {fc}/{}; manual tests NOT TESTED.\n",model::PROPS.len(),model::FEATURES.len()))?;
        }
        "show" if rest.len()==1=>display_report(&report::show(&read_snapshot(Path::new(&rest[0]))?))?,
        "compare" if rest.len()>=2=>{
            let m=parse_options(&rest[2..],&["--out","--strict"])?;
            let c=report::compare(&read_snapshot(Path::new(&rest[0]))?,&read_snapshot(Path::new(&rest[1]))?);
            if let Some(p)=m.get("--out"){new_file(Path::new(p),&c.text)?;stdout("Comparison report saved.\n")?;}else{display_report(&c.text)?;}
            if m.contains_key("--strict"){return Ok(c.strict_exit());}
        }
        "mark" if !rest.is_empty()=>{
            let mut s=read_snapshot(Path::new(&rest[0]))?;
            let mut dest=None;
            let mut seen=BTreeSet::new();
            for pair in rest[1..].chunks(2){
                if pair.len()!=2 || pair[1].starts_with("--"){return Err("Missing option value".into());}
                match pair[0].as_str(){
                    "--out" if dest.is_none()=>dest=Some(&pair[1]),
                    "--set"=>{
                        let (k,v)=pair[1].split_once('=').ok_or("Use --set CHECK=STATUS")?;
                        if !seen.insert(k){return Err("Duplicate manual check".into());}
                        s.set("manual",k,v)?;
                    }
                    _=>return Err("Unexpected or duplicate mark option".into()),
                }
            }
            if seen.is_empty(){return Err("Specify at least one --set".into());}
            new_file(Path::new(dest.ok_or("Missing required --out")?),&s.serialize())?;
            stdout("Manual attestation saved to a new snapshot; original unchanged.\n")?;
        }
        "demo"=>{
            let m=parse_options(rest,&["--dir"])?;
            let (a,b)=model::demo_pair();
            if let Some(dir)=m.get("--dir"){
                let d=Path::new(dir);
                if !d.is_dir(){return Err("Demo directory must exist".into());}
                let p=[d.join("before.rqa"),d.join("after.rqa"),d.join("comparison.md")];
                if p.iter().any(|x|x.symlink_metadata().is_ok()){return Err("Demo output already exists".into());}
                for (path,content) in p.iter().zip([a.serialize(),b.serialize(),report::compare(&a,&b).text]) {new_file(path,&content)?;}
                stdout("Synthetic demo snapshots and comparison created. No Android device used.\n")?;
            }else{display_report(&report::compare(&a,&b).text)?;}
        }
        _=>return Err("Invalid command or arguments; see --help".into()),
    }
    Ok(0)
}
fn main()->ExitCode{
    // Do not display untrusted argument strings or raw ADB stderr.
    match std::env::args_os().skip(1).map(|a|a.into_string()).collect::<Result<Vec<_>,_>>() {
        Ok(a)=>match run(a){Ok(n)=>ExitCode::from(n),Err(e)=>{eprintln!("ROM QA: {e}");ExitCode::from(2)}},
        Err(_)=>{eprintln!("ROM QA: arguments must be valid UTF-8");ExitCode::from(2)}
    }
}
