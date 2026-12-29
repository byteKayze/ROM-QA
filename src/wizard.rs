use crate::localize::Lang;
use crate::model::{Snapshot, MANUAL};
use std::io::{BufRead, Write};

const MAX_LINE: usize = 96;

enum Input {
    Line(String),
    TooLong,
    Eof,
}

/// Bound retained bytes even when stdin is redirected from a long malformed line.
fn read_command(input: &mut impl BufRead) -> Result<Input, String> {
    let mut bytes = Vec::new();
    let mut over = false;
    loop {
        let buf = input.fill_buf().map_err(|_| "Cannot read wizard input")?;
        if buf.is_empty() {
            if bytes.is_empty() && !over {
                return Ok(Input::Eof);
            }
            // Only completed lines can authorize a state change.
            return Ok(Input::Eof);
        }
        let end = buf.iter().position(|&b| b == b'\n');
        let used = end.map_or(buf.len(), |i| i + 1);
        if bytes.len() + used <= MAX_LINE {
            bytes.extend_from_slice(&buf[..used]);
        } else {
            over = true;
        }
        input.consume(used);
        if end.is_some() {
            break;
        }
    }
    if over {
        return Ok(Input::TooLong);
    }
    match String::from_utf8(bytes) {
        Ok(s) if s.trim_end_matches(['\r', '\n']).chars().all(|c| !c.is_control()) =>
            Ok(Input::Line(s.trim().to_lowercase())),
        _ => Ok(Input::TooLong),
    }
}

fn emit(out: &mut impl Write, text: &str) -> Result<(), String> {
    out.write_all(text.as_bytes()).map_err(|_| "Cannot write wizard output")?;
    out.flush().map_err(|_| "Cannot flush wizard output".into())
}

fn list(out: &mut impl Write, snapshot: &Snapshot, lang: Lang) -> Result<(), String> {
    emit(out, lang.text("\nCHECKLIST / Human declared\n", "\nЧЕК-ЛИСТ / Отметки пользователя\n"))?;
    for (i, (key, _)) in MANUAL.iter().enumerate() {
        emit(out, &format!("{:02}  {:<25}  {}\n", i + 1,
            lang.check(key).0, lang.status(snapshot.get("manual", key))))?;
    }
    Ok(())
}

fn menu(out: &mut impl Write, lang: Lang) -> Result<(), String> {
    emit(out, lang.text(
        "1 PASS   2 FAIL   3 UNKNOWN   4 NOT TESTED   5 N/A\n[n] next  [b] back  [g N] jump  [l] list  [s] save  [q] cancel  [?] help\n",
        "1 Пройдено   2 Сбой   3 Неясно   4 Не проверено   5 Неприменимо\n[n] далее  [b] назад  [g N] номер  [l] список  [s] сохранить  [q] отмена  [?] помощь\n"
    ))
}

fn counts(s: &Snapshot) -> [usize; 5] {
    let mut result = [0; 5];
    for (key, _) in MANUAL {
        let i = match s.get("manual", key) {
            "pass" => 0, "fail" => 1, "unknown" => 2, "not-tested" => 3, "not-applicable" => 4,
            _ => unreachable!("validated schema"),
        };
        result[i] += 1;
    }
    result
}

/// No file/device access. Caller holds the detached in-memory snapshot and
/// exclusively creates the destination only after a confirmed save.
pub fn run(
    snapshot: &mut Snapshot,
    lang: Lang,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> Result<bool, String> {
    emit(out, lang.text(
        "\nROM QA / Manual review wizard\n================================\nNo Android operation. Record only results you personally checked.\n",
        "\nROM QA / Мастер ручных проверок\n================================\nНикаких действий на Android. Отмечайте лишь то, что проверили лично.\n"
    ))?;
    if snapshot.source == "synthetic" {
        emit(out, lang.text("SYNTHETIC EXAMPLE — not a phone test.\n", "СИНТЕТИЧЕСКИЙ ПРИМЕР — не тест телефона.\n"))?;
    }
    menu(out, lang)?;
    let mut current = 0usize;
    loop {
        let key = MANUAL[current].0;
        let (title, procedure) = lang.check(key);
        let c = counts(snapshot);
        emit(out, &format!(
            "\n[{:02}/{:02}] {}\n{}\n{}: {}\n{}: {} / {} / {} / {} / {}\n> ",
            current + 1, MANUAL.len(), title, procedure,
            lang.text("Current", "Сейчас"), lang.status(snapshot.get("manual", key)),
            lang.text("Pass / Fail / Unknown / Untested / N/A", "Пройдено / Сбой / Неясно / Не проверено / Неприменимо"),
            c[0], c[1], c[2], c[3], c[4]
        ))?;
        let command = match read_command(input)? {
            Input::Eof => return Ok(false),
            Input::TooLong => {
                emit(out, lang.text("Invalid input; use a shortcut.\n", "Некорректный ввод; используйте команду.\n"))?;
                continue;
            }
            Input::Line(s) => s,
        };
        match command.as_str() {
            "1" | "2" | "3" | "4" | "5" => {
                let value = match command.as_str() {
                    "1" => "pass", "2" => "fail", "3" => "unknown", "4" => "not-tested", "5" => "not-applicable",
                    _ => unreachable!(),
                };
                snapshot.set("manual", key, value)?;
                if current + 1 < MANUAL.len() {
                    current += 1;
                } else {
                    emit(out, lang.text("End of checklist. [s] save or [b] review.\n", "Конец списка. [s] сохранить или [b] вернуться.\n"))?;
                }
            }
            "n" => {
                if current + 1 < MANUAL.len() { current += 1; }
            }
            "b" => current = current.saturating_sub(1),
            "l" => list(out, snapshot, lang)?,
            "?" => menu(out, lang)?,
            "q" => return Ok(false),
            "s" => {
                list(out, snapshot, lang)?;
                emit(out, lang.text(
                    "Save these exact human-entered marks to a NEW file? [y/N] ",
                    "Сохранить эти отметки в НОВЫЙ файл? [y/д — да, иначе нет] "
                ))?;
                match read_command(input)? {
                    Input::Line(x) if x == "y" || (lang == Lang::Ru && (x == "д" || x == "да")) => return Ok(true),
                    Input::Eof => return Ok(false),
                    _ => emit(out, lang.text("Not saved. Continue reviewing.\n", "Не сохранено. Продолжайте проверку.\n"))?,
                }
            }
            _ if command.starts_with("g ") => {
                let index = command[2..].parse::<usize>().ok().filter(|n| (1..=MANUAL.len()).contains(n));
                if let Some(n) = index { current = n-1; }
                else { emit(out, lang.text("Choose a check from 1 to 18.\n", "Выберите номер проверки от 1 до 18.\n"))?; }
            }
            _ => emit(out, lang.text("Unknown shortcut; [?] for help.\n", "Неизвестная команда; [?] — помощь.\n"))?,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    #[test]
    fn explicit_save_changes_only_selected_manual() {
        let mut s = Snapshot::new("synthetic");
        let orig = s.clone();
        let mut out = vec![];
        assert!(run(&mut s, Lang::Ru, &mut Cursor::new("g 4\n2\nb\n1\ns\nда\n"), &mut out).unwrap());
        assert_eq!(s.get("manual", "bluetooth"), "pass");
        assert_eq!(s.get("manual", "mobile-data"), "not-tested");
        for (k, v) in orig.fields.iter().filter(|(k,_)| !k.starts_with("manual/")) { assert_eq!(s.fields[k], *v); }
    }
    #[test]
    fn cancellation_and_eof_never_authorize_save() {
        for input in ["1\nq\n","1\ns\n","s\ny","s\nn\nq\n"] {
            assert!(!run(&mut Snapshot::new("synthetic"), Lang::En, &mut Cursor::new(input), &mut vec![]).unwrap());
        }
    }
    #[test]
    fn long_and_control_input_not_commands() {
        let raw=format!("{}\n\x1b[31m\nq\n", "a".repeat(10000));
        let mut s=Snapshot::new("synthetic");
        assert!(!run(&mut s,Lang::En,&mut Cursor::new(raw),&mut vec![]).unwrap());
        assert_eq!(counts(&s), [0,0,0,18,0]);
    }
}
