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
    ("ui.keyboard.modifiers", "Modifiers:"),
    ("ui.keyboard.named_keys", "Named keys:"),
    ("ui.keyboard.function_keys", "Function keys:"),
    ("ui.keyboard.keys", "Keys"),
    ("ui.keyboard.type_text", "Type text"),
    ("ui.keyboard.send_text", "Send text"),
    ("ui.keyboard.clear_mods", "Clear modifiers"),
    ("ui.keyboard.text_hint", "Text to type on the other computer…"),
    ("ui.cursor.pointer_map", "Pointer map"),
    ("ui.cursor.share_pointer", "Share pointer position"),
    ("ui.cursor.handoff", "Handoff at edges (experimental)"),
    ("ui.cursor.control_this", "Control this computer"),
    ("ui.cursor.control_other", "Control the other computer"),
    ("ui.cursor.open_screen", "Open Screen"),
    ("ui.cursor.open_routing", "Open Mesh routing"),
    ("ui.cursor.allowed", "Allowed"),
    ("ui.cursor.blocked", "Blocked"),
];

const DE: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Wartung"), ("ui.settings.language", "Sprache"), ("ui.settings.updates", "Updates"),
    ("ui.settings.appearance", "Darstellung"), ("ui.settings.behaviour", "Verhalten"), ("ui.settings.network", "Netzwerk"),
    ("ui.settings.folders", "Ordner & Daten"), ("ui.settings.todo", "Noch zu portierende Upstream-Einstellungen"),
    ("ui.home.this_pc", "Dieser Computer"), ("ui.home.live_memory", "Arbeitsspeicher live"), ("ui.home.connected_device", "Verbundenes Gerät"),
    ("ui.home.clipboard_history", "Zwischenablage-Verlauf"), ("ui.home.files_events", "Dateien & Ereignisse"), ("ui.home.quick_actions", "Schnellaktionen"),
    ("ui.home.paired_nearby", "Gekoppelt & in der Nähe"), ("ui.home.coverage", "Native Abdeckung"), ("ui.home.recent_activity", "Letzte Aktivität"),
    ("ui.keyboard.modifiers", "Modifikatoren:"),
    ("ui.keyboard.named_keys", "Benannte Tasten:"),
    ("ui.keyboard.function_keys", "Funktionstasten:"),
    ("ui.keyboard.keys", "Tasten"),
    ("ui.keyboard.type_text", "Text tippen"),
    ("ui.keyboard.send_text", "Text senden"),
    ("ui.keyboard.clear_mods", "Modifikatoren löschen"),
    ("ui.keyboard.text_hint", "Text für den anderen Computer…"),
    ("ui.cursor.pointer_map", "Zeigerkarte"),
    ("ui.cursor.share_pointer", "Zeigerposition teilen"),
    ("ui.cursor.handoff", "Übergabe an Rändern (experimentell)"),
    ("ui.cursor.control_this", "Diesen Computer steuern"),
    ("ui.cursor.control_other", "Den anderen Computer steuern"),
    ("ui.cursor.open_screen", "Bildschirm öffnen"),
    ("ui.cursor.open_routing", "Mesh-Routing öffnen"),
    ("ui.cursor.allowed", "Erlaubt"),
    ("ui.cursor.blocked", "Blockiert"),
];

const ES: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Mantenimiento"), ("ui.settings.language", "Idioma"), ("ui.settings.updates", "Actualizaciones"),
    ("ui.settings.appearance", "Apariencia"), ("ui.settings.behaviour", "Comportamiento"), ("ui.settings.network", "Red"),
    ("ui.settings.folders", "Carpetas y datos"), ("ui.settings.todo", "Ajustes de upstream aún por portar"),
    ("ui.home.this_pc", "Este equipo"), ("ui.home.live_memory", "Memoria en vivo"), ("ui.home.connected_device", "Dispositivo conectado"),
    ("ui.home.clipboard_history", "Historial del portapapeles"), ("ui.home.files_events", "Archivos y eventos"), ("ui.home.quick_actions", "Acciones rápidas"),
    ("ui.home.paired_nearby", "Emparejados y cercanos"), ("ui.home.coverage", "Cobertura nativa"), ("ui.home.recent_activity", "Actividad reciente"),
    ("ui.keyboard.modifiers", "Modificadores:"),
    ("ui.keyboard.named_keys", "Teclas con nombre:"),
    ("ui.keyboard.function_keys", "Teclas de función:"),
    ("ui.keyboard.keys", "Teclas"),
    ("ui.keyboard.type_text", "Escribir texto"),
    ("ui.keyboard.send_text", "Enviar texto"),
    ("ui.keyboard.clear_mods", "Borrar modificadores"),
    ("ui.keyboard.text_hint", "Texto para escribir en el otro equipo…"),
    ("ui.cursor.pointer_map", "Mapa de punteros"),
    ("ui.cursor.share_pointer", "Compartir posición del puntero"),
    ("ui.cursor.handoff", "Traspaso en bordes (experimental)"),
    ("ui.cursor.control_this", "Controlar este equipo"),
    ("ui.cursor.control_other", "Controlar el otro equipo"),
    ("ui.cursor.open_screen", "Abrir Pantalla"),
    ("ui.cursor.open_routing", "Abrir enrutado de Mesh"),
    ("ui.cursor.allowed", "Permitido"),
    ("ui.cursor.blocked", "Bloqueado"),
];

const FR: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Maintenance"), ("ui.settings.language", "Langue"), ("ui.settings.updates", "Mises à jour"),
    ("ui.settings.appearance", "Apparence"), ("ui.settings.behaviour", "Comportement"), ("ui.settings.network", "Réseau"),
    ("ui.settings.folders", "Dossiers et données"), ("ui.settings.todo", "Paramètres upstream restant à porter"),
    ("ui.home.this_pc", "Cet ordinateur"), ("ui.home.live_memory", "Mémoire en direct"), ("ui.home.connected_device", "Appareil connecté"),
    ("ui.home.clipboard_history", "Historique du presse-papiers"), ("ui.home.files_events", "Fichiers et événements"), ("ui.home.quick_actions", "Actions rapides"),
    ("ui.home.paired_nearby", "Associés et à proximité"), ("ui.home.coverage", "Couverture native"), ("ui.home.recent_activity", "Activité récente"),
    ("ui.keyboard.modifiers", "Modificateurs :"),
    ("ui.keyboard.named_keys", "Touches nommées :"),
    ("ui.keyboard.function_keys", "Touches de fonction :"),
    ("ui.keyboard.keys", "Touches"),
    ("ui.keyboard.type_text", "Saisir du texte"),
    ("ui.keyboard.send_text", "Envoyer le texte"),
    ("ui.keyboard.clear_mods", "Effacer les modificateurs"),
    ("ui.keyboard.text_hint", "Texte à saisir sur l'autre ordinateur…"),
    ("ui.cursor.pointer_map", "Carte des pointeurs"),
    ("ui.cursor.share_pointer", "Partager la position du pointeur"),
    ("ui.cursor.handoff", "Passage aux bords (expérimental)"),
    ("ui.cursor.control_this", "Contrôler cet ordinateur"),
    ("ui.cursor.control_other", "Contrôler l'autre ordinateur"),
    ("ui.cursor.open_screen", "Ouvrir Écran"),
    ("ui.cursor.open_routing", "Ouvrir le routage Mesh"),
    ("ui.cursor.allowed", "Autorisé"),
    ("ui.cursor.blocked", "Bloqué"),
];

const IT: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Manutenzione"), ("ui.settings.language", "Lingua"), ("ui.settings.updates", "Aggiornamenti"),
    ("ui.settings.appearance", "Aspetto"), ("ui.settings.behaviour", "Comportamento"), ("ui.settings.network", "Rete"),
    ("ui.settings.folders", "Cartelle e dati"), ("ui.settings.todo", "Impostazioni upstream ancora da portare"),
    ("ui.home.this_pc", "Questo computer"), ("ui.home.live_memory", "Memoria in tempo reale"), ("ui.home.connected_device", "Dispositivo connesso"),
    ("ui.home.clipboard_history", "Cronologia appunti"), ("ui.home.files_events", "File ed eventi"), ("ui.home.quick_actions", "Azioni rapide"),
    ("ui.home.paired_nearby", "Associati e vicini"), ("ui.home.coverage", "Copertura nativa"), ("ui.home.recent_activity", "Attività recente"),
    ("ui.keyboard.modifiers", "Modificatori:"),
    ("ui.keyboard.named_keys", "Tasti con nome:"),
    ("ui.keyboard.function_keys", "Tasti funzione:"),
    ("ui.keyboard.keys", "Tasti"),
    ("ui.keyboard.type_text", "Digita testo"),
    ("ui.keyboard.send_text", "Invia testo"),
    ("ui.keyboard.clear_mods", "Cancella modificatori"),
    ("ui.keyboard.text_hint", "Testo da digitare sull'altro computer…"),
    ("ui.cursor.pointer_map", "Mappa puntatori"),
    ("ui.cursor.share_pointer", "Condividi posizione puntatore"),
    ("ui.cursor.handoff", "Passaggio ai bordi (sperimentale)"),
    ("ui.cursor.control_this", "Controlla questo computer"),
    ("ui.cursor.control_other", "Controlla l'altro computer"),
    ("ui.cursor.open_screen", "Apri Schermo"),
    ("ui.cursor.open_routing", "Apri routing Mesh"),
    ("ui.cursor.allowed", "Consentito"),
    ("ui.cursor.blocked", "Bloccato"),
];

const PT: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Manutenção"), ("ui.settings.language", "Idioma"), ("ui.settings.updates", "Atualizações"),
    ("ui.settings.appearance", "Aparência"), ("ui.settings.behaviour", "Comportamento"), ("ui.settings.network", "Rede"),
    ("ui.settings.folders", "Pastas e dados"), ("ui.settings.todo", "Configurações do upstream ainda por portar"),
    ("ui.home.this_pc", "Este computador"), ("ui.home.live_memory", "Memória ao vivo"), ("ui.home.connected_device", "Dispositivo conectado"),
    ("ui.home.clipboard_history", "Histórico da área de transferência"), ("ui.home.files_events", "Arquivos e eventos"), ("ui.home.quick_actions", "Ações rápidas"),
    ("ui.home.paired_nearby", "Pareados e próximos"), ("ui.home.coverage", "Cobertura nativa"), ("ui.home.recent_activity", "Atividade recente"),
    ("ui.keyboard.modifiers", "Modificadores:"),
    ("ui.keyboard.named_keys", "Teclas nomeadas:"),
    ("ui.keyboard.function_keys", "Teclas de função:"),
    ("ui.keyboard.keys", "Teclas"),
    ("ui.keyboard.type_text", "Digitar texto"),
    ("ui.keyboard.send_text", "Enviar texto"),
    ("ui.keyboard.clear_mods", "Limpar modificadores"),
    ("ui.keyboard.text_hint", "Texto para digitar no outro computador…"),
    ("ui.cursor.pointer_map", "Mapa de ponteiros"),
    ("ui.cursor.share_pointer", "Compartilhar posição do ponteiro"),
    ("ui.cursor.handoff", "Passagem nas bordas (experimental)"),
    ("ui.cursor.control_this", "Controlar este computador"),
    ("ui.cursor.control_other", "Controlar o outro computador"),
    ("ui.cursor.open_screen", "Abrir Tela"),
    ("ui.cursor.open_routing", "Abrir roteamento do Mesh"),
    ("ui.cursor.allowed", "Permitido"),
    ("ui.cursor.blocked", "Bloqueado"),
];

const NL: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Onderhoud"), ("ui.settings.language", "Taal"), ("ui.settings.updates", "Updates"),
    ("ui.settings.appearance", "Weergave"), ("ui.settings.behaviour", "Gedrag"), ("ui.settings.network", "Netwerk"),
    ("ui.settings.folders", "Mappen en gegevens"), ("ui.settings.todo", "Upstream-instellingen nog te porten"),
    ("ui.home.this_pc", "Deze computer"), ("ui.home.live_memory", "Geheugen live"), ("ui.home.connected_device", "Verbonden apparaat"),
    ("ui.home.clipboard_history", "Klembordgeschiedenis"), ("ui.home.files_events", "Bestanden en gebeurtenissen"), ("ui.home.quick_actions", "Snelle acties"),
    ("ui.home.paired_nearby", "Gekoppeld en in de buurt"), ("ui.home.coverage", "Native dekking"), ("ui.home.recent_activity", "Recente activiteit"),
    ("ui.keyboard.modifiers", "Modificatietoetsen:"),
    ("ui.keyboard.named_keys", "Benoemde toetsen:"),
    ("ui.keyboard.function_keys", "Functietoetsen:"),
    ("ui.keyboard.keys", "Toetsen"),
    ("ui.keyboard.type_text", "Tekst typen"),
    ("ui.keyboard.send_text", "Tekst verzenden"),
    ("ui.keyboard.clear_mods", "Modificatietoetsen wissen"),
    ("ui.keyboard.text_hint", "Tekst om op de andere computer te typen…"),
    ("ui.cursor.pointer_map", "Aanwijzerkaart"),
    ("ui.cursor.share_pointer", "Aanwijzerpositie delen"),
    ("ui.cursor.handoff", "Wissel bij randen (experimenteel)"),
    ("ui.cursor.control_this", "Deze computer bedienen"),
    ("ui.cursor.control_other", "De andere computer bedienen"),
    ("ui.cursor.open_screen", "Scherm openen"),
    ("ui.cursor.open_routing", "Mesh-routering openen"),
    ("ui.cursor.allowed", "Toegestaan"),
    ("ui.cursor.blocked", "Geblokkeerd"),
];

const RU: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Обслуживание"), ("ui.settings.language", "Язык"), ("ui.settings.updates", "Обновления"),
    ("ui.settings.appearance", "Внешний вид"), ("ui.settings.behaviour", "Поведение"), ("ui.settings.network", "Сеть"),
    ("ui.settings.folders", "Папки и данные"), ("ui.settings.todo", "Настройки upstream, которые ещё не перенесены"),
    ("ui.home.this_pc", "Этот компьютер"), ("ui.home.live_memory", "Память в реальном времени"), ("ui.home.connected_device", "Подключённое устройство"),
    ("ui.home.clipboard_history", "История буфера обмена"), ("ui.home.files_events", "Файлы и события"), ("ui.home.quick_actions", "Быстрые действия"),
    ("ui.home.paired_nearby", "Сопряжённые и рядом"), ("ui.home.coverage", "Покрытие нативной версии"), ("ui.home.recent_activity", "Последние события"),
    ("ui.keyboard.modifiers", "Модификаторы:"),
    ("ui.keyboard.named_keys", "Именованные клавиши:"),
    ("ui.keyboard.function_keys", "Функциональные клавиши:"),
    ("ui.keyboard.keys", "Клавиши"),
    ("ui.keyboard.type_text", "Ввод текста"),
    ("ui.keyboard.send_text", "Отправить текст"),
    ("ui.keyboard.clear_mods", "Сбросить модификаторы"),
    ("ui.keyboard.text_hint", "Текст для ввода на другом компьютере…"),
    ("ui.cursor.pointer_map", "Карта указателей"),
    ("ui.cursor.share_pointer", "Делиться позицией указателя"),
    ("ui.cursor.handoff", "Передача на краях (экспериментально)"),
    ("ui.cursor.control_this", "Управление этим компьютером"),
    ("ui.cursor.control_other", "Управление другим компьютером"),
    ("ui.cursor.open_screen", "Открыть «Экран»"),
    ("ui.cursor.open_routing", "Открыть маршрутизацию Mesh"),
    ("ui.cursor.allowed", "Разрешено"),
    ("ui.cursor.blocked", "Заблокировано"),
];

const TR: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Bakım"), ("ui.settings.language", "Dil"), ("ui.settings.updates", "Güncellemeler"),
    ("ui.settings.appearance", "Görünüm"), ("ui.settings.behaviour", "Davranış"), ("ui.settings.network", "Ağ"),
    ("ui.settings.folders", "Klasörler ve veriler"), ("ui.settings.todo", "Henüz taşınmayan upstream ayarları"),
    ("ui.home.this_pc", "Bu bilgisayar"), ("ui.home.live_memory", "Canlı bellek"), ("ui.home.connected_device", "Bağlı cihaz"),
    ("ui.home.clipboard_history", "Pano geçmişi"), ("ui.home.files_events", "Dosyalar ve olaylar"), ("ui.home.quick_actions", "Hızlı işlemler"),
    ("ui.home.paired_nearby", "Eşleşmiş ve yakında"), ("ui.home.coverage", "Yerel kapsam"), ("ui.home.recent_activity", "Son etkinlik"),
    ("ui.keyboard.modifiers", "Değiştiriciler:"),
    ("ui.keyboard.named_keys", "Adlandırılmış tuşlar:"),
    ("ui.keyboard.function_keys", "İşlev tuşları:"),
    ("ui.keyboard.keys", "Tuşlar"),
    ("ui.keyboard.type_text", "Metin yaz"),
    ("ui.keyboard.send_text", "Metni gönder"),
    ("ui.keyboard.clear_mods", "Değiştiricileri temizle"),
    ("ui.keyboard.text_hint", "Diğer bilgisayarda yazılacak metin…"),
    ("ui.cursor.pointer_map", "İşaretçi haritası"),
    ("ui.cursor.share_pointer", "İşaretçi konumunu paylaş"),
    ("ui.cursor.handoff", "Kenarlarda devir (deneysel)"),
    ("ui.cursor.control_this", "Bu bilgisayarı kontrol et"),
    ("ui.cursor.control_other", "Diğer bilgisayarı kontrol et"),
    ("ui.cursor.open_screen", "Ekranı aç"),
    ("ui.cursor.open_routing", "Mesh yönlendirmesini aç"),
    ("ui.cursor.allowed", "İzin verildi"),
    ("ui.cursor.blocked", "Engellendi"),
];

const ZH: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "维护"), ("ui.settings.language", "语言"), ("ui.settings.updates", "更新"),
    ("ui.settings.appearance", "外观"), ("ui.settings.behaviour", "行为"), ("ui.settings.network", "网络"),
    ("ui.settings.folders", "文件夹与数据"), ("ui.settings.todo", "尚未移植的上游常规设置"),
    ("ui.home.this_pc", "本机"), ("ui.home.live_memory", "实时内存"), ("ui.home.connected_device", "已连接设备"),
    ("ui.home.clipboard_history", "剪贴板历史"), ("ui.home.files_events", "文件与事件"), ("ui.home.quick_actions", "快捷操作"),
    ("ui.home.paired_nearby", "已配对与附近"), ("ui.home.coverage", "原生覆盖"), ("ui.home.recent_activity", "最近活动"),
    ("ui.keyboard.modifiers", "修饰键："),
    ("ui.keyboard.named_keys", "命名按键："),
    ("ui.keyboard.function_keys", "功能键："),
    ("ui.keyboard.keys", "按键"),
    ("ui.keyboard.type_text", "输入文字"),
    ("ui.keyboard.send_text", "发送文字"),
    ("ui.keyboard.clear_mods", "清除修饰键"),
    ("ui.keyboard.text_hint", "要在另一台电脑上输入的文字…"),
    ("ui.cursor.pointer_map", "指针地图"),
    ("ui.cursor.share_pointer", "共享指针位置"),
    ("ui.cursor.handoff", "边缘移交（实验性）"),
    ("ui.cursor.control_this", "控制本机"),
    ("ui.cursor.control_other", "控制另一台电脑"),
    ("ui.cursor.open_screen", "打开屏幕"),
    ("ui.cursor.open_routing", "打开 Mesh 路由"),
    ("ui.cursor.allowed", "已允许"),
    ("ui.cursor.blocked", "已阻止"),
];

const JA: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "メンテナンス"), ("ui.settings.language", "言語"), ("ui.settings.updates", "アップデート"),
    ("ui.settings.appearance", "外観"), ("ui.settings.behaviour", "動作"), ("ui.settings.network", "ネットワーク"),
    ("ui.settings.folders", "フォルダーとデータ"), ("ui.settings.todo", "未移植のアップストリーム設定"),
    ("ui.home.this_pc", "このコンピューター"), ("ui.home.live_memory", "メモリ（ライブ）"), ("ui.home.connected_device", "接続中のデバイス"),
    ("ui.home.clipboard_history", "クリップボード履歴"), ("ui.home.files_events", "ファイルとイベント"), ("ui.home.quick_actions", "クイック操作"),
    ("ui.home.paired_nearby", "ペアリング済みと近く"), ("ui.home.coverage", "ネイティブ対応範囲"), ("ui.home.recent_activity", "最近のアクティビティ"),
    ("ui.keyboard.modifiers", "修飾キー:"),
    ("ui.keyboard.named_keys", "名前付きキー:"),
    ("ui.keyboard.function_keys", "ファンクションキー:"),
    ("ui.keyboard.keys", "キー"),
    ("ui.keyboard.type_text", "テキスト入力"),
    ("ui.keyboard.send_text", "テキストを送信"),
    ("ui.keyboard.clear_mods", "修飾キーをクリア"),
    ("ui.keyboard.text_hint", "もう一方のコンピューターに入力するテキスト…"),
    ("ui.cursor.pointer_map", "ポインター マップ"),
    ("ui.cursor.share_pointer", "ポインター位置を共有"),
    ("ui.cursor.handoff", "端での引き継ぎ（実験的）"),
    ("ui.cursor.control_this", "このコンピューターを操作"),
    ("ui.cursor.control_other", "もう一方のコンピューターを操作"),
    ("ui.cursor.open_screen", "画面を開く"),
    ("ui.cursor.open_routing", "Mesh ルーティングを開く"),
    ("ui.cursor.allowed", "許可済み"),
    ("ui.cursor.blocked", "ブロック中"),
];

const KO: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "유지 관리"), ("ui.settings.language", "언어"), ("ui.settings.updates", "업데이트"),
    ("ui.settings.appearance", "모양"), ("ui.settings.behaviour", "동작"), ("ui.settings.network", "네트워크"),
    ("ui.settings.folders", "폴더 및 데이터"), ("ui.settings.todo", "아직 이식되지 않은 업스트림 설정"),
    ("ui.home.this_pc", "이 컴퓨터"), ("ui.home.live_memory", "실시간 메모리"), ("ui.home.connected_device", "연결된 기기"),
    ("ui.home.clipboard_history", "클립보드 기록"), ("ui.home.files_events", "파일 및 이벤트"), ("ui.home.quick_actions", "빠른 작업"),
    ("ui.home.paired_nearby", "페어링 및 주변"), ("ui.home.coverage", "네이티브 범위"), ("ui.home.recent_activity", "최근 활동"),
    ("ui.keyboard.modifiers", "보조 키:"),
    ("ui.keyboard.named_keys", "이름 있는 키:"),
    ("ui.keyboard.function_keys", "기능 키:"),
    ("ui.keyboard.keys", "키"),
    ("ui.keyboard.type_text", "텍스트 입력"),
    ("ui.keyboard.send_text", "텍스트 보내기"),
    ("ui.keyboard.clear_mods", "보조 키 지우기"),
    ("ui.keyboard.text_hint", "다른 컴퓨터에 입력할 텍스트…"),
    ("ui.cursor.pointer_map", "포인터 맵"),
    ("ui.cursor.share_pointer", "포인터 위치 공유"),
    ("ui.cursor.handoff", "가장자리에서 넘기기(실험적)"),
    ("ui.cursor.control_this", "이 컴퓨터 제어"),
    ("ui.cursor.control_other", "다른 컴퓨터 제어"),
    ("ui.cursor.open_screen", "화면 열기"),
    ("ui.cursor.open_routing", "Mesh 라우팅 열기"),
    ("ui.cursor.allowed", "허용됨"),
    ("ui.cursor.blocked", "차단됨"),
];

const HI: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "रखरखाव"), ("ui.settings.language", "भाषा"), ("ui.settings.updates", "अपडेट"),
    ("ui.settings.appearance", "दिखावट"), ("ui.settings.behaviour", "व्यवहार"), ("ui.settings.network", "नेटवर्क"),
    ("ui.settings.folders", "फ़ोल्डर और डेटा"), ("ui.settings.todo", "अभी पोर्ट किए जाने वाले अपस्ट्रीम सेटिंग्स"),
    ("ui.home.this_pc", "यह कंप्यूटर"), ("ui.home.live_memory", "लाइव मेमोरी"), ("ui.home.connected_device", "जुड़ा डिवाइस"),
    ("ui.home.clipboard_history", "क्लिपबोर्ड इतिहास"), ("ui.home.files_events", "फ़ाइलें और घटनाएँ"), ("ui.home.quick_actions", "त्वरित क्रियाएँ"),
    ("ui.home.paired_nearby", "पेयर किए गए और आसपास"), ("ui.home.coverage", "नेटिव कवरेज"), ("ui.home.recent_activity", "हाल की गतिविधि"),
    ("ui.keyboard.modifiers", "मॉडिफ़ायर:"),
    ("ui.keyboard.named_keys", "नामित कुंजियाँ:"),
    ("ui.keyboard.function_keys", "फ़ंक्शन कुंजियाँ:"),
    ("ui.keyboard.keys", "कुंजियाँ"),
    ("ui.keyboard.type_text", "टेक्स्ट टाइप करें"),
    ("ui.keyboard.send_text", "टेक्स्ट भेजें"),
    ("ui.keyboard.clear_mods", "मॉडिफ़ायर साफ़ करें"),
    ("ui.keyboard.text_hint", "दूसरे कंप्यूटर पर टाइप करने के लिए टेक्स्ट…"),
    ("ui.cursor.pointer_map", "पॉइंटर मैप"),
    ("ui.cursor.share_pointer", "पॉइंटर स्थिति साझा करें"),
    ("ui.cursor.handoff", "किनारों पर हैंडऑफ़ (प्रयोगात्मक)"),
    ("ui.cursor.control_this", "इस कंप्यूटर को नियंत्रित करें"),
    ("ui.cursor.control_other", "दूसरे कंप्यूटर को नियंत्रित करें"),
    ("ui.cursor.open_screen", "स्क्रीन खोलें"),
    ("ui.cursor.open_routing", "Mesh रूटिंग खोलें"),
    ("ui.cursor.allowed", "अनुमति है"),
    ("ui.cursor.blocked", "अवरुद्ध"),
];

const ID: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Pemeliharaan"), ("ui.settings.language", "Bahasa"), ("ui.settings.updates", "Pembaruan"),
    ("ui.settings.appearance", "Tampilan"), ("ui.settings.behaviour", "Perilaku"), ("ui.settings.network", "Jaringan"),
    ("ui.settings.folders", "Folder & data"), ("ui.settings.todo", "Pengaturan upstream yang belum di-port"),
    ("ui.home.this_pc", "Komputer ini"), ("ui.home.live_memory", "Memori langsung"), ("ui.home.connected_device", "Perangkat terhubung"),
    ("ui.home.clipboard_history", "Riwayat papan klip"), ("ui.home.files_events", "File & peristiwa"), ("ui.home.quick_actions", "Tindakan cepat"),
    ("ui.home.paired_nearby", "Dipasangkan & terdekat"), ("ui.home.coverage", "Cakupan native"), ("ui.home.recent_activity", "Aktivitas terbaru"),
    ("ui.keyboard.modifiers", "Pengubah:"),
    ("ui.keyboard.named_keys", "Tombol bernama:"),
    ("ui.keyboard.function_keys", "Tombol fungsi:"),
    ("ui.keyboard.keys", "Tombol"),
    ("ui.keyboard.type_text", "Ketik teks"),
    ("ui.keyboard.send_text", "Kirim teks"),
    ("ui.keyboard.clear_mods", "Hapus pengubah"),
    ("ui.keyboard.text_hint", "Teks untuk diketik di komputer lain…"),
    ("ui.cursor.pointer_map", "Peta penunjuk"),
    ("ui.cursor.share_pointer", "Bagikan posisi penunjuk"),
    ("ui.cursor.handoff", "Serah terima di tepi (eksperimental)"),
    ("ui.cursor.control_this", "Kendalikan komputer ini"),
    ("ui.cursor.control_other", "Kendalikan komputer lain"),
    ("ui.cursor.open_screen", "Buka Layar"),
    ("ui.cursor.open_routing", "Buka perutean Mesh"),
    ("ui.cursor.allowed", "Diizinkan"),
    ("ui.cursor.blocked", "Diblokir"),
];

const PL: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Konserwacja"), ("ui.settings.language", "Język"), ("ui.settings.updates", "Aktualizacje"),
    ("ui.settings.appearance", "Wygląd"), ("ui.settings.behaviour", "Zachowanie"), ("ui.settings.network", "Sieć"),
    ("ui.settings.folders", "Foldery i dane"), ("ui.settings.todo", "Ustawienia upstream do przeniesienia"),
    ("ui.home.this_pc", "Ten komputer"), ("ui.home.live_memory", "Pamięć na żywo"), ("ui.home.connected_device", "Połączone urządzenie"),
    ("ui.home.clipboard_history", "Historia schowka"), ("ui.home.files_events", "Pliki i zdarzenia"), ("ui.home.quick_actions", "Szybkie akcje"),
    ("ui.home.paired_nearby", "Sparowane i w pobliżu"), ("ui.home.coverage", "Pokrycie natywne"), ("ui.home.recent_activity", "Ostatnia aktywność"),
    ("ui.keyboard.modifiers", "Modyfikatory:"),
    ("ui.keyboard.named_keys", "Klawisze nazwane:"),
    ("ui.keyboard.function_keys", "Klawisze funkcyjne:"),
    ("ui.keyboard.keys", "Klawisze"),
    ("ui.keyboard.type_text", "Wpisz tekst"),
    ("ui.keyboard.send_text", "Wyślij tekst"),
    ("ui.keyboard.clear_mods", "Wyczyść modyfikatory"),
    ("ui.keyboard.text_hint", "Tekst do wpisania na drugim komputerze…"),
    ("ui.cursor.pointer_map", "Mapa wskaźników"),
    ("ui.cursor.share_pointer", "Udostępniaj pozycję wskaźnika"),
    ("ui.cursor.handoff", "Przekazywanie na krawędziach (eksperymentalne)"),
    ("ui.cursor.control_this", "Sterowanie tym komputerem"),
    ("ui.cursor.control_other", "Sterowanie drugim komputerem"),
    ("ui.cursor.open_screen", "Otwórz Ekran"),
    ("ui.cursor.open_routing", "Otwórz trasowanie Mesh"),
    ("ui.cursor.allowed", "Zezwolono"),
    ("ui.cursor.blocked", "Zablokowano"),
];

const SV: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Underhåll"), ("ui.settings.language", "Språk"), ("ui.settings.updates", "Uppdateringar"),
    ("ui.settings.appearance", "Utseende"), ("ui.settings.behaviour", "Beteende"), ("ui.settings.network", "Nätverk"),
    ("ui.settings.folders", "Mappar och data"), ("ui.settings.todo", "Upstream-inställningar kvar att portera"),
    ("ui.home.this_pc", "Den här datorn"), ("ui.home.live_memory", "Live-minne"), ("ui.home.connected_device", "Ansluten enhet"),
    ("ui.home.clipboard_history", "Urklipphistorik"), ("ui.home.files_events", "Filer och händelser"), ("ui.home.quick_actions", "Snabbåtgärder"),
    ("ui.home.paired_nearby", "Parkopplade och i närheten"), ("ui.home.coverage", "Inbyggd täckning"), ("ui.home.recent_activity", "Senaste aktivitet"),
    ("ui.keyboard.modifiers", "Modifieringstangenter:"),
    ("ui.keyboard.named_keys", "Namngivna tangenter:"),
    ("ui.keyboard.function_keys", "Funktionstangenter:"),
    ("ui.keyboard.keys", "Tangenter"),
    ("ui.keyboard.type_text", "Skriv text"),
    ("ui.keyboard.send_text", "Skicka text"),
    ("ui.keyboard.clear_mods", "Rensa modifieringstangenter"),
    ("ui.keyboard.text_hint", "Text att skriva på den andra datorn…"),
    ("ui.cursor.pointer_map", "Pekarkarta"),
    ("ui.cursor.share_pointer", "Dela pekarens position"),
    ("ui.cursor.handoff", "Överlämning vid kanter (experimentell)"),
    ("ui.cursor.control_this", "Styr den här datorn"),
    ("ui.cursor.control_other", "Styr den andra datorn"),
    ("ui.cursor.open_screen", "Öppna Skärm"),
    ("ui.cursor.open_routing", "Öppna Mesh-routning"),
    ("ui.cursor.allowed", "Tillåtet"),
    ("ui.cursor.blocked", "Blockerat"),
];

const UK: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Обслуговування"), ("ui.settings.language", "Мова"), ("ui.settings.updates", "Оновлення"),
    ("ui.settings.appearance", "Вигляд"), ("ui.settings.behaviour", "Поведінка"), ("ui.settings.network", "Мережа"),
    ("ui.settings.folders", "Папки та дані"), ("ui.settings.todo", "Налаштування upstream, які ще не перенесено"),
    ("ui.home.this_pc", "Цей комп'ютер"), ("ui.home.live_memory", "Пам'ять у реальному часі"), ("ui.home.connected_device", "Підключений пристрій"),
    ("ui.home.clipboard_history", "Історія буфера обміну"), ("ui.home.files_events", "Файли та події"), ("ui.home.quick_actions", "Швидкі дії"),
    ("ui.home.paired_nearby", "Сполучені та поруч"), ("ui.home.coverage", "Покриття нативної версії"), ("ui.home.recent_activity", "Останні події"),
    ("ui.keyboard.modifiers", "Модифікатори:"),
    ("ui.keyboard.named_keys", "Іменовані клавіші:"),
    ("ui.keyboard.function_keys", "Функціональні клавіші:"),
    ("ui.keyboard.keys", "Клавіші"),
    ("ui.keyboard.type_text", "Введення тексту"),
    ("ui.keyboard.send_text", "Надіслати текст"),
    ("ui.keyboard.clear_mods", "Скинути модифікатори"),
    ("ui.keyboard.text_hint", "Текст для введення на іншому комп'ютері…"),
    ("ui.cursor.pointer_map", "Карта вказівників"),
    ("ui.cursor.share_pointer", "Ділитися позицією вказівника"),
    ("ui.cursor.handoff", "Передача на краях (експериментально)"),
    ("ui.cursor.control_this", "Керування цим комп'ютером"),
    ("ui.cursor.control_other", "Керування іншим комп'ютером"),
    ("ui.cursor.open_screen", "Відкрити «Екран»"),
    ("ui.cursor.open_routing", "Відкрити маршрутизацію Mesh"),
    ("ui.cursor.allowed", "Дозволено"),
    ("ui.cursor.blocked", "Заблоковано"),
];

const VI: &[(&str, &str)] = table![
    ("ui.settings.maintenance", "Bảo trì"), ("ui.settings.language", "Ngôn ngữ"), ("ui.settings.updates", "Cập nhật"),
    ("ui.settings.appearance", "Giao diện"), ("ui.settings.behaviour", "Hành vi"), ("ui.settings.network", "Mạng"),
    ("ui.settings.folders", "Thư mục & dữ liệu"), ("ui.settings.todo", "Cài đặt upstream chưa được chuyển"),
    ("ui.home.this_pc", "Máy tính này"), ("ui.home.live_memory", "Bộ nhớ trực tiếp"), ("ui.home.connected_device", "Thiết bị đã kết nối"),
    ("ui.home.clipboard_history", "Lịch sử bộ nhớ tạm"), ("ui.home.files_events", "Tệp & sự kiện"), ("ui.home.quick_actions", "Thao tác nhanh"),
    ("ui.home.paired_nearby", "Đã ghép & gần đây"), ("ui.home.coverage", "Độ phủ bản native"), ("ui.home.recent_activity", "Hoạt động gần đây"),
    ("ui.keyboard.modifiers", "Phím bổ trợ:"),
    ("ui.keyboard.named_keys", "Phím có tên:"),
    ("ui.keyboard.function_keys", "Phím chức năng:"),
    ("ui.keyboard.keys", "Phím"),
    ("ui.keyboard.type_text", "Nhập văn bản"),
    ("ui.keyboard.send_text", "Gửi văn bản"),
    ("ui.keyboard.clear_mods", "Xóa phím bổ trợ"),
    ("ui.keyboard.text_hint", "Văn bản để nhập trên máy kia…"),
    ("ui.cursor.pointer_map", "Bản đồ con trỏ"),
    ("ui.cursor.share_pointer", "Chia sẻ vị trí con trỏ"),
    ("ui.cursor.handoff", "Chuyển giao ở mép (thử nghiệm)"),
    ("ui.cursor.control_this", "Điều khiển máy này"),
    ("ui.cursor.control_other", "Điều khiển máy kia"),
    ("ui.cursor.open_screen", "Mở Màn hình"),
    ("ui.cursor.open_routing", "Mở định tuyến Mesh"),
    ("ui.cursor.allowed", "Đã cho phép"),
    ("ui.cursor.blocked", "Đã chặn"),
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
        assert_eq!(EN.len(), 34);
        for (code, _) in crate::services::i18n::LANGS {
            let t = table(code);
            assert_eq!(t.len(), 34, "language {code} has {} labels", t.len());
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
        assert_eq!(tr("de", "ui.keyboard.modifiers"), "Modifikatoren:");
        assert_eq!(tr("zh", "ui.keyboard.type_text"), "输入文字");
        assert_eq!(tr("fr", "ui.keyboard.send_text"), "Envoyer le texte");
        assert_eq!(tr("vi", "ui.keyboard.keys"), "Phím");
        assert_eq!(tr("de", "ui.cursor.pointer_map"), "Zeigerkarte");
        assert_eq!(tr("zh", "ui.cursor.control_this"), "控制本机");
        assert_eq!(tr("fr", "ui.cursor.handoff"), "Passage aux bords (expérimental)");
    }
}
