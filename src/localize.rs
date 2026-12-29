use crate::model::{FEATURES, MANUAL};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
}

impl Lang {
    pub fn parse(arg: Option<&str>) -> Result<Self, String> {
        match arg {
            None | Some("en") => Ok(Self::En),
            Some("ru") => Ok(Self::Ru),
            Some(_) => Err("Language must be en or ru / Язык: en или ru".into()),
        }
    }

    pub fn text<'a>(self, en: &'a str, ru: &'a str) -> &'a str {
        match self {
            Self::En => en,
            Self::Ru => ru,
        }
    }

    pub fn status(self, value: &str) -> &'static str {
        match (self, value) {
            (Self::En, "pass") => "PASS",
            (Self::En, "fail") => "FAIL",
            (Self::En, "unknown") => "UNKNOWN",
            (Self::En, "not-tested") => "NOT TESTED",
            (Self::En, "not-applicable") => "N/A",
            (Self::Ru, "pass") => "ПРОЙДЕН",
            (Self::Ru, "fail") => "СБОЙ",
            (Self::Ru, "unknown") => "НЕЯСНО",
            (Self::Ru, "not-tested") => "НЕ ПРОВЕРЕН",
            (Self::Ru, "not-applicable") => "НЕПРИМЕНИМО",
            _ => unreachable!("validated schema"),
        }
    }

    pub fn check(self, key: &str) -> (&'static str, &'static str) {
        let index = MANUAL.iter().position(|(id, _)| *id == key).expect("fixed check");
        match self {
            Self::En => EN_CHECKS[index],
            Self::Ru => RU_CHECKS[index],
        }
    }

    pub fn feature(self, key: &str) -> &'static str {
        let index = FEATURES.iter().position(|(id, _)| *id == key).expect("fixed feature");
        match self {
            Self::En => EN_FEATURES[index],
            Self::Ru => RU_FEATURES[index],
        }
    }
}

const EN_CHECKS: [(&str, &str); 18] = [
    ("Boot & reboot", "Reboot; unlock screen; verify stable home screen."),
    ("Touch & display", "Check touch edges, rotation, brightness and display."),
    ("Wi-Fi", "Join a known network; load a page."),
    ("Bluetooth", "Pair a known accessory; verify intended playback or data."),
    ("Mobile data", "With permission, test mobile data."),
    ("Calls & SMS", "With consent, test calls and messaging."),
    ("Photo camera", "Take and inspect front/rear test photos."),
    ("Video camera", "Record and play a short test video."),
    ("Microphone", "Record test speech; verify playback."),
    ("Speaker", "Play a known local sound; check the speaker."),
    ("Headphones", "Check wired or USB audio if applicable."),
    ("Fingerprint", "Enroll/unlock if available and authorized."),
    ("GPS", "Check an outdoor location fix with permission."),
    ("NFC", "Read a known non-sensitive tag."),
    ("Sensors", "Check rotation, proximity and other relevant sensors."),
    ("Charging", "Verify charging and battery reporting."),
    ("USB", "Verify the intended USB function."),
    ("Vibration", "Check haptic feedback."),
];
const RU_CHECKS: [(&str, &str); 18] = [
    ("Загрузка и перезапуск", "Перезагрузите устройство, разблокируйте экран и проверьте стабильную работу рабочего стола."),
    ("Экран и сенсор", "Проверьте касания по краям, поворот экрана, яркость и изображение."),
    ("Wi-Fi", "Подключитесь к знакомой сети и загрузите страницу."),
    ("Bluetooth", "Подключите знакомый аксессуар и проверьте нужный режим звука или передачи данных."),
    ("Мобильный интернет", "С разрешения владельца проверьте мобильную передачу данных."),
    ("Звонки и SMS", "С согласия участников проверьте звонки и обмен сообщениями."),
    ("Фотокамера", "Сделайте пробные снимки фронтальной и основной камер, затем проверьте их."),
    ("Видеокамера", "Запишите и воспроизведите короткое пробное видео."),
    ("Микрофон", "Запишите тестовую речь и прослушайте запись."),
    ("Динамик", "Воспроизведите знакомый локальный звук и проверьте динамик."),
    ("Наушники", "При наличии проверьте проводные или USB-наушники."),
    ("Сканер отпечатка", "С разрешения владельца проверьте добавление отпечатка и разблокировку."),
    ("GPS", "С разрешения владельца проверьте определение местоположения на улице."),
    ("NFC", "Прочитайте знакомую несекретную NFC-метку."),
    ("Датчики", "Проверьте поворот, датчик приближения и другие нужные датчики."),
    ("Зарядка", "Проверьте зарядку и отображение состояния аккумулятора."),
    ("USB", "Проверьте нужную функцию USB."),
    ("Вибрация", "Проверьте тактильную отдачу."),
];
const EN_FEATURES: [&str; 14] = [
    "camera", "front camera", "microphone", "Wi-Fi", "Bluetooth", "telephony",
    "GPS", "fingerprint", "NFC", "accelerometer", "gyroscope", "proximity sensor",
    "USB host", "Vulkan",
];
const RU_FEATURES: [&str; 14] = [
    "камера", "фронтальная камера", "микрофон", "Wi-Fi", "Bluetooth", "телефония",
    "GPS", "сканер отпечатка", "NFC", "акселерометр", "гироскоп", "датчик приближения",
    "USB-хост", "Vulkan",
];

pub const HELP_RU: &str = r#"
╭──────────────────────────────────────────────────────────╮
│  ROM QA / Проверка прошивок Android             v0.2.0   │
╰──────────────────────────────────────────────────────────╯

  Снимки состояния Android без изменения устройства.
  Объявленные функции и ручные проверки разделены.

  capture    --serial ID --out FILE [--adb PATH] [--timeout-ms 100..10000]
  show       FILE
  compare    BEFORE AFTER [--out REPORT.md] [--strict]
  mark       FILE --set CHECK=STATUS [--set ...] --out NEW_FILE
  wizard     FILE --out NEW_FILE [--lang ru|en] [--plain]
  brief      BEFORE AFTER [--lang ru|en] [--out REPORT.txt]
  checks     [--lang ru|en]
  demo       [--dir EXISTING_DIRECTORY]
  --help     [--lang ru|en]

  Префикс всех команд: romqa. Идентификаторы и статусы файлов
  неизменны: pass, fail, unknown, not-tested, not-applicable.

  wizard не подключается к Android; выполняйте тесты сами.
  brief не экспортирует исходные значения свойств устройства.
  Полный снимок может содержать идентификаторы сборки: проверьте
  его перед публикацией. Никакой гарантии совместимости.

  Коды: 0 успех | 2 ошибка | 3 сигнал строгого сравнения
        4 недостаточно данных об идентичности
        5 неполные данные строгого сравнения
        6 мастер отменён, файл не сохранён
"#;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translations_cover_fixed_schema() {
        for (k, _) in MANUAL {
            assert_ne!(Lang::En.check(k).1, Lang::Ru.check(k).1);
            assert!(!Lang::Ru.check(k).0.is_empty());
        }
        for (k, _) in FEATURES {
            assert!(!Lang::Ru.feature(k).is_empty());
        }
    }
    #[test]
    fn language_validation() {
        assert!(Lang::parse(Some("auto")).is_err());
        assert!(Lang::parse(Some("ru")).unwrap() == Lang::Ru);
        assert!(Lang::parse(None).unwrap() == Lang::En);
    }
}
