// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Translated in-page labels: Settings section titles and Home card headings in all 18 languages.
// (The remaining in-page text across the other pages is still English.)

macro_rules! table {
    ($(($k:literal, $v:literal)),* $(,)?) => { &[$(($k, $v)),*] };
}

const EN: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Maintenance"), ("ui.settings.language", "Language"), ("ui.settings.updates", "Updates"),
    ("ui.settings.appearance", "Appearance"), ("ui.settings.behaviour", "Behaviour"), ("ui.settings.network", "Network"),
    ("ui.settings.folders", "Folders & data"), ("ui.settings.todo", "Upstream General settings still to port"),
    ("ui.home.this_pc", "This computer"), ("ui.home.live_memory", "Live memory"), ("ui.home.connected_device", "Connected device"),
    ("ui.home.clipboard_history", "Clipboard history"), ("ui.home.files_events", "Files & events"), ("ui.home.quick_actions", "Quick actions"),
    ("ui.home.paired_nearby", "Paired & nearby"), ("ui.home.coverage", "Native coverage"), ("ui.home.recent_activity", "Recent activity"),
];

const DE: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Wartung"), ("ui.settings.language", "Sprache"), ("ui.settings.updates", "Updates"),
    ("ui.settings.appearance", "Darstellung"), ("ui.settings.behaviour", "Verhalten"), ("ui.settings.network", "Netzwerk"),
    ("ui.settings.folders", "Ordner & Daten"), ("ui.settings.todo", "Noch zu portierende Upstream-Einstellungen"),
    ("ui.home.this_pc", "Dieser Computer"), ("ui.home.live_memory", "Arbeitsspeicher live"), ("ui.home.connected_device", "Verbundenes Gerät"),
    ("ui.home.clipboard_history", "Zwischenablage-Verlauf"), ("ui.home.files_events", "Dateien & Ereignisse"), ("ui.home.quick_actions", "Schnellaktionen"),
    ("ui.home.paired_nearby", "Gekoppelt & in der Nähe"), ("ui.home.coverage", "Native Abdeckung"), ("ui.home.recent_activity", "Letzte Aktivität"),
];

const ES: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Mantenimiento"), ("ui.settings.language", "Idioma"), ("ui.settings.updates", "Actualizaciones"),
    ("ui.settings.appearance", "Apariencia"), ("ui.settings.behaviour", "Comportamiento"), ("ui.settings.network", "Red"),
    ("ui.settings.folders", "Carpetas y datos"), ("ui.settings.todo", "Ajustes de upstream aún por portar"),
    ("ui.home.this_pc", "Este equipo"), ("ui.home.live_memory", "Memoria en vivo"), ("ui.home.connected_device", "Dispositivo conectado"),
    ("ui.home.clipboard_history", "Historial del portapapeles"), ("ui.home.files_events", "Archivos y eventos"), ("ui.home.quick_actions", "Acciones rápidas"),
    ("ui.home.paired_nearby", "Emparejados y cercanos"), ("ui.home.coverage", "Cobertura nativa"), ("ui.home.recent_activity", "Actividad reciente"),
];

const FR: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Maintenance"), ("ui.settings.language", "Langue"), ("ui.settings.updates", "Mises à jour"),
    ("ui.settings.appearance", "Apparence"), ("ui.settings.behaviour", "Comportement"), ("ui.settings.network", "Réseau"),
    ("ui.settings.folders", "Dossiers et données"), ("ui.settings.todo", "Paramètres upstream restant à porter"),
    ("ui.home.this_pc", "Cet ordinateur"), ("ui.home.live_memory", "Mémoire en direct"), ("ui.home.connected_device", "Appareil connecté"),
    ("ui.home.clipboard_history", "Historique du presse-papiers"), ("ui.home.files_events", "Fichiers et événements"), ("ui.home.quick_actions", "Actions rapides"),
    ("ui.home.paired_nearby", "Associés et à proximité"), ("ui.home.coverage", "Couverture native"), ("ui.home.recent_activity", "Activité récente"),
];

const IT: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Manutenzione"), ("ui.settings.language", "Lingua"), ("ui.settings.updates", "Aggiornamenti"),
    ("ui.settings.appearance", "Aspetto"), ("ui.settings.behaviour", "Comportamento"), ("ui.settings.network", "Rete"),
    ("ui.settings.folders", "Cartelle e dati"), ("ui.settings.todo", "Impostazioni upstream ancora da portare"),
    ("ui.home.this_pc", "Questo computer"), ("ui.home.live_memory", "Memoria in tempo reale"), ("ui.home.connected_device", "Dispositivo connesso"),
    ("ui.home.clipboard_history", "Cronologia appunti"), ("ui.home.files_events", "File ed eventi"), ("ui.home.quick_actions", "Azioni rapide"),
    ("ui.home.paired_nearby", "Associati e vicini"), ("ui.home.coverage", "Copertura nativa"), ("ui.home.recent_activity", "Attività recente"),
];

const PT: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Manutenção"), ("ui.settings.language", "Idioma"), ("ui.settings.updates", "Atualizações"),
    ("ui.settings.appearance", "Aparência"), ("ui.settings.behaviour", "Comportamento"), ("ui.settings.network", "Rede"),
    ("ui.settings.folders", "Pastas e dados"), ("ui.settings.todo", "Configurações do upstream ainda por portar"),
    ("ui.home.this_pc", "Este computador"), ("ui.home.live_memory", "Memória ao vivo"), ("ui.home.connected_device", "Dispositivo conectado"),
    ("ui.home.clipboard_history", "Histórico da área de transferência"), ("ui.home.files_events", "Arquivos e eventos"), ("ui.home.quick_actions", "Ações rápidas"),
    ("ui.home.paired_nearby", "Pareados e próximos"), ("ui.home.coverage", "Cobertura nativa"), ("ui.home.recent_activity", "Atividade recente"),
];

const NL: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Onderhoud"), ("ui.settings.language", "Taal"), ("ui.settings.updates", "Updates"),
    ("ui.settings.appearance", "Weergave"), ("ui.settings.behaviour", "Gedrag"), ("ui.settings.network", "Netwerk"),
    ("ui.settings.folders", "Mappen en gegevens"), ("ui.settings.todo", "Upstream-instellingen nog te porten"),
    ("ui.home.this_pc", "Deze computer"), ("ui.home.live_memory", "Geheugen live"), ("ui.home.connected_device", "Verbonden apparaat"),
    ("ui.home.clipboard_history", "Klembordgeschiedenis"), ("ui.home.files_events", "Bestanden en gebeurtenissen"), ("ui.home.quick_actions", "Snelle acties"),
    ("ui.home.paired_nearby", "Gekoppeld en in de buurt"), ("ui.home.coverage", "Native dekking"), ("ui.home.recent_activity", "Recente activiteit"),
];

const RU: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Обслуживание"), ("ui.settings.language", "Язык"), ("ui.settings.updates", "Обновления"),
    ("ui.settings.appearance", "Внешний вид"), ("ui.settings.behaviour", "Поведение"), ("ui.settings.network", "Сеть"),
    ("ui.settings.folders", "Папки и данные"), ("ui.settings.todo", "Настройки upstream, которые ещё не перенесены"),
    ("ui.home.this_pc", "Этот компьютер"), ("ui.home.live_memory", "Память в реальном времени"), ("ui.home.connected_device", "Подключённое устройство"),
    ("ui.home.clipboard_history", "История буфера обмена"), ("ui.home.files_events", "Файлы и события"), ("ui.home.quick_actions", "Быстрые действия"),
    ("ui.home.paired_nearby", "Сопряжённые и рядом"), ("ui.home.coverage", "Покрытие нативной версии"), ("ui.home.recent_activity", "Последние события"),
];

const TR: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Bakım"), ("ui.settings.language", "Dil"), ("ui.settings.updates", "Güncellemeler"),
    ("ui.settings.appearance", "Görünüm"), ("ui.settings.behaviour", "Davranış"), ("ui.settings.network", "Ağ"),
    ("ui.settings.folders", "Klasörler ve veriler"), ("ui.settings.todo", "Henüz taşınmayan upstream ayarları"),
    ("ui.home.this_pc", "Bu bilgisayar"), ("ui.home.live_memory", "Canlı bellek"), ("ui.home.connected_device", "Bağlı cihaz"),
    ("ui.home.clipboard_history", "Pano geçmişi"), ("ui.home.files_events", "Dosyalar ve olaylar"), ("ui.home.quick_actions", "Hızlı işlemler"),
    ("ui.home.paired_nearby", "Eşleşmiş ve yakında"), ("ui.home.coverage", "Yerel kapsam"), ("ui.home.recent_activity", "Son etkinlik"),
];

const ZH: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "维护"), ("ui.settings.language", "语言"), ("ui.settings.updates", "更新"),
    ("ui.settings.appearance", "外观"), ("ui.settings.behaviour", "行为"), ("ui.settings.network", "网络"),
    ("ui.settings.folders", "文件夹与数据"), ("ui.settings.todo", "尚未移植的上游常规设置"),
    ("ui.home.this_pc", "本机"), ("ui.home.live_memory", "实时内存"), ("ui.home.connected_device", "已连接设备"),
    ("ui.home.clipboard_history", "剪贴板历史"), ("ui.home.files_events", "文件与事件"), ("ui.home.quick_actions", "快捷操作"),
    ("ui.home.paired_nearby", "已配对与附近"), ("ui.home.coverage", "原生覆盖"), ("ui.home.recent_activity", "最近活动"),
];

const JA: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "メンテナンス"), ("ui.settings.language", "言語"), ("ui.settings.updates", "アップデート"),
    ("ui.settings.appearance", "外観"), ("ui.settings.behaviour", "動作"), ("ui.settings.network", "ネットワーク"),
    ("ui.settings.folders", "フォルダーとデータ"), ("ui.settings.todo", "未移植のアップストリーム設定"),
    ("ui.home.this_pc", "このコンピューター"), ("ui.home.live_memory", "メモリ（ライブ）"), ("ui.home.connected_device", "接続中のデバイス"),
    ("ui.home.clipboard_history", "クリップボード履歴"), ("ui.home.files_events", "ファイルとイベント"), ("ui.home.quick_actions", "クイック操作"),
    ("ui.home.paired_nearby", "ペアリング済みと近く"), ("ui.home.coverage", "ネイティブ対応範囲"), ("ui.home.recent_activity", "最近のアクティビティ"),
];

const KO: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "유지 관리"), ("ui.settings.language", "언어"), ("ui.settings.updates", "업데이트"),
    ("ui.settings.appearance", "모양"), ("ui.settings.behaviour", "동작"), ("ui.settings.network", "네트워크"),
    ("ui.settings.folders", "폴더 및 데이터"), ("ui.settings.todo", "아직 이식되지 않은 업스트림 설정"),
    ("ui.home.this_pc", "이 컴퓨터"), ("ui.home.live_memory", "실시간 메모리"), ("ui.home.connected_device", "연결된 기기"),
    ("ui.home.clipboard_history", "클립보드 기록"), ("ui.home.files_events", "파일 및 이벤트"), ("ui.home.quick_actions", "빠른 작업"),
    ("ui.home.paired_nearby", "페어링 및 주변"), ("ui.home.coverage", "네이티브 범위"), ("ui.home.recent_activity", "최근 활동"),
];

const HI: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "रखरखाव"), ("ui.settings.language", "भाषा"), ("ui.settings.updates", "अपडेट"),
    ("ui.settings.appearance", "दिखावट"), ("ui.settings.behaviour", "व्यवहार"), ("ui.settings.network", "नेटवर्क"),
    ("ui.settings.folders", "फ़ोल्डर और डेटा"), ("ui.settings.todo", "अभी पोर्ट किए जाने वाले अपस्ट्रीम सेटिंग्स"),
    ("ui.home.this_pc", "यह कंप्यूटर"), ("ui.home.live_memory", "लाइव मेमोरी"), ("ui.home.connected_device", "जुड़ा डिवाइस"),
    ("ui.home.clipboard_history", "क्लिपबोर्ड इतिहास"), ("ui.home.files_events", "फ़ाइलें और घटनाएँ"), ("ui.home.quick_actions", "त्वरित क्रियाएँ"),
    ("ui.home.paired_nearby", "पेयर किए गए और आसपास"), ("ui.home.coverage", "नेटिव कवरेज"), ("ui.home.recent_activity", "हाल की गतिविधि"),
];

const ID: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Pemeliharaan"), ("ui.settings.language", "Bahasa"), ("ui.settings.updates", "Pembaruan"),
    ("ui.settings.appearance", "Tampilan"), ("ui.settings.behaviour", "Perilaku"), ("ui.settings.network", "Jaringan"),
    ("ui.settings.folders", "Folder & data"), ("ui.settings.todo", "Pengaturan upstream yang belum di-port"),
    ("ui.home.this_pc", "Komputer ini"), ("ui.home.live_memory", "Memori langsung"), ("ui.home.connected_device", "Perangkat terhubung"),
    ("ui.home.clipboard_history", "Riwayat papan klip"), ("ui.home.files_events", "File & peristiwa"), ("ui.home.quick_actions", "Tindakan cepat"),
    ("ui.home.paired_nearby", "Dipasangkan & terdekat"), ("ui.home.coverage", "Cakupan native"), ("ui.home.recent_activity", "Aktivitas terbaru"),
];

const PL: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Konserwacja"), ("ui.settings.language", "Język"), ("ui.settings.updates", "Aktualizacje"),
    ("ui.settings.appearance", "Wygląd"), ("ui.settings.behaviour", "Zachowanie"), ("ui.settings.network", "Sieć"),
    ("ui.settings.folders", "Foldery i dane"), ("ui.settings.todo", "Ustawienia upstream do przeniesienia"),
    ("ui.home.this_pc", "Ten komputer"), ("ui.home.live_memory", "Pamięć na żywo"), ("ui.home.connected_device", "Połączone urządzenie"),
    ("ui.home.clipboard_history", "Historia schowka"), ("ui.home.files_events", "Pliki i zdarzenia"), ("ui.home.quick_actions", "Szybkie akcje"),
    ("ui.home.paired_nearby", "Sparowane i w pobliżu"), ("ui.home.coverage", "Pokrycie natywne"), ("ui.home.recent_activity", "Ostatnia aktywność"),
];

const SV: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Underhåll"), ("ui.settings.language", "Språk"), ("ui.settings.updates", "Uppdateringar"),
    ("ui.settings.appearance", "Utseende"), ("ui.settings.behaviour", "Beteende"), ("ui.settings.network", "Nätverk"),
    ("ui.settings.folders", "Mappar och data"), ("ui.settings.todo", "Upstream-inställningar kvar att portera"),
    ("ui.home.this_pc", "Den här datorn"), ("ui.home.live_memory", "Live-minne"), ("ui.home.connected_device", "Ansluten enhet"),
    ("ui.home.clipboard_history", "Urklipphistorik"), ("ui.home.files_events", "Filer och händelser"), ("ui.home.quick_actions", "Snabbåtgärder"),
    ("ui.home.paired_nearby", "Parkopplade och i närheten"), ("ui.home.coverage", "Inbyggd täckning"), ("ui.home.recent_activity", "Senaste aktivitet"),
];

const UK: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Обслуговування"), ("ui.settings.language", "Мова"), ("ui.settings.updates", "Оновлення"),
    ("ui.settings.appearance", "Вигляд"), ("ui.settings.behaviour", "Поведінка"), ("ui.settings.network", "Мережа"),
    ("ui.settings.folders", "Папки та дані"), ("ui.settings.todo", "Налаштування upstream, які ще не перенесено"),
    ("ui.home.this_pc", "Цей комп'ютер"), ("ui.home.live_memory", "Пам'ять у реальному часі"), ("ui.home.connected_device", "Підключений пристрій"),
    ("ui.home.clipboard_history", "Історія буфера обміну"), ("ui.home.files_events", "Файли та події"), ("ui.home.quick_actions", "Швидкі дії"),
    ("ui.home.paired_nearby", "Сполучені та поруч"), ("ui.home.coverage", "Покриття нативної версії"), ("ui.home.recent_activity", "Останні події"),
];

const VI: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Bảo trì"), ("ui.settings.language", "Ngôn ngữ"), ("ui.settings.updates", "Cập nhật"),
    ("ui.settings.appearance", "Giao diện"), ("ui.settings.behaviour", "Hành vi"), ("ui.settings.network", "Mạng"),
    ("ui.settings.folders", "Thư mục & dữ liệu"), ("ui.settings.todo", "Cài đặt upstream chưa được chuyển"),
    ("ui.home.this_pc", "Máy tính này"), ("ui.home.live_memory", "Bộ nhớ trực tiếp"), ("ui.home.connected_device", "Thiết bị đã kết nối"),
    ("ui.home.clipboard_history", "Lịch sử bộ nhớ tạm"), ("ui.home.files_events", "Tệp & sự kiện"), ("ui.home.quick_actions", "Thao tác nhanh"),
    ("ui.home.paired_nearby", "Đã ghép & gần đây"), ("ui.home.coverage", "Độ phủ bản native"), ("ui.home.recent_activity", "Hoạt động gần đây"),
];

fn table(lang: &str) -> &'static [(&'static str, &'static str)] {
    match lang {
        "de" => DE, "es" => ES, "fr" => FR, "it" => IT, "pt" => PT, "nl" => NL,
        "ru" => RU, "tr" => TR, "zh" => ZH, "ja" => JA, "ko" => KO, "hi" => HI, "id" => ID,
        "pl" => PL, "sv" => SV, "uk" => UK, "vi" => VI,
        _ => EN,
    }
}

/// Translate an in-page label key, falling back to English.
pub fn tr(lang: &str, key: &str) -> &'static str {
    table(lang)
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .or_else(|| EN.iter().find(|(k, _)| *k == key).map(|(_, v)| *v))
        .unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_ui_label() {
        assert_eq!(EN.len(), 17);
        for (code, _) in crate::services::i18n::LANGS {
            let t = table(code);
            assert_eq!(t.len(), 17, "language {code} has {} labels", t.len());
            for (key, _) in EN {
                let v = tr(code, key);
                assert!(!v.is_empty(), "missing {key} for {code}");
                assert!(!v.starts_with("ui."), "untranslated key leaked for {code}");
            }
        }
    }

    #[test]
    fn known_ui_label_translations_and_fallback() {
        assert_eq!(tr("en", "ui.settings.maintenance"), "Maintenance");
        assert_eq!(tr("de", "ui.settings.maintenance"), "Wartung");
        assert_eq!(tr("zh", "ui.home.quick_actions"), "快捷操作");
        assert_eq!(tr("fr", "ui.settings.updates"), "Mises à jour");
        assert_eq!(tr("vi", "ui.home.connected_device"), "Thiết bị đã kết nối");
        assert_eq!(tr("xx", "ui.settings.language"), "Language");
    }
}
