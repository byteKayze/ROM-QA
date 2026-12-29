use std::collections::BTreeMap;

pub const MAX_FILE: usize = 64 * 1024;
pub const PROPS: &[(&str, &str)] = &[
    ("vendor-device", "ro.product.vendor.device"),
    ("vendor-model", "ro.product.vendor.model"),
    ("vendor-manufacturer", "ro.product.vendor.manufacturer"),
    ("system-device", "ro.product.device"),
    ("system-model", "ro.product.model"),
    ("android-release", "ro.build.version.release"),
    ("sdk", "ro.build.version.sdk"),
    ("security-patch", "ro.build.version.security_patch"),
    ("build-id", "ro.build.id"),
    ("build-incremental", "ro.build.version.incremental"),
    ("vendor-sdk", "ro.vendor.build.version.sdk"),
    ("vendor-patch", "ro.vendor.build.security_patch"),
    ("abi", "ro.product.cpu.abilist"),
    ("vndk", "ro.vndk.version"),
    ("treble", "ro.treble.enabled"),
    ("boot-completed", "sys.boot_completed"),
];
pub const FEATURES: &[(&str, &str)] = &[
    ("camera", "android.hardware.camera.any"),
    ("front-camera", "android.hardware.camera.front"),
    ("microphone", "android.hardware.microphone"),
    ("wifi", "android.hardware.wifi"),
    ("bluetooth", "android.hardware.bluetooth"),
    ("telephony", "android.hardware.telephony"),
    ("gps", "android.hardware.location.gps"),
    ("fingerprint", "android.hardware.fingerprint"),
    ("nfc", "android.hardware.nfc"),
    ("accelerometer", "android.hardware.sensor.accelerometer"),
    ("gyroscope", "android.hardware.sensor.gyroscope"),
    ("proximity", "android.hardware.sensor.proximity"),
    ("usb-host", "android.hardware.usb.host"),
    ("vulkan", "android.hardware.vulkan.level"),
];
pub const MANUAL: &[(&str, &str)] = &[
    ("boot-reboot", "Reboot; unlock screen; verify stable home screen"),
    ("touch-display", "Check touch edges, rotation, brightness and display"),
    ("wifi", "Join a known network; load a page"),
    ("bluetooth", "Pair known accessory; verify playback/data"),
    ("mobile-data", "With permission, test mobile data"),
    ("calls-sms", "With consent, test calls and messaging"),
    ("camera-photo", "Take and inspect front/rear test photos"),
    ("camera-video", "Record and play a short test video"),
    ("microphone", "Record test speech; verify playback"),
    ("speaker", "Play a known local sound; check the speaker"),
    ("headphones", "Check wired or USB audio if applicable"),
    ("fingerprint", "Enroll/unlock if available and authorized"),
    ("gps", "Check outdoor location fix with permission"),
    ("nfc", "Read a known non-sensitive tag"),
    ("sensors", "Check rotation, proximity and other relevant sensors"),
    ("charging", "Verify charging and battery reporting"),
    ("usb", "Verify intended USB function"),
    ("vibration", "Check haptic feedback"),
];
pub const REASONS: &[&str] = &["not-collected", "timeout", "adb-error", "too-large", "invalid", "empty", "redacted", "io-error"];
pub const MANUAL_STATUS: &[&str] = &["pass", "fail", "unknown", "not-tested", "not-applicable"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub source: String,
    pub fields: BTreeMap<String, String>,
}
pub fn key(ns: &str, name: &str) -> String { format!("{ns}/{name}") }
pub fn keys() -> Vec<String> {
    PROPS.iter().map(|(n,_)| key("prop", n))
        .chain(FEATURES.iter().map(|(n,_)| key("feature", n)))
        .chain(MANUAL.iter().map(|(n,_)| key("manual", n))).collect()
}
pub fn safe_value(v: &str) -> bool {
    !v.is_empty() && v.len() <= 128 && !v.starts_with(' ') && !v.ends_with(' ') &&
    v.bytes().all(|c| c.is_ascii_alphanumeric() || b" ._+:/,-()".contains(&c)) &&
    v.bytes().any(|c| c.is_ascii_alphanumeric())
}
fn unknown(v: &str) -> bool { v.strip_prefix("unknown:").is_some_and(|x| REASONS.contains(&x)) }
pub fn valid_field(k: &str, v: &str) -> bool {
    if let Some(n) = k.strip_prefix("prop/") {
        PROPS.iter().any(|(x,_)| *x == n) && (unknown(v) || v.strip_prefix("ok:").is_some_and(safe_value))
    } else if let Some(n) = k.strip_prefix("feature/") {
        FEATURES.iter().any(|(x,_)| *x == n) && (unknown(v) || v == "present" || v == "absent")
    } else if let Some(n) = k.strip_prefix("manual/") {
        MANUAL.iter().any(|(x,_)| *x == n) && MANUAL_STATUS.contains(&v)
    } else { false }
}
impl Snapshot {
    pub fn new(source: &str) -> Self {
        Self {
            source: source.into(),
            fields: keys().into_iter().map(|k| {
                let v = if k.starts_with("manual/") { "not-tested" } else { "unknown:not-collected" };
                (k, v.into())
            }).collect(),
        }
    }
    pub fn get(&self, ns: &str, name: &str) -> &str {
        self.fields.get(&key(ns, name)).map(String::as_str).expect("fixed schema")
    }
    pub fn set(&mut self, ns: &str, name: &str, val: &str) -> Result<(), String> {
        let k = key(ns, name);
        if !valid_field(&k, val) { return Err("Invalid field or value".into()); }
        self.fields.insert(k, val.into());
        Ok(())
    }
    pub fn serialize(&self) -> String {
        let mut s = format!("ROMQA\t1\nsource\t{}\n", self.source);
        for k in keys() { s.push_str(&format!("{k}\t{}\n", self.fields[&k])); }
        s
    }
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.len() > MAX_FILE { return Err("Snapshot exceeds size limit".into()); }
        let mut lines = raw.lines();
        if lines.next() != Some("ROMQA\t1") { return Err("Unsupported snapshot schema".into()); }
        let source = lines.next().and_then(|s| s.strip_prefix("source\t")).ok_or("Missing source")?;
        if !["adb", "synthetic"].contains(&source) { return Err("Invalid source".into()); }
        let mut fields = BTreeMap::new();
        for line in lines {
            let (k,v) = line.split_once('\t').ok_or("Malformed row")?;
            if !valid_field(k, v) { return Err("Unknown field or invalid value".into()); }
            if fields.insert(k.to_owned(), v.to_owned()).is_some() { return Err("Duplicate field".into()); }
        }
        if fields.len() != keys().len() { return Err("Incomplete snapshot".into()); }
        Ok(Self { source: source.to_owned(), fields })
    }
}
pub fn demo_pair() -> (Snapshot, Snapshot) {
    let mut a = Snapshot::new("synthetic");
    let mut b = Snapshot::new("synthetic");
    for s in [&mut a, &mut b] {
        for (k,v) in [("vendor-device","demo-board"),("vendor-model","Demo Phone"),
            ("vendor-manufacturer","Example"),("abi","arm64-v8a,armeabi-v7a"),
            ("vendor-sdk","34"),("vendor-patch","2025-01-05"),("treble","true"),("boot-completed","1")] {
            s.set("prop", k, &format!("ok:{v}")).unwrap();
        }
        for (k,_) in FEATURES { s.set("feature", k, "present").unwrap(); }
    }
    for (s, r, sdk, id) in [(&mut a,"14","34","DEMO.001"),(&mut b,"15","35","GSI.002")] {
        for (k,v) in [("android-release",r),("sdk",sdk),("build-id",id)] {
            s.set("prop", k, &format!("ok:{v}")).unwrap();
        }
    }
    a.set("prop","system-device","ok:demo-board").unwrap();
    b.set("prop","system-device","ok:generic-arm64").unwrap();
    b.set("feature","nfc","absent").unwrap();
    b.set("feature","gps","unknown:timeout").unwrap();
    for k in ["wifi","camera-photo","speaker","vibration"] { a.set("manual",k,"pass").unwrap(); }
    b.set("manual","wifi","pass").unwrap();
    b.set("manual","vibration","fail").unwrap();
    (a,b)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn roundtrip() { for s in [demo_pair().0, demo_pair().1] { assert_eq!(Snapshot::parse(&s.serialize()).unwrap(), s); } }
    #[test] fn incomplete() { assert!(Snapshot::parse("ROMQA\t1\nsource\tadb\n").is_err()); }
    #[test] fn schema() { assert!(Snapshot::parse(&demo_pair().0.serialize().replace("ROMQA\t1","ROMQA\t2")).is_err()); }
    #[test] fn duplicate() { assert!(Snapshot::parse(&(demo_pair().0.serialize()+"manual/nfc\tpass\n")).is_err()); }
    #[test] fn unknown_key() { assert!(Snapshot::parse(&(demo_pair().0.serialize()+"manual/imei\tpass\n")).is_err()); }
    #[test] fn malformed() { assert!(Snapshot::parse(&(demo_pair().0.serialize()+"junk\n")).is_err()); }
    #[test] fn controls() { assert!(!safe_value("foo\x1b[31m")); assert!(!safe_value("foo\nbar")); assert!(!safe_value("foo|bar")); }
    #[test] fn bounds() { assert!(!safe_value(&"x".repeat(129))); assert!(safe_value("Demo Phone (2a)")); }
    #[test] fn invalid_manual() { assert!(!valid_field("manual/wifi","ok:pass")); }
    #[test] fn feature_cannot_pass() { assert!(!valid_field("feature/wifi","pass")); }
    #[test] fn bad_unknown() { assert!(!valid_field("prop/sdk","unknown:raw error")); }
    #[test] fn states() { for x in MANUAL_STATUS { assert!(valid_field("manual/wifi",x)); } }
}
