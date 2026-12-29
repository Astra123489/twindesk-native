// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Relative time ("just now", "12s ago", "3m ago", "2h ago", "4d ago") in all 18 upstream languages.
// Used by every page that shows timestamps (Home, Notifications, Clipboard, Screen, ReZume, Web…).

macro_rules! table {
    ($(($k:literal, $v:literal)),* $(,)?) => { &[$(($k, $v)),*] };
}

const EN: &[(&str, &str)] = table![
    ("time.just_now", "just now"),
    ("time.secs_ago", "{}s ago"),
    ("time.mins_ago", "{}m ago"),
    ("time.hours_ago", "{}h ago"),
    ("time.days_ago", "{}d ago"),
];
const DE: &[(&str, &str)] = table![
    ("time.just_now", "gerade eben"),
    ("time.secs_ago", "vor {} s"),
    ("time.mins_ago", "vor {} Min."),
    ("time.hours_ago", "vor {} Std."),
    ("time.days_ago", "vor {} T."),
];
const ES: &[(&str, &str)] = table![
    ("time.just_now", "ahora mismo"),
    ("time.secs_ago", "hace {} s"),
    ("time.mins_ago", "hace {} min"),
    ("time.hours_ago", "hace {} h"),
    ("time.days_ago", "hace {} d"),
];
const FR: &[(&str, &str)] = table![
    ("time.just_now", "à l'instant"),
    ("time.secs_ago", "il y a {} s"),
    ("time.mins_ago", "il y a {} min"),
    ("time.hours_ago", "il y a {} h"),
    ("time.days_ago", "il y a {} j"),
];
const IT: &[(&str, &str)] = table![
    ("time.just_now", "proprio ora"),
    ("time.secs_ago", "{} s fa"),
    ("time.mins_ago", "{} min fa"),
    ("time.hours_ago", "{} h fa"),
    ("time.days_ago", "{} g fa"),
];
const PT: &[(&str, &str)] = table![
    ("time.just_now", "agora mesmo"),
    ("time.secs_ago", "há {} s"),
    ("time.mins_ago", "há {} min"),
    ("time.hours_ago", "há {} h"),
    ("time.days_ago", "há {} d"),
];
const NL: &[(&str, &str)] = table![
    ("time.just_now", "zojuist"),
    ("time.secs_ago", "{} s geleden"),
    ("time.mins_ago", "{} min geleden"),
    ("time.hours_ago", "{} u geleden"),
    ("time.days_ago", "{} d geleden"),
];
const RU: &[(&str, &str)] = table![
    ("time.just_now", "только что"),
    ("time.secs_ago", "{} с назад"),
    ("time.mins_ago", "{} мин назад"),
    ("time.hours_ago", "{} ч назад"),
    ("time.days_ago", "{} дн. назад"),
];
const TR: &[(&str, &str)] = table![
    ("time.just_now", "az önce"),
    ("time.secs_ago", "{} sn önce"),
    ("time.mins_ago", "{} dk önce"),
    ("time.hours_ago", "{} sa önce"),
    ("time.days_ago", "{} gün önce"),
];
const ZH: &[(&str, &str)] = table![
    ("time.just_now", "刚刚"),
    ("time.secs_ago", "{} 秒前"),
    ("time.mins_ago", "{} 分钟前"),
    ("time.hours_ago", "{} 小时前"),
    ("time.days_ago", "{} 天前"),
];
const JA: &[(&str, &str)] = table![
    ("time.just_now", "たった今"),
    ("time.secs_ago", "{} 秒前"),
    ("time.mins_ago", "{} 分前"),
    ("time.hours_ago", "{} 時間前"),
    ("time.days_ago", "{} 日前"),
];
const KO: &[(&str, &str)] = table![
    ("time.just_now", "방금 전"),
    ("time.secs_ago", "{}초 전"),
    ("time.mins_ago", "{}분 전"),
    ("time.hours_ago", "{}시간 전"),
    ("time.days_ago", "{}일 전"),
];
const HI: &[(&str, &str)] = table![
    ("time.just_now", "अभी-अभी"),
    ("time.secs_ago", "{} सेकंड पहले"),
    ("time.mins_ago", "{} मिनट पहले"),
    ("time.hours_ago", "{} घंटे पहले"),
    ("time.days_ago", "{} दिन पहले"),
];
const ID: &[(&str, &str)] = table![
    ("time.just_now", "baru saja"),
    ("time.secs_ago", "{} dtk lalu"),
    ("time.mins_ago", "{} mnt lalu"),
    ("time.hours_ago", "{} jam lalu"),
    ("time.days_ago", "{} hari lalu"),
];
const PL: &[(&str, &str)] = table![
    ("time.just_now", "przed chwilą"),
    ("time.secs_ago", "{} s temu"),
    ("time.mins_ago", "{} min temu"),
    ("time.hours_ago", "{} godz. temu"),
    ("time.days_ago", "{} dni temu"),
];
const SV: &[(&str, &str)] = table![
    ("time.just_now", "nyss"),
    ("time.secs_ago", "för {} s sedan"),
    ("time.mins_ago", "för {} min sedan"),
    ("time.hours_ago", "för {} tim sedan"),
    ("time.days_ago", "för {} dagar sedan"),
];
const UK: &[(&str, &str)] = table![
    ("time.just_now", "щойно"),
    ("time.secs_ago", "{} с тому"),
    ("time.mins_ago", "{} хв тому"),
    ("time.hours_ago", "{} год тому"),
    ("time.days_ago", "{} дн. тому"),
];
const VI: &[(&str, &str)] = table![
    ("time.just_now", "vừa xong"),
    ("time.secs_ago", "{} giây trước"),
    ("time.mins_ago", "{} phút trước"),
    ("time.hours_ago", "{} giờ trước"),
    ("time.days_ago", "{} ngày trước"),
];

fn table(lang: &str) -> &'static [(&'static str, &'static str)] {
    match lang {
        "de" => DE, "es" => ES, "fr" => FR, "it" => IT, "pt" => PT, "nl" => NL,
        "ru" => RU, "tr" => TR, "zh" => ZH, "ja" => JA, "ko" => KO, "hi" => HI, "id" => ID,
        "pl" => PL, "sv" => SV, "uk" => UK, "vi" => VI,
        _ => EN,
    }
}

/// Translate a relative-time key, falling back to English.
pub fn tr(lang: &str, key: &str) -> &'static str {
    table(lang)
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .or_else(|| EN.iter().find(|(k, _)| *k == key).map(|(_, v)| *v))
        .unwrap_or("")
}

/// Localised relative time: "just now", "12s ago", "3m ago", "2h ago", "4d ago".
pub fn fmt_ago(lang: &str, ts_ms: i64) -> String {
    let secs = ((crate::model::now_ms() - ts_ms) / 1000).max(0);
    if secs < 10 {
        return tr(lang, "time.just_now").to_string();
    }
    let (n, key) = if secs < 60 {
        (secs, "time.secs_ago")
    } else if secs < 3600 {
        (secs / 60, "time.mins_ago")
    } else if secs < 86400 {
        (secs / 3600, "time.hours_ago")
    } else {
        (secs / 86400, "time.days_ago")
    };
    tr(lang, key).replace("{}", &n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::now_ms;

    #[test]
    fn every_language_has_every_time_label() {
        assert_eq!(EN.len(), 5);
        for (code, _) in crate::services::i18n::LANGS {
            let t = table(code);
            assert_eq!(t.len(), 5, "language {code} has {} time labels", t.len());
            for (key, _) in EN {
                let v = tr(code, key);
                assert!(!v.is_empty(), "missing {key} for {code}");
                assert!(!v.starts_with("time."), "untranslated key leaked for {code}");
                if *key != "time.just_now" {
                    assert!(v.contains("{}"), "{key} lost its placeholder for {code}");
                }
            }
        }
    }

    #[test]
    fn formats_relative_time_in_each_language() {
        let now = now_ms();
        assert_eq!(fmt_ago("en", now), "just now");
        assert_eq!(fmt_ago("en", now - 25_000), "25s ago");
        assert_eq!(fmt_ago("en", now - 5 * 60_000), "5m ago");
        assert_eq!(fmt_ago("en", now - 3 * 3_600_000), "3h ago");
        assert_eq!(fmt_ago("en", now - 2 * 86_400_000), "2d ago");
        assert_eq!(fmt_ago("de", now - 5 * 60_000), "vor 5 Min.");
        assert_eq!(fmt_ago("de", now), "gerade eben");
        assert_eq!(fmt_ago("zh", now - 3 * 3_600_000), "3 小时前");
        assert_eq!(fmt_ago("fr", now - 25_000), "il y a 25 s");
        assert_eq!(fmt_ago("ja", now - 2 * 86_400_000), "2 日前");
        assert_eq!(fmt_ago("ko", now - 5 * 60_000), "5분 전");
        assert_eq!(fmt_ago("vi", now - 25_000), "25 giây trước");
        assert_eq!(fmt_ago("xx", now - 5 * 60_000), "5m ago");
        // Future timestamps clamp to "just now" instead of negative numbers.
        assert_eq!(fmt_ago("en", now + 60_000), "just now");
        // Every non-English language differs from English for at least the "just now" label.
        for (code, _) in crate::services::i18n::LANGS {
            if *code == "en" {
                continue;
            }
            assert_ne!(tr(code, "time.just_now"), "just now", "untranslated just-now for {code}");
            assert_ne!(tr(code, "time.mins_ago"), "{}m ago", "untranslated minutes-ago for {code}");
        }
    }
}
