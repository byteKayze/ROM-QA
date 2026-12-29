use crate::localize::Lang;
use crate::model::{Snapshot, FEATURES, MANUAL};
use crate::report::{identity, Identity};

fn manual(s: &Snapshot) -> [usize; 5] {
    ["pass", "fail", "unknown", "not-tested", "not-applicable"].map(|status|
        MANUAL.iter().filter(|(k,_)| s.get("manual",k)==status).count())
}

fn features(s: &Snapshot) -> [usize; 3] {
    [
        FEATURES.iter().filter(|(k,_)| s.get("feature",k)=="present").count(),
        FEATURES.iter().filter(|(k,_)| s.get("feature",k)=="absent").count(),
        FEATURES.iter().filter(|(k,_)| s.get("feature",k).starts_with("unknown:")).count(),
    ]
}

/// Shares only fixed schema labels, category counts and enums; no property
/// values, selectors, filenames, custom notes, timestamps or raw output.
pub fn render(before: &Snapshot, after: &Snapshot, lang: Lang) -> String {
    let source = if before.source == "synthetic" || after.source == "synthetic" {
        lang.text("SYNTHETIC DATA PRESENT — NOT a real phone review.",
                  "ЕСТЬ СИНТЕТИЧЕСКИЕ ДАННЫЕ — НЕ реальный обзор телефона.")
    } else {
        lang.text("Source: snapshots declared ADB; origin not authenticated.",
                  "Источник: снимки заявлены как ADB; происхождение не удостоверено.")
    };
    let source_label = |s: &Snapshot| if s.source == "synthetic" {
        lang.text("synthetic", "синтетический")
    } else {
        lang.text("declared ADB", "заявлен ADB")
    };
    let id = identity(before, after);
    let comparable = id == Identity::MatchesHints && before.source == after.source;
    let compare = if comparable {
        lang.text("Vendor hints match; same physical phone NOT proven.",
                  "Признаки идентичности vendor совпадают; тот же физический телефон НЕ подтверждён.")
    } else {
        lang.text("Comparison withheld: vendor hints differ/are incomplete or source types are mixed.",
                  "Снимки несопоставимы: признаки идентичности различаются/неполные или типы источников смешаны.")
    };
    let bm = manual(before);
    let am = manual(after);
    let bf = features(before);
    let af = features(after);
    let mut result = format!("{}\n{}\n{}: {} → {}\n{}\n\n",
        lang.text("ROM QA | Review evidence", "ROM QA | Факты для обзора"),
        source, lang.text("Provenance before → after", "Источник до → после"),
        source_label(before), source_label(after), compare);
    result.push_str(lang.text("MANUAL TESTS (human-declared; not independent QA)\n",
        "РУЧНЫЕ ПРОВЕРКИ (отметки человека, не независимый QA)\n"));
    result.push_str(lang.text("Passed / Failed / Unknown / Untested / N/A\n",
        "Пройдено / Сбой / Неясно / Не проверено / Неприменимо\n"));
    for (label, v) in [(lang.text("Before","До"), bm), (lang.text("After","После"), am)] {
        result.push_str(&format!("{label}: {} / {} / {} / {} / {} ({} {})\n",
            v[0],v[1],v[2],v[3],v[4],MANUAL.len(),lang.text("checks","проверок")));
    }
    let fails:Vec<_> = MANUAL.iter().filter(|(k,_)|after.get("manual",k)=="fail").map(|(k,_)|lang.check(k).0).collect();
    if !fails.is_empty() {
        result.push_str(&format!("{}: {}\n",lang.text("After — declared failures","После — отмеченные сбои"),fails.join(", ")));
    } else if am[0]==0 {
        result.push_str(lang.text("No passed manual test is declared in the after snapshot.\n",
            "В снимке «после» нет отметок о пройденных ручных проверках.\n"));
    }
    result.push_str(lang.text("\nPLATFORM ADVERTISEMENTS (not hardware tests)\n",
        "\nОБЪЯВЛЕННЫЕ ВОЗМОЖНОСТИ (не тесты оборудования)\n"));
    result.push_str(lang.text("Advertised / Not advertised / Unknown\n", "Объявлено / Не объявлено / Неизвестно\n"));
    for (label,v) in [(lang.text("Before","До"),bf),(lang.text("After","После"),af)] {
        result.push_str(&format!("{label}: {} / {} / {} ({} {})\n",
            v[0],v[1],v[2],FEATURES.len(),lang.text("features","возможностей")));
    }
    if comparable {
        let reg:Vec<_> = MANUAL.iter().filter(|(k,_)|before.get("manual",k)=="pass"&&after.get("manual",k)=="fail").map(|(k,_)|lang.check(k).0).collect();
        let loss:Vec<_> = FEATURES.iter().filter(|(k,_)|before.get("feature",k)=="present"&&after.get("feature",k)=="absent").map(|(k,_)|lang.feature(k)).collect();
        let retests = MANUAL.iter().filter(|(k,_)|before.get("manual",k)=="pass"&&after.get("manual",k)!="pass"&&after.get("manual",k)!="fail").count();
        result.push_str(&format!("\n{}: {}\n",lang.text("Manual pass → fail","Ручные проверки «пройдено → сбой»"),
            if reg.is_empty(){lang.text("none observed","не зафиксировано").to_owned()}else{reg.join(", ")}));
        result.push_str(&format!("{}: {}\n",lang.text("Advertisement lost","Исчезли объявления возможностей"),
            if loss.is_empty(){lang.text("none observed","не зафиксировано").to_owned()}else{loss.join(", ")}));
        result.push_str(&format!("{}: {retests}\n",lang.text("Previously passed; retest needed","Ранее пройдено; требуется перепроверка")));
    } else {
        result.push_str(lang.text("\nNo regression or improvement claims for non-comparable snapshots.\n",
            "\nДля несопоставимых снимков нет заявлений об ухудшениях или улучшениях.\n"));
    }
    if [before,after].iter().any(|s|s.get("prop","boot-completed")!="ok:1" || !s.get("prop","build-id").starts_with("ok:")) {
        result.push_str(lang.text("Boot/build observations incomplete.\n", "Наблюдения загрузки/сборки неполные.\n"));
    }
    result.push_str(lang.text("\nNo raw identifiers or property values included. User attestations are not verified; no compatibility guarantee.\n",
        "\nИсходные идентификаторы и значения свойств не включены. Отметки пользователя не верифицированы; гарантии совместимости нет.\n"));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::demo_pair;
    #[test]
    fn only_fixed_labels_are_shared() {
        let(a,mut b)=demo_pair();
        b.set("prop","build-id","ok:PRIVATE_IDENTIFIER").unwrap();
        for lang in [Lang::En, Lang::Ru] {
            let r=render(&a,&b,lang);
            assert!(!r.contains("PRIVATE_IDENTIFIER"));
            assert!(!r.contains("demo-board"));
            assert!(!r.contains("Demo Phone"));
        }
    }
    #[test]
    fn synthetic_and_ru() {
        let(a,b)=demo_pair();
        let r=render(&a,&b,Lang::Ru);
        assert!(r.contains("СИНТЕТИЧЕСКИЕ"));
        assert!(r.contains("Вибрация"));
        assert!(r.contains("NFC"));
        assert!(r.contains("Ранее пройдено; требуется перепроверка: 2"));
        assert!(r.contains("отметки человека"));
    }
    #[test]
    fn incomparable_has_no_regression_claim() {
        let(a,mut b)=demo_pair();
        b.set("prop","vendor-device","ok:foreign").unwrap();
        let r=render(&a,&b,Lang::En);
        assert!(r.contains("Comparison withheld"));
        assert!(!r.contains("Manual pass → fail"));
        assert!(!r.contains("Advertisement lost"));
    }
    #[test]
    fn mixed_provenance_has_synthetic_warning() {
        let(a,mut b)=demo_pair();
        b.source="adb".into();
        let r=render(&a,&b,Lang::En);
        assert!(r.contains("SYNTHETIC DATA"));
        assert!(r.contains("Comparison withheld"));
    }
    #[test]
    fn no_tests_is_not_pass() {
        let a=Snapshot::new("adb");
        let r=render(&a,&a,Lang::En);
        assert!(r.contains("No passed manual test"));
        assert!(r.contains("0 / 0 / 0 / 18 / 0"));
        assert!(!r.contains("SYNTHETIC DATA"));
    }
}
