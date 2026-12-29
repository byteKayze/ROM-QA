use crate::model::{Snapshot, PROPS, FEATURES, safe_value};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

const OUT_LIMIT: usize = 64 * 1024;
const ERR_LIMIT: usize = 8 * 1024;
type Probe = Result<String, &'static str>;

pub fn valid_serial(s: &str) -> bool {
    !s.is_empty() && s.len() <= 128 && !s.starts_with('-') &&
    s.bytes().all(|c| c.is_ascii_alphanumeric() || b".-_:[]".contains(&c))
}
fn drain<R: Read>(mut pipe: R, max: usize) -> Result<Vec<u8>, &'static str> {
    let mut data = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = pipe.read(&mut chunk).map_err(|_| "io-error")?;
        if n == 0 { return Ok(data); }
        if data.len()+n > max { return Err("too-large"); }
        data.extend_from_slice(&chunk[..n]);
    }
}
fn run(adb: &Path, serial: &str, args: &[&str], timeout: Duration) -> Probe {
    if !valid_serial(serial) { return Err("invalid"); }
    let deadline = Instant::now()+timeout;
    let mut c = Command::new(adb).arg("-s").arg(serial).args(args)
        .env_remove("ANDROID_SERIAL").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|_| "adb-error")?;
    let (tx,rx) = mpsc::channel();
    let out = c.stdout.take().ok_or("io-error")?;
    let err = c.stderr.take().ok_or("io-error")?;
    let o = tx.clone();
    thread::spawn(move || { let _ = o.send((true,drain(out,OUT_LIMIT))); });
    thread::spawn(move || { let _ = tx.send((false,drain(err,ERR_LIMIT))); });
    let outcome = (|| {
        let mut stdout = None;
        let mut stderr_received = false;
        let mut exit = None;
        loop {
            while let Ok((is_out, result)) = rx.try_recv() {
                let data = result?;
                if is_out { stdout = Some(data); } else { stderr_received = true; }
            }
            if exit.is_none() { exit = c.try_wait().map_err(|_| "io-error")?; }
            if let Some(status) = exit {
                if !status.success() { return Err("adb-error"); }
                if stderr_received {
                    if let Some(data) = stdout.take() { return String::from_utf8(data).map_err(|_| "invalid"); }
                }
            }
            let now = Instant::now();
            if now >= deadline { return Err("timeout"); }
            thread::sleep((deadline-now).min(Duration::from_millis(5)));
        }
    })();
    if outcome.is_err() { let _=c.kill(); let _=c.wait(); }
    outcome
}
fn trimmed_output(raw: &str) -> &str { raw.trim_end_matches(['\r','\n']) }
fn prop_value(raw: Probe, serial: &str) -> String {
    match raw {
        Err(r) => format!("unknown:{r}"),
        Ok(raw) => {
            let t = trimmed_output(&raw);
            if t.is_empty() { "unknown:empty".into() }
            else if !safe_value(t) { "unknown:invalid".into() }
            else if t.to_ascii_lowercase().contains(&serial.to_ascii_lowercase()) { "unknown:redacted".into() }
            else { format!("ok:{t}") }
        }
    }
}
fn feature_values(raw: Probe) -> Vec<String> {
    let raw = match raw { Ok(r) => r, Err(e) => return FEATURES.iter().map(|_| format!("unknown:{e}")).collect() };
    let mut present = std::collections::BTreeSet::new();
    let mut valid = 0;
    for line in raw.lines() {
        let Some(f) = line.strip_prefix("feature:") else {
            return FEATURES.iter().map(|_| "unknown:invalid".to_owned()).collect();
        };
        let (name,version) = match f.split_once('=') { Some((n,v)) => (n,Some(v)), None => (f,None) };
        let version_ok = if name=="reqGlEsVersion" {
            version.is_some_and(|v| v.strip_prefix("0x").is_some_and(|h| !h.is_empty() && h.len()<=8 && h.bytes().all(|c|c.is_ascii_hexdigit())))
        } else {
            version.is_none_or(|v| !v.is_empty() && v.bytes().all(|c|c.is_ascii_digit()) && v.parse::<u32>().is_ok_and(|n| n>0 && n<=i32::MAX as u32))
        };
        let good = !name.is_empty() && name.len()<=256 && name.bytes().all(|c| c.is_ascii_alphanumeric()|| b"._".contains(&c)) && version_ok;
        if !good || !present.insert(name) { return FEATURES.iter().map(|_| "unknown:invalid".into()).collect(); }
        valid+=1;
    }
    if valid==0 { return FEATURES.iter().map(|_| "unknown:empty".into()).collect(); }
    FEATURES.iter().map(|(_,n)| if present.contains(n) {"present".into()} else {"absent".into()}).collect()
}
pub fn collect(adb: &Path, serial: &str, timeout: Duration) -> Result<Snapshot,String> {
    if !valid_serial(serial) { return Err("Invalid explicit device selector".into()); }
    let state = || run(adb,serial,&["get-state"],timeout);
    if !state().is_ok_and(|s| trimmed_output(&s)=="device") {
        return Err("Selected ADB transport unavailable, offline or unauthorized; no snapshot written".into());
    }
    let mut s = Snapshot::new("adb");
    for (name,prop) in PROPS {
        let v = prop_value(run(adb,serial,&["shell","getprop",prop],timeout), serial);
        s.set("prop",name,&v)?;
    }
    let features = feature_values(run(adb,serial,&["shell","pm","list","features"],timeout));
    for ((name,_), value) in FEATURES.iter().zip(features) { s.set("feature",name,&value)?; }
    // Detect ordinary reboot/build/identity changes across the sequential probes.
    for name in ["vendor-device","vendor-model","build-id","boot-completed"] {
        let prop=PROPS.iter().find(|(n,_)|*n==name).expect("fixed probe").1;
        let v=prop_value(run(adb,serial,&["shell","getprop",prop],timeout), serial);
        if v!=s.get("prop",name) {return Err("Device evidence changed during capture; retry after stabilization. No snapshot written".into());}
    }
    if !state().is_ok_and(|s| trimmed_output(&s)=="device") {
        return Err("Selected ADB transport was lost; no snapshot written".into());
    }
    Ok(s)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn selectors() { assert!(valid_serial("emulator-5554")); assert!(valid_serial("[::1]:5555")); assert!(!valid_serial("-d")); assert!(!valid_serial("x;id")); assert!(!valid_serial("x y")); }
    #[test] fn prop_crlf() { assert_eq!(prop_value(Ok("Demo Phone\r\n".into()),"ABC"),"ok:Demo Phone"); }
    #[test] fn prop_redaction() { assert_eq!(prop_value(Ok("fooabcbar\n".into()),"ABC"),"unknown:redacted"); }
    #[test] fn prop_injection() { assert_eq!(prop_value(Ok("hello\nworld".into()),"ABC"),"unknown:invalid"); }
    #[test] fn prop_empty() { assert_eq!(prop_value(Ok("\r\n".into()),"ABC"),"unknown:empty"); }
    #[test] fn feature_list() { let f=feature_values(Ok("feature:android.hardware.camera.any\r\nfeature:reqGlEsVersion=0x30000\r\n".into())); assert_eq!(f[0],"present"); assert_eq!(f[1],"absent"); }
    #[test] fn feature_bad() { assert!(feature_values(Ok("error: nope".into())).iter().all(|v|v=="unknown:invalid")); }
    #[test] fn feature_duplicate() { assert!(feature_values(Ok("feature:foo\nfeature:foo\n".into())).iter().all(|v|v=="unknown:invalid")); }
    #[test] fn feature_bad_version() {
        for x in ["feature:android.hardware.camera.any=xxx","feature:android.hardware.camera.any=dead","feature:android.hardware.camera.any=0","feature:reqGlEsVersion=123"] {
            assert!(feature_values(Ok(x.into())).iter().all(|v|v=="unknown:invalid"));
        }
        assert_eq!(feature_values(Ok("feature:android.hardware.camera.any=1".into()))[0],"present");
    }
    #[test] fn feature_empty() { assert!(feature_values(Ok(String::new())).iter().all(|v|v=="unknown:empty")); }
    #[test] fn stream_cap() { assert_eq!(drain(&b"1234"[..],3),Err("too-large")); }
}
