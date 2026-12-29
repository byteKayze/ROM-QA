use crate::model::{Snapshot, PROPS, FEATURES, MANUAL};

#[derive(Debug,PartialEq,Eq)]
pub enum Identity { MatchesHints, DifferentHints, InsufficientHints }

pub fn identity(a: &Snapshot,b: &Snapshot) -> Identity {
    let mut same=0;
    for n in ["vendor-device","vendor-model","vendor-manufacturer"] {
        let (x,y)=(a.get("prop",n),b.get("prop",n));
        if x.starts_with("ok:") && y.starts_with("ok:") {
            if x != y { return Identity::DifferentHints; }
            same+=1;
        }
    }
    if same==3 { Identity::MatchesHints } else { Identity::InsufficientHints }
}
fn pretty(s: &str) -> &str {
    s.strip_prefix("ok:").unwrap_or(s)
}
fn manual(s: &str) -> &str {
    match s { "pass"=>"PASS", "fail"=>"FAIL", "unknown"=>"UNKNOWN", "not-tested"=>"NOT TESTED", "not-applicable"=>"N/A", _=>unreachable!() }
}
fn feature(s: &str) -> &str {
    match s { "present"=>"ADVERTISED", "absent"=>"NOT ADVERTISED", _=>s }
}
fn htmlsafe(s:&str)->String { // strict printable schema, escape Markdown formatting and HTML-ish punctuation
    s.replace('\\',"\\\\").replace('_',"\\_").replace('*',"\\*").replace('|',"\\|").replace('<',"&lt;").replace('>',"&gt;")
}
fn row(v: &[&str]) -> String {
    format!("| {} |\n",v.iter().map(|s| htmlsafe(s)).collect::<Vec<_>>().join(" | "))
}
fn section(s: &mut String, title: &str, headers:&[&str]) {
    s.push_str(&format!("\n## {title}\n\n"));
    s.push_str(&row(headers));
    s.push_str(&row(&vec!["---";headers.len()]));
}
pub fn show(s:&Snapshot)->String {
    let mut text=format!("# ROM QA / Snapshot\n\n**Source:** {}  \n**Evidence only:** ADB observations are not hardware tests. Manual rows are user attestations.\n",s.source);
    section(&mut text,"Device & firmware", &["Property","Observed value"]);
    for (n,_) in PROPS { text.push_str(&row(&[n,pretty(s.get("prop",n))])); }
    section(&mut text,"Advertised platform features", &["Feature","PackageManager evidence"]);
    for (n,_) in FEATURES { text.push_str(&row(&[n,feature(s.get("feature",n))])); }
    section(&mut text,"Manual compatibility matrix", &["Check","Status","Suggested procedure"]);
    for (n,desc) in MANUAL { text.push_str(&row(&[n,manual(s.get("manual",n)),desc])); }
    text.push_str("\nReview before sharing: selected build metadata may identify a custom build. No compatibility guarantee.\n");
    text
}
fn change(a:&str,b:&str,ns:&str)-> &'static str {
    if ns=="manual" {
        if a=="pass" && b=="fail" { "MANUAL REGRESSION" }
        else if b=="fail" { "MANUAL FAIL" }
        else if a=="pass" && b!="pass" { "RETEST REQUIRED" }
        else if a=="fail" && b=="pass" { "MANUAL IMPROVEMENT" }
        else if b=="unknown" || b=="not-tested" { "NOT VERIFIED" }
        else if a==b { "UNCHANGED" }
        else { "CHANGED" }
    } else if a.starts_with("unknown:") || b.starts_with("unknown:") { "INCONCLUSIVE" }
    else if ns=="feature" && a=="present" && b=="absent" { "ADVERTISEMENT LOST" }
    else if ns=="feature" && a=="absent" && b=="present" { "ADVERTISEMENT ADDED" }
    else if a==b { "UNCHANGED" }
    else { "CHANGED" }
}
#[derive(Debug)]
pub struct Comparison {
    pub text:String, pub identity:Identity, pub feature_losses:usize, pub manual_regressions:usize, pub manual_failures:usize, pub pending:usize, pub inconclusive_features:usize, pub mixed_source:bool, pub boot_evidence_incomplete:bool,
}
pub fn compare(a:&Snapshot,b:&Snapshot)->Comparison {
    let id=identity(a,b);
    let idmsg=match id {
        Identity::MatchesHints=>"Vendor identity hints match; same physical unit is NOT proven.",
        Identity::DifferentHints=>"WARNING: vendor identity hints differ. Results may describe different devices.",
        Identity::InsufficientHints=>"WARNING: insufficient vendor identity hints; comparability is not established.",
    };
    let comparable=id==Identity::MatchesHints && a.source==b.source;
    let boot_evidence_incomplete=[a,b].iter().any(|s|s.get("prop","boot-completed")!="ok:1" || !s.get("prop","build-id").starts_with("ok:"));
    let losses=FEATURES.iter().filter(|(n,_)|a.get("feature",n)=="present" && b.get("feature",n)=="absent").count();
    let reg=MANUAL.iter().filter(|(n,_)|a.get("manual",n)=="pass"&&b.get("manual",n)=="fail").count();
    let fails=MANUAL.iter().filter(|(n,_)|b.get("manual",n)=="fail").count();
    let pending=MANUAL.iter().filter(|(n,_)|matches!(b.get("manual",n),"unknown"|"not-tested")).count();
    let unknown=FEATURES.iter().filter(|(n,_)|a.get("feature",n).starts_with("unknown:")||b.get("feature",n).starts_with("unknown:")).count();
    let signal=if comparable {
        format!("{losses} feature advertisement loss(es); {unknown} inconclusive feature comparison(s); {reg} manual regression(s); {fails} manual fail(s); {pending} pending manual test(s).")
    }else{
        format!("Comparison withheld: identity hints differ/are incomplete or source types are mixed. After: {fails} attested manual fail(s); {pending} pending manual test(s).")
    };
    let delta=|x:&str,y:&str,ns:&str| if comparable {change(x,y,ns)} else {"NON-COMPARABLE"};
    let mut text=format!("# ROM QA / Before & After\n\n**Source:** {} → {}  \n**Identity:** {idmsg}  \n**Signal:** {signal}\n\nFeature advertisement is not evidence that hardware works. Manual PASS/FAIL is an explicit human attestation, not automatic certification.\n",a.source,b.source);
    if boot_evidence_incomplete {text.push_str("\n**Boot/build evidence incomplete:** one or both snapshots lack observed boot-completed=1 or build ID. This is not a readiness test.\n");}
    section(&mut text,"Device & firmware", &["Property","Before","After","Delta"]);
    for (n,_) in PROPS { let (x,y)=(a.get("prop",n),b.get("prop",n)); text.push_str(&row(&[n,pretty(x),pretty(y),delta(x,y,"prop")])); }
    section(&mut text,"Advertised platform features", &["Feature","Before","After","Delta"]);
    for (n,_) in FEATURES { let (x,y)=(a.get("feature",n),b.get("feature",n)); text.push_str(&row(&[n,feature(x),feature(y),delta(x,y,"feature")])); }
    section(&mut text,"Manual compatibility matrix", &["Check","Before","After","Delta"]);
    for (n,_) in MANUAL { let (x,y)=(a.get("manual",n),b.get("manual",n)); text.push_str(&row(&[n,manual(x),manual(y),delta(x,y,"manual")])); }
    text.push_str("\nReview before sharing: selected build metadata may identify a custom build. No compatibility guarantee.\n");
    Comparison{text,identity:id,feature_losses:if comparable {losses}else{0},manual_regressions:if comparable {reg}else{0},manual_failures:fails,pending,inconclusive_features:unknown,mixed_source:a.source!=b.source,boot_evidence_incomplete}
}
impl Comparison {
    pub fn strict_exit(&self) -> u8 {
        if self.identity!=Identity::MatchesHints {4}
        else if self.mixed_source {5}
        else if self.feature_losses>0 || self.manual_regressions>0 || self.manual_failures>0 {3}
        else if self.pending>0 || self.inconclusive_features>0 || self.boot_evidence_incomplete {5}
        else {0}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::demo_pair;
    #[test] fn demo_delta() { let(a,b)=demo_pair(); let c=compare(&a,&b); assert_eq!(c.feature_losses,1); assert_eq!(c.manual_regressions,1); assert_eq!(c.manual_failures,1); assert!(c.text.contains("ADVERTISEMENT LOST")); assert!(c.text.contains("RETEST REQUIRED")); assert!(c.text.contains("INCONCLUSIVE")); assert_eq!(c.strict_exit(),3); }
    #[test] fn identity_generic_system() { let(a,b)=demo_pair(); assert_eq!(identity(&a,&b),Identity::MatchesHints); }
    #[test] fn identity_mismatch() { let(a,mut b)=demo_pair(); b.set("prop","vendor-device","ok:another").unwrap(); assert_eq!(compare(&a,&b).strict_exit(),4); }
    #[test] fn mismatch_withholds_regression() { let(a,mut b)=demo_pair(); b.set("prop","vendor-device","ok:another").unwrap(); let c=compare(&a,&b); assert!(c.text.contains("NON-COMPARABLE")); assert!(!c.text.contains("MANUAL REGRESSION")); assert_eq!(c.manual_regressions,0); assert_eq!(c.feature_losses,0); }
    #[test] fn mixed_sources() { let(a,mut b)=demo_pair(); b.source="adb".into(); let c=compare(&a,&b); assert!(c.text.contains("Comparison withheld")); assert_eq!(c.strict_exit(),5); }
    #[test] fn identity_missing() { let(a,mut b)=demo_pair(); b.set("prop","vendor-model","unknown:empty").unwrap(); assert_eq!(compare(&a,&b).strict_exit(),4); }
    #[test] fn strict_clean_and_boot_missing() { let(mut a,_)=demo_pair(); for (n,_) in MANUAL {a.set("manual",n,"pass").unwrap();} assert_eq!(compare(&a,&a).strict_exit(),0); let mut b=a.clone(); b.set("prop","boot-completed","ok:0").unwrap(); assert_eq!(compare(&a,&b).strict_exit(),5); }
    #[test] fn no_invented_regression() { let(a,mut b)=demo_pair(); b.set("manual","vibration","not-tested").unwrap(); assert_eq!(compare(&a,&b).manual_regressions,0); }
    #[test] fn no_claim() { assert!(show(&Snapshot::new("adb")).contains("not hardware tests")); assert!(!show(&Snapshot::new("adb")).contains("| PASS |")); }
    #[test] fn escaped_markdown() { assert_eq!(htmlsafe("board_test"),"board\\_test"); }
}
