// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Localisation groundwork: language list + translated navigation groups and page titles.
// Upstream ships 18 languages for the whole UI; the native port translates navigation
// and page titles in all 18 languages, with the rest of the interface still in English.
use crate::pages::Page;

pub const LANGS: &[(&str, &str)] = &[
    ("en", "English"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("fr", "Français"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("nl", "Nederlands"),
    ("ru", "Русский"),
    ("tr", "Türkçe"),
    ("zh", "中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
    ("hi", "हिन्दी"),
    ("id", "Bahasa Indonesia"),
    ("pl", "Polski"),
    ("sv", "Svenska"),
    ("uk", "Українська"),
    ("vi", "Tiếng Việt"),
];

macro_rules! table {
    ($(($k:literal, $v:literal)),* $(,)?) => { &[$(($k, $v)),*] };
}

const EN: &[(&str, &str)] = table![
    ("nav.start", "Start"), ("nav.devices", "Devices"), ("nav.screen", "Screen & Input"),
    ("nav.share", "Share"), ("nav.webmesh", "Web & Mesh"), ("nav.system", "System"),
    ("page.home", "Home"), ("page.connection", "Connection"), ("page.explore", "Explore"),
    ("page.devices", "Devices"), ("page.phone", "Phone"), ("page.drop", "Drop"),
    ("page.screen", "Screen"), ("page.clipboard", "Clipboard"), ("page.files", "File Sharing"),
    ("page.notifications", "Notifications"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Local API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Roadmap"), ("page.debug", "Diagnostics"),
    ("page.general", "Settings"), ("page.about", "About"),
    ("page.deck", "Deck"),
    ("page.cursor", "Cursor & Input"),
    ("page.keyboard", "Keyboard"),
    ("page.activity", "Activity"),
    ("page.overview", "Overview"),
    ("page.pfiles", "Phone Files"),
    ("page.meshmgr", "Mesh manager"),
    ("page.remote", "Remote"),
    ("page.media", "Photos"),
    ("page.papps", "Apps"),
    ("page.mirror", "Mirroring"),
    ("page.apps", "Start Apps"),
    ("page.mount", "Mount"),
    ("page.messages", "Messages"),
    ("page.audio", "Audio"),
    ("page.calls", "Calls"),
    ("page.camera", "Camera & Controller"),
    ("page.fullkvm", "Login & UAC"),
    ("page.biounlock", "Phone unlock"),
    ("page.ancs-home", "iPhone home"),
    ("page.ios-papps", "Share apps"),
    ("page.ios-calls", "iPhone calls"),
    ("page.ios-overview", "iPhone overview"),
    ("page.android-overview", "Android overview"),
    ("page.tv-overview", "TV overview"),
    ("page.ios-mirror", "iPhone mirroring"),
    ("page.ios-messages", "iPhone messages"),
];

const DE: &[(&str, &str)] = table![
    ("nav.start", "Start"), ("nav.devices", "Geräte"), ("nav.screen", "Bildschirm & Eingabe"),
    ("nav.share", "Teilen"), ("nav.webmesh", "Web & Mesh"), ("nav.system", "System"),
    ("page.home", "Start"), ("page.connection", "Verbindung"), ("page.explore", "Entdecken"),
    ("page.devices", "Geräte"), ("page.phone", "Telefon"), ("page.drop", "Drop"),
    ("page.screen", "Bildschirm"), ("page.clipboard", "Zwischenablage"), ("page.files", "Dateifreigabe"),
    ("page.notifications", "Benachrichtigungen"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Lokale API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Roadmap"), ("page.debug", "Diagnose"),
    ("page.general", "Einstellungen"), ("page.about", "Über"),
    ("page.deck", "Deck"),
    ("page.cursor", "Cursor & Eingabe"),
    ("page.keyboard", "Tastatur"),
    ("page.activity", "Aktivität"),
    ("page.overview", "Übersicht"),
    ("page.pfiles", "Telefon-Dateien"),
    ("page.meshmgr", "Mesh-Manager"),
    ("page.remote", "Fernsteuerung"),
    ("page.media", "Fotos"),
    ("page.papps", "Apps"),
    ("page.mirror", "Spiegeln"),
    ("page.apps", "Start-Apps"),
    ("page.mount", "Einbinden"),
    ("page.messages", "Nachrichten"),
    ("page.audio", "Audio"),
    ("page.calls", "Anrufe"),
    ("page.camera", "Kamera & Controller"),
    ("page.fullkvm", "Anmeldung & UAC"),
    ("page.biounlock", "Telefon entsperren"),
    ("page.ancs-home", "iPhone-Startseite"),
    ("page.ios-papps", "Apps teilen"),
    ("page.ios-calls", "iPhone-Anrufe"),
    ("page.ios-overview", "iPhone-Übersicht"),
    ("page.android-overview", "Android-Übersicht"),
    ("page.tv-overview", "TV-Übersicht"),
    ("page.ios-mirror", "iPhone-Spiegelung"),
    ("page.ios-messages", "iPhone-Nachrichten"),
];

const ES: &[(&str, &str)] = table![
    ("nav.start", "Inicio"), ("nav.devices", "Dispositivos"), ("nav.screen", "Pantalla y entrada"),
    ("nav.share", "Compartir"), ("nav.webmesh", "Web y Mesh"), ("nav.system", "Sistema"),
    ("page.home", "Inicio"), ("page.connection", "Conexión"), ("page.explore", "Explorar"),
    ("page.devices", "Dispositivos"), ("page.phone", "Teléfono"), ("page.drop", "Drop"),
    ("page.screen", "Pantalla"), ("page.clipboard", "Portapapeles"), ("page.files", "Compartir archivos"),
    ("page.notifications", "Notificaciones"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "API local"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Hoja de ruta"), ("page.debug", "Diagnóstico"),
    ("page.general", "Ajustes"), ("page.about", "Acerca de"),
    ("page.deck", "Panel"),
    ("page.cursor", "Cursor y entrada"),
    ("page.keyboard", "Teclado"),
    ("page.activity", "Actividad"),
    ("page.overview", "Resumen"),
    ("page.pfiles", "Archivos del teléfono"),
    ("page.meshmgr", "Gestor de malla"),
    ("page.remote", "Remoto"),
    ("page.media", "Fotos"),
    ("page.papps", "Apps"),
    ("page.mirror", "Duplicación"),
    ("page.apps", "Apps de inicio"),
    ("page.mount", "Montar"),
    ("page.messages", "Mensajes"),
    ("page.audio", "Audio"),
    ("page.calls", "Llamadas"),
    ("page.camera", "Cámara y mando"),
    ("page.fullkvm", "Inicio de sesión y UAC"),
    ("page.biounlock", "Desbloqueo del teléfono"),
    ("page.ancs-home", "Inicio del iPhone"),
    ("page.ios-papps", "Compartir apps"),
    ("page.ios-calls", "Llamadas del iPhone"),
    ("page.ios-overview", "Resumen del iPhone"),
    ("page.android-overview", "Resumen de Android"),
    ("page.tv-overview", "Resumen de la TV"),
    ("page.ios-mirror", "Duplicar iPhone"),
    ("page.ios-messages", "Mensajes del iPhone"),
];

const FR: &[(&str, &str)] = table![
    ("nav.start", "Démarrer"), ("nav.devices", "Appareils"), ("nav.screen", "Écran et saisie"),
    ("nav.share", "Partager"), ("nav.webmesh", "Web et Mesh"), ("nav.system", "Système"),
    ("page.home", "Accueil"), ("page.connection", "Connexion"), ("page.explore", "Explorer"),
    ("page.devices", "Appareils"), ("page.phone", "Téléphone"), ("page.drop", "Drop"),
    ("page.screen", "Écran"), ("page.clipboard", "Presse-papiers"), ("page.files", "Partage de fichiers"),
    ("page.notifications", "Notifications"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "API locale"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Feuille de route"), ("page.debug", "Diagnostic"),
    ("page.general", "Paramètres"), ("page.about", "À propos"),
    ("page.deck", "Pupitre"),
    ("page.cursor", "Curseur et saisie"),
    ("page.keyboard", "Clavier"),
    ("page.activity", "Activité"),
    ("page.overview", "Aperçu"),
    ("page.pfiles", "Fichiers du téléphone"),
    ("page.meshmgr", "Gestionnaire de maillage"),
    ("page.remote", "Télécommande"),
    ("page.media", "Photos"),
    ("page.papps", "Applis"),
    ("page.mirror", "Miroir"),
    ("page.apps", "Applis Démarrer"),
    ("page.mount", "Monter"),
    ("page.messages", "Messages"),
    ("page.audio", "Audio"),
    ("page.calls", "Appels"),
    ("page.camera", "Caméra et manette"),
    ("page.fullkvm", "Connexion et UAC"),
    ("page.biounlock", "Déverrouillage du téléphone"),
    ("page.ancs-home", "Accueil iPhone"),
    ("page.ios-papps", "Partager des applis"),
    ("page.ios-calls", "Appels de l'iPhone"),
    ("page.ios-overview", "Vue d'ensemble iPhone"),
    ("page.android-overview", "Vue d'ensemble Android"),
    ("page.tv-overview", "Vue d'ensemble TV"),
    ("page.ios-mirror", "Recopie iPhone"),
    ("page.ios-messages", "Messages de l'iPhone"),
];

const IT: &[(&str, &str)] = table![
    ("nav.start", "Avvio"), ("nav.devices", "Dispositivi"), ("nav.screen", "Schermo e input"),
    ("nav.share", "Condividi"), ("nav.webmesh", "Web e Mesh"), ("nav.system", "Sistema"),
    ("page.home", "Home"), ("page.connection", "Connessione"), ("page.explore", "Esplora"),
    ("page.devices", "Dispositivi"), ("page.phone", "Telefono"), ("page.drop", "Drop"),
    ("page.screen", "Schermo"), ("page.clipboard", "Appunti"), ("page.files", "Condivisione file"),
    ("page.notifications", "Notifiche"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "API locale"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Roadmap"), ("page.debug", "Diagnostica"),
    ("page.general", "Impostazioni"), ("page.about", "Informazioni"),
    ("page.deck", "Pannello"),
    ("page.cursor", "Cursore e input"),
    ("page.keyboard", "Tastiera"),
    ("page.activity", "Attività"),
    ("page.overview", "Panoramica"),
    ("page.pfiles", "File del telefono"),
    ("page.meshmgr", "Gestore mesh"),
    ("page.remote", "Telecomando"),
    ("page.media", "Foto"),
    ("page.papps", "App"),
    ("page.mirror", "Mirroring"),
    ("page.apps", "App Start"),
    ("page.mount", "Monta"),
    ("page.messages", "Messaggi"),
    ("page.audio", "Audio"),
    ("page.calls", "Chiamate"),
    ("page.camera", "Fotocamera e controller"),
    ("page.fullkvm", "Accesso e UAC"),
    ("page.biounlock", "Sblocco del telefono"),
    ("page.ancs-home", "Home iPhone"),
    ("page.ios-papps", "Condividi app"),
    ("page.ios-calls", "Chiamate iPhone"),
    ("page.ios-overview", "Panoramica iPhone"),
    ("page.android-overview", "Panoramica Android"),
    ("page.tv-overview", "Panoramica TV"),
    ("page.ios-mirror", "Mirroring iPhone"),
    ("page.ios-messages", "Messaggi iPhone"),
];

const PT: &[(&str, &str)] = table![
    ("nav.start", "Início"), ("nav.devices", "Dispositivos"), ("nav.screen", "Tela e entrada"),
    ("nav.share", "Compartilhar"), ("nav.webmesh", "Web e Mesh"), ("nav.system", "Sistema"),
    ("page.home", "Início"), ("page.connection", "Conexão"), ("page.explore", "Explorar"),
    ("page.devices", "Dispositivos"), ("page.phone", "Telefone"), ("page.drop", "Drop"),
    ("page.screen", "Tela"), ("page.clipboard", "Área de transferência"), ("page.files", "Compartilhar arquivos"),
    ("page.notifications", "Notificações"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "API local"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Roteiro"), ("page.debug", "Diagnóstico"),
    ("page.general", "Configurações"), ("page.about", "Sobre"),
    ("page.deck", "Painel"),
    ("page.cursor", "Cursor e entrada"),
    ("page.keyboard", "Teclado"),
    ("page.activity", "Atividade"),
    ("page.overview", "Visão geral"),
    ("page.pfiles", "Ficheiros do telemóvel"),
    ("page.meshmgr", "Gestor de malha"),
    ("page.remote", "Controlo remoto"),
    ("page.media", "Fotos"),
    ("page.papps", "Apps"),
    ("page.mirror", "Duplicação"),
    ("page.apps", "Apps Iniciar"),
    ("page.mount", "Montar"),
    ("page.messages", "Mensagens"),
    ("page.audio", "Áudio"),
    ("page.calls", "Chamadas"),
    ("page.camera", "Câmera e controle"),
    ("page.fullkvm", "Logon e UAC"),
    ("page.biounlock", "Desbloqueio do telefone"),
    ("page.ancs-home", "Início do iPhone"),
    ("page.ios-papps", "Compartilhar apps"),
    ("page.ios-calls", "Chamadas do iPhone"),
    ("page.ios-overview", "Visão geral do iPhone"),
    ("page.android-overview", "Visão geral do Android"),
    ("page.tv-overview", "Visão geral da TV"),
    ("page.ios-mirror", "Espelhamento do iPhone"),
    ("page.ios-messages", "Mensagens do iPhone"),
];

const NL: &[(&str, &str)] = table![
    ("nav.start", "Start"), ("nav.devices", "Apparaten"), ("nav.screen", "Scherm en invoer"),
    ("nav.share", "Delen"), ("nav.webmesh", "Web en Mesh"), ("nav.system", "Systeem"),
    ("page.home", "Start"), ("page.connection", "Verbinding"), ("page.explore", "Verkennen"),
    ("page.devices", "Apparaten"), ("page.phone", "Telefoon"), ("page.drop", "Drop"),
    ("page.screen", "Scherm"), ("page.clipboard", "Klembord"), ("page.files", "Bestanden delen"),
    ("page.notifications", "Meldingen"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Lokale API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Routekaart"), ("page.debug", "Diagnostiek"),
    ("page.general", "Instellingen"), ("page.about", "Over"),
    ("page.deck", "Paneel"),
    ("page.cursor", "Cursor en invoer"),
    ("page.keyboard", "Toetsenbord"),
    ("page.activity", "Activiteit"),
    ("page.overview", "Overzicht"),
    ("page.pfiles", "Telefoonbestanden"),
    ("page.meshmgr", "Mesh-manager"),
    ("page.remote", "Afstandsbediening"),
    ("page.media", "Foto's"),
    ("page.papps", "Apps"),
    ("page.mirror", "Spiegelen"),
    ("page.apps", "Startmenu-apps"),
    ("page.mount", "Koppelen"),
    ("page.messages", "Berichten"),
    ("page.audio", "Audio"),
    ("page.calls", "Gesprekken"),
    ("page.camera", "Camera en controller"),
    ("page.fullkvm", "Aanmelding en UAC"),
    ("page.biounlock", "Telefoon ontgrendelen"),
    ("page.ancs-home", "iPhone-startscherm"),
    ("page.ios-papps", "Apps delen"),
    ("page.ios-calls", "iPhone-gesprekken"),
    ("page.ios-overview", "iPhone-overzicht"),
    ("page.android-overview", "Android-overzicht"),
    ("page.tv-overview", "TV-overzicht"),
    ("page.ios-mirror", "iPhone-spiegeling"),
    ("page.ios-messages", "iPhone-berichten"),
];

const RU: &[(&str, &str)] = table![
    ("nav.start", "Старт"), ("nav.devices", "Устройства"), ("nav.screen", "Экран и ввод"),
    ("nav.share", "Обмен"), ("nav.webmesh", "Веб и Mesh"), ("nav.system", "Система"),
    ("page.home", "Главная"), ("page.connection", "Подключение"), ("page.explore", "Обзор"),
    ("page.devices", "Устройства"), ("page.phone", "Телефон"), ("page.drop", "Drop"),
    ("page.screen", "Экран"), ("page.clipboard", "Буфер обмена"), ("page.files", "Обмен файлами"),
    ("page.notifications", "Уведомления"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Локальный API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Терминал"), ("page.roadmap", "План"), ("page.debug", "Диагностика"),
    ("page.general", "Настройки"), ("page.about", "О программе"),
    ("page.deck", "Пульт"),
    ("page.cursor", "Курсор и ввод"),
    ("page.keyboard", "Клавиатура"),
    ("page.activity", "Активность"),
    ("page.overview", "Обзор"),
    ("page.pfiles", "Файлы телефона"),
    ("page.meshmgr", "Менеджер сетки"),
    ("page.remote", "Пульт"),
    ("page.media", "Фото"),
    ("page.papps", "Приложения"),
    ("page.mirror", "Зеркалирование"),
    ("page.apps", "Приложения «Пуск»"),
    ("page.mount", "Монтирование"),
    ("page.messages", "Сообщения"),
    ("page.audio", "Звук"),
    ("page.calls", "Звонки"),
    ("page.camera", "Камера и контроллер"),
    ("page.fullkvm", "Вход и UAC"),
    ("page.biounlock", "Разблокировка телефона"),
    ("page.ancs-home", "Главный экран iPhone"),
    ("page.ios-papps", "Общий доступ к приложениям"),
    ("page.ios-calls", "Звонки iPhone"),
    ("page.ios-overview", "Обзор iPhone"),
    ("page.android-overview", "Обзор Android"),
    ("page.tv-overview", "Обзор телевизора"),
    ("page.ios-mirror", "Зеркалирование iPhone"),
    ("page.ios-messages", "Сообщения iPhone"),
];

const TR: &[(&str, &str)] = table![
    ("nav.start", "Başlangıç"), ("nav.devices", "Cihazlar"), ("nav.screen", "Ekran ve giriş"),
    ("nav.share", "Paylaş"), ("nav.webmesh", "Web ve Mesh"), ("nav.system", "Sistem"),
    ("page.home", "Ana sayfa"), ("page.connection", "Bağlantı"), ("page.explore", "Keşfet"),
    ("page.devices", "Cihazlar"), ("page.phone", "Telefon"), ("page.drop", "Drop"),
    ("page.screen", "Ekran"), ("page.clipboard", "Pano"), ("page.files", "Dosya paylaşımı"),
    ("page.notifications", "Bildirimler"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Yerel API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Yol haritası"), ("page.debug", "Tanılama"),
    ("page.general", "Ayarlar"), ("page.about", "Hakkında"),
    ("page.deck", "Panel"),
    ("page.cursor", "İmleç ve giriş"),
    ("page.keyboard", "Klavye"),
    ("page.activity", "Etkinlik"),
    ("page.overview", "Genel bakış"),
    ("page.pfiles", "Telefon dosyaları"),
    ("page.meshmgr", "Mesh yöneticisi"),
    ("page.remote", "Uzaktan kumanda"),
    ("page.media", "Fotoğraflar"),
    ("page.papps", "Uygulamalar"),
    ("page.mirror", "Yansıtma"),
    ("page.apps", "Başlat uygulamaları"),
    ("page.mount", "Bağla"),
    ("page.messages", "Mesajlar"),
    ("page.audio", "Ses"),
    ("page.calls", "Aramalar"),
    ("page.camera", "Kamera ve kumanda"),
    ("page.fullkvm", "Oturum açma ve UAC"),
    ("page.biounlock", "Telefon kilidini açma"),
    ("page.ancs-home", "iPhone ana ekranı"),
    ("page.ios-papps", "Uygulama paylaş"),
    ("page.ios-calls", "iPhone aramaları"),
    ("page.ios-overview", "iPhone genel bakış"),
    ("page.android-overview", "Android genel bakış"),
    ("page.tv-overview", "TV genel bakış"),
    ("page.ios-mirror", "iPhone yansıtma"),
    ("page.ios-messages", "iPhone mesajları"),
];

const ZH: &[(&str, &str)] = table![
    ("nav.start", "开始"), ("nav.devices", "设备"), ("nav.screen", "屏幕与输入"),
    ("nav.share", "共享"), ("nav.webmesh", "网页与 Mesh"), ("nav.system", "系统"),
    ("page.home", "主页"), ("page.connection", "连接"), ("page.explore", "探索"),
    ("page.devices", "设备"), ("page.phone", "手机"), ("page.drop", "快传"),
    ("page.screen", "屏幕"), ("page.clipboard", "剪贴板"), ("page.files", "文件共享"),
    ("page.notifications", "通知"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "本地 API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "终端"), ("page.roadmap", "路线图"), ("page.debug", "诊断"),
    ("page.general", "设置"), ("page.about", "关于"),
    ("page.deck", "控制台"),
    ("page.cursor", "光标与输入"),
    ("page.keyboard", "键盘"),
    ("page.activity", "活动"),
    ("page.overview", "概览"),
    ("page.pfiles", "手机文件"),
    ("page.meshmgr", "网格管理器"),
    ("page.remote", "遥控"),
    ("page.media", "照片"),
    ("page.papps", "应用"),
    ("page.mirror", "屏幕镜像"),
    ("page.apps", "开始菜单应用"),
    ("page.mount", "挂载"),
    ("page.messages", "消息"),
    ("page.audio", "音频"),
    ("page.calls", "通话"),
    ("page.camera", "摄像头与控制器"),
    ("page.fullkvm", "登录与 UAC"),
    ("page.biounlock", "手机解锁"),
    ("page.ancs-home", "iPhone 主屏幕"),
    ("page.ios-papps", "共享应用"),
    ("page.ios-calls", "iPhone 通话"),
    ("page.ios-overview", "iPhone 概览"),
    ("page.android-overview", "Android 概览"),
    ("page.tv-overview", "电视概览"),
    ("page.ios-mirror", "iPhone 镜像"),
    ("page.ios-messages", "iPhone 信息"),
];

const JA: &[(&str, &str)] = table![
    ("nav.start", "開始"), ("nav.devices", "デバイス"), ("nav.screen", "画面と入力"),
    ("nav.share", "共有"), ("nav.webmesh", "Web と Mesh"), ("nav.system", "システム"),
    ("page.home", "ホーム"), ("page.connection", "接続"), ("page.explore", "探索"),
    ("page.devices", "デバイス"), ("page.phone", "スマートフォン"), ("page.drop", "ドロップ"),
    ("page.screen", "画面"), ("page.clipboard", "クリップボード"), ("page.files", "ファイル共有"),
    ("page.notifications", "通知"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "ローカル API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "ターミナル"), ("page.roadmap", "ロードマップ"), ("page.debug", "診断"),
    ("page.general", "設定"), ("page.about", "このアプリについて"),
    ("page.deck", "デッキ"),
    ("page.cursor", "カーソルと入力"),
    ("page.keyboard", "キーボード"),
    ("page.activity", "アクティビティ"),
    ("page.overview", "概要"),
    ("page.pfiles", "スマートフォンのファイル"),
    ("page.meshmgr", "メッシュ マネージャー"),
    ("page.remote", "リモート"),
    ("page.media", "写真"),
    ("page.papps", "アプリ"),
    ("page.mirror", "ミラーリング"),
    ("page.apps", "スタートメニュー"),
    ("page.mount", "マウント"),
    ("page.messages", "メッセージ"),
    ("page.audio", "オーディオ"),
    ("page.calls", "通話"),
    ("page.camera", "カメラとコントローラー"),
    ("page.fullkvm", "ログインと UAC"),
    ("page.biounlock", "電話のロック解除"),
    ("page.ancs-home", "iPhone ホーム"),
    ("page.ios-papps", "アプリを共有"),
    ("page.ios-calls", "iPhone 通話"),
    ("page.ios-overview", "iPhone の概要"),
    ("page.android-overview", "Android の概要"),
    ("page.tv-overview", "TV の概要"),
    ("page.ios-mirror", "iPhone ミラーリング"),
    ("page.ios-messages", "iPhone メッセージ"),
];

const KO: &[(&str, &str)] = table![
    ("nav.start", "시작"), ("nav.devices", "기기"), ("nav.screen", "화면 및 입력"),
    ("nav.share", "공유"), ("nav.webmesh", "웹 및 Mesh"), ("nav.system", "시스템"),
    ("page.home", "홈"), ("page.connection", "연결"), ("page.explore", "탐색"),
    ("page.devices", "기기"), ("page.phone", "휴대폰"), ("page.drop", "드롭"),
    ("page.screen", "화면"), ("page.clipboard", "클립보드"), ("page.files", "파일 공유"),
    ("page.notifications", "알림"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "로컬 API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "터미널"), ("page.roadmap", "로드맵"), ("page.debug", "진단"),
    ("page.general", "설정"), ("page.about", "정보"),
    ("page.deck", "덱"),
    ("page.cursor", "커서 및 입력"),
    ("page.keyboard", "키보드"),
    ("page.activity", "활동"),
    ("page.overview", "개요"),
    ("page.pfiles", "휴대폰 파일"),
    ("page.meshmgr", "메시 관리자"),
    ("page.remote", "리모컨"),
    ("page.media", "사진"),
    ("page.papps", "앱"),
    ("page.mirror", "화면 미러링"),
    ("page.apps", "시작 메뉴 앱"),
    ("page.mount", "마운트"),
    ("page.messages", "메시지"),
    ("page.audio", "오디오"),
    ("page.calls", "통화"),
    ("page.camera", "카메라 및 컨트롤러"),
    ("page.fullkvm", "로그인 및 UAC"),
    ("page.biounlock", "휴대폰 잠금 해제"),
    ("page.ancs-home", "iPhone 홈"),
    ("page.ios-papps", "앱 공유"),
    ("page.ios-calls", "iPhone 통화"),
    ("page.ios-overview", "iPhone 개요"),
    ("page.android-overview", "Android 개요"),
    ("page.tv-overview", "TV 개요"),
    ("page.ios-mirror", "iPhone 미러링"),
    ("page.ios-messages", "iPhone 메시지"),
];

const HI: &[(&str, &str)] = table![
    ("nav.start", "शुरू करें"), ("nav.devices", "डिवाइस"), ("nav.screen", "स्क्रीन और इनपुट"),
    ("nav.share", "साझा करें"), ("nav.webmesh", "वेब और Mesh"), ("nav.system", "सिस्टम"),
    ("page.home", "होम"), ("page.connection", "कनेक्शन"), ("page.explore", "अन्वेषण"),
    ("page.devices", "डिवाइस"), ("page.phone", "फ़ोन"), ("page.drop", "Drop"),
    ("page.screen", "स्क्रीन"), ("page.clipboard", "क्लिपबोर्ड"), ("page.files", "फ़ाइल साझाकरण"),
    ("page.notifications", "सूचनाएँ"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "लोकल API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "टर्मिनल"), ("page.roadmap", "रोडमैप"), ("page.debug", "निदान"),
    ("page.general", "सेटिंग्स"), ("page.about", "परिचय"),
    ("page.deck", "डेक"),
    ("page.cursor", "कर्सर और इनपुट"),
    ("page.keyboard", "कीबोर्ड"),
    ("page.activity", "गतिविधि"),
    ("page.overview", "अवलोकन"),
    ("page.pfiles", "फ़ोन फ़ाइलें"),
    ("page.meshmgr", "मेश प्रबंधक"),
    ("page.remote", "रिमोट"),
    ("page.media", "फ़ोटो"),
    ("page.papps", "ऐप"),
    ("page.mirror", "मिररिंग"),
    ("page.apps", "स्टार्ट ऐप्स"),
    ("page.mount", "माउंट"),
    ("page.messages", "संदेश"),
    ("page.audio", "ऑडियो"),
    ("page.calls", "कॉल"),
    ("page.camera", "कैमरा और कंट्रोलर"),
    ("page.fullkvm", "लॉगिन और UAC"),
    ("page.biounlock", "फ़ोन अनलॉक"),
    ("page.ancs-home", "iPhone होम"),
    ("page.ios-papps", "ऐप साझा करें"),
    ("page.ios-calls", "iPhone कॉल"),
    ("page.ios-overview", "iPhone अवलोकन"),
    ("page.android-overview", "Android अवलोकन"),
    ("page.tv-overview", "TV अवलोकन"),
    ("page.ios-mirror", "iPhone मिररिंग"),
    ("page.ios-messages", "iPhone संदेश"),
];

const ID: &[(&str, &str)] = table![
    ("nav.start", "Mulai"), ("nav.devices", "Perangkat"), ("nav.screen", "Layar & Input"),
    ("nav.share", "Bagikan"), ("nav.webmesh", "Web & Mesh"), ("nav.system", "Sistem"),
    ("page.home", "Beranda"), ("page.connection", "Koneksi"), ("page.explore", "Jelajahi"),
    ("page.devices", "Perangkat"), ("page.phone", "Ponsel"), ("page.drop", "Drop"),
    ("page.screen", "Layar"), ("page.clipboard", "Papan klip"), ("page.files", "Berbagi file"),
    ("page.notifications", "Notifikasi"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "API lokal"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Peta jalan"), ("page.debug", "Diagnostik"),
    ("page.general", "Pengaturan"), ("page.about", "Tentang"),
    ("page.deck", "Deck"),
    ("page.cursor", "Kursor & input"),
    ("page.keyboard", "Keyboard"),
    ("page.activity", "Aktivitas"),
    ("page.overview", "Ikhtisar"),
    ("page.pfiles", "File ponsel"),
    ("page.meshmgr", "Manajer mesh"),
    ("page.remote", "Remote"),
    ("page.media", "Foto"),
    ("page.papps", "Aplikasi"),
    ("page.mirror", "Pencerminan"),
    ("page.apps", "Aplikasi Mulai"),
    ("page.mount", "Pasang"),
    ("page.messages", "Pesan"),
    ("page.audio", "Audio"),
    ("page.calls", "Panggilan"),
    ("page.camera", "Kamera dan pengontrol"),
    ("page.fullkvm", "Masuk dan UAC"),
    ("page.biounlock", "Buka kunci ponsel"),
    ("page.ancs-home", "Beranda iPhone"),
    ("page.ios-papps", "Berbagi aplikasi"),
    ("page.ios-calls", "Panggilan iPhone"),
    ("page.ios-overview", "Ringkasan iPhone"),
    ("page.android-overview", "Ringkasan Android"),
    ("page.tv-overview", "Ringkasan TV"),
    ("page.ios-mirror", "Cermin iPhone"),
    ("page.ios-messages", "Pesan iPhone"),
];

const PL: &[(&str, &str)] = table![
    ("nav.start", "Start"), ("nav.devices", "Urządzenia"), ("nav.screen", "Ekran i wprowadzanie"),
    ("nav.share", "Udostępnianie"), ("nav.webmesh", "Sieć i Mesh"), ("nav.system", "System"),
    ("page.home", "Start"), ("page.connection", "Połączenie"), ("page.explore", "Odkrywaj"),
    ("page.devices", "Urządzenia"), ("page.phone", "Telefon"), ("page.drop", "Drop"),
    ("page.screen", "Ekran"), ("page.clipboard", "Schowek"), ("page.files", "Udostępnianie plików"),
    ("page.notifications", "Powiadomienia"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Lokalne API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Plan rozwoju"), ("page.debug", "Diagnostyka"),
    ("page.general", "Ustawienia"), ("page.about", "Informacje"),
    ("page.deck", "Panel"),
    ("page.cursor", "Kursor i wprowadzanie"),
    ("page.keyboard", "Klawiatura"),
    ("page.activity", "Aktywność"),
    ("page.overview", "Przegląd"),
    ("page.pfiles", "Pliki telefonu"),
    ("page.meshmgr", "Menedżer siatki"),
    ("page.remote", "Pilot"),
    ("page.media", "Zdjęcia"),
    ("page.papps", "Aplikacje"),
    ("page.mirror", "Lustrzenie"),
    ("page.apps", "Aplikacje Start"),
    ("page.mount", "Montuj"),
    ("page.messages", "Wiadomości"),
    ("page.audio", "Dźwięk"),
    ("page.calls", "Połączenia"),
    ("page.camera", "Kamera i kontroler"),
    ("page.fullkvm", "Logowanie i UAC"),
    ("page.biounlock", "Odblokowanie telefonu"),
    ("page.ancs-home", "Ekran główny iPhone"),
    ("page.ios-papps", "Udostępnianie aplikacji"),
    ("page.ios-calls", "Połączenia iPhone"),
    ("page.ios-overview", "Przegląd iPhone'a"),
    ("page.android-overview", "Przegląd Androida"),
    ("page.tv-overview", "Przegląd TV"),
    ("page.ios-mirror", "Lustrzanienie iPhone"),
    ("page.ios-messages", "Wiadomości iPhone"),
];

const SV: &[(&str, &str)] = table![
    ("nav.start", "Start"), ("nav.devices", "Enheter"), ("nav.screen", "Skärm och inmatning"),
    ("nav.share", "Dela"), ("nav.webmesh", "Webb och Mesh"), ("nav.system", "System"),
    ("page.home", "Start"), ("page.connection", "Anslutning"), ("page.explore", "Utforska"),
    ("page.devices", "Enheter"), ("page.phone", "Telefon"), ("page.drop", "Drop"),
    ("page.screen", "Skärm"), ("page.clipboard", "Urklipp"), ("page.files", "Fildelning"),
    ("page.notifications", "Aviseringar"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Lokalt API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Färdplan"), ("page.debug", "Diagnostik"),
    ("page.general", "Inställningar"), ("page.about", "Om"),
    ("page.deck", "Panel"),
    ("page.cursor", "Markör och inmatning"),
    ("page.keyboard", "Tangentbord"),
    ("page.activity", "Aktivitet"),
    ("page.overview", "Översikt"),
    ("page.pfiles", "Telefonfiler"),
    ("page.meshmgr", "Mesh-hanterare"),
    ("page.remote", "Fjärrkontroll"),
    ("page.media", "Foton"),
    ("page.papps", "Appar"),
    ("page.mirror", "Spegling"),
    ("page.apps", "Startappar"),
    ("page.mount", "Montera"),
    ("page.messages", "Meddelanden"),
    ("page.audio", "Ljud"),
    ("page.calls", "Samtal"),
    ("page.camera", "Kamera och handkontroll"),
    ("page.fullkvm", "Inloggning och UAC"),
    ("page.biounlock", "Lås upp telefonen"),
    ("page.ancs-home", "iPhone-hemskärm"),
    ("page.ios-papps", "Dela appar"),
    ("page.ios-calls", "iPhone-samtal"),
    ("page.ios-overview", "iPhone-översikt"),
    ("page.android-overview", "Android-översikt"),
    ("page.tv-overview", "TV-översikt"),
    ("page.ios-mirror", "iPhone-spegling"),
    ("page.ios-messages", "iPhone-meddelanden"),
];

const UK: &[(&str, &str)] = table![
    ("nav.start", "Старт"), ("nav.devices", "Пристрої"), ("nav.screen", "Екран і введення"),
    ("nav.share", "Обмін"), ("nav.webmesh", "Веб і Mesh"), ("nav.system", "Система"),
    ("page.home", "Головна"), ("page.connection", "Підключення"), ("page.explore", "Огляд"),
    ("page.devices", "Пристрої"), ("page.phone", "Телефон"), ("page.drop", "Drop"),
    ("page.screen", "Екран"), ("page.clipboard", "Буфер обміну"), ("page.files", "Обмін файлами"),
    ("page.notifications", "Сповіщення"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "Локальний API"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Термінал"), ("page.roadmap", "План"), ("page.debug", "Діагностика"),
    ("page.general", "Налаштування"), ("page.about", "Про програму"),
    ("page.deck", "Пульт"),
    ("page.cursor", "Курсор і введення"),
    ("page.keyboard", "Клавіатура"),
    ("page.activity", "Активність"),
    ("page.overview", "Огляд"),
    ("page.pfiles", "Файли телефону"),
    ("page.meshmgr", "Менеджер сітки"),
    ("page.remote", "Пульт"),
    ("page.media", "Фото"),
    ("page.papps", "Застосунки"),
    ("page.mirror", "Дзеркалювання"),
    ("page.apps", "Програми «Пуск»"),
    ("page.mount", "Монтування"),
    ("page.messages", "Повідомлення"),
    ("page.audio", "Звук"),
    ("page.calls", "Дзвінки"),
    ("page.camera", "Камера та контролер"),
    ("page.fullkvm", "Вхід і UAC"),
    ("page.biounlock", "Розблокування телефону"),
    ("page.ancs-home", "Домашній екран iPhone"),
    ("page.ios-papps", "Спільний доступ до застосунків"),
    ("page.ios-calls", "Дзвінки iPhone"),
    ("page.ios-overview", "Огляд iPhone"),
    ("page.android-overview", "Огляд Android"),
    ("page.tv-overview", "Огляд телевізора"),
    ("page.ios-mirror", "Дзеркалювання iPhone"),
    ("page.ios-messages", "Повідомлення iPhone"),
];

const VI: &[(&str, &str)] = table![
    ("nav.start", "Bắt đầu"), ("nav.devices", "Thiết bị"), ("nav.screen", "Màn hình & nhập liệu"),
    ("nav.share", "Chia sẻ"), ("nav.webmesh", "Web & Mesh"), ("nav.system", "Hệ thống"),
    ("page.home", "Trang chính"), ("page.connection", "Kết nối"), ("page.explore", "Khám phá"),
    ("page.devices", "Thiết bị"), ("page.phone", "Điện thoại"), ("page.drop", "Drop"),
    ("page.screen", "Màn hình"), ("page.clipboard", "Bộ nhớ tạm"), ("page.files", "Chia sẻ tệp"),
    ("page.notifications", "Thông báo"), ("page.rezume", "ReZume"), ("page.web", "TwinDesk Web"),
    ("page.api", "API cục bộ"), ("page.multi", "Mesh"), ("page.iossign", "TwinDesk iPhone"),
    ("page.terminal", "Terminal"), ("page.roadmap", "Lộ trình"), ("page.debug", "Chẩn đoán"),
    ("page.general", "Cài đặt"), ("page.about", "Giới thiệu"),
    ("page.deck", "Bảng điều khiển"),
    ("page.cursor", "Con trỏ & nhập liệu"),
    ("page.keyboard", "Bàn phím"),
    ("page.activity", "Hoạt động"),
    ("page.overview", "Tổng quan"),
    ("page.pfiles", "Tệp điện thoại"),
    ("page.meshmgr", "Trình quản lý lưới"),
    ("page.remote", "Điều khiển từ xa"),
    ("page.media", "Ảnh"),
    ("page.papps", "Ứng dụng"),
    ("page.mirror", "Phản chiếu"),
    ("page.apps", "Ứng dụng Bắt đầu"),
    ("page.mount", "Gắn"),
    ("page.messages", "Tin nhắn"),
    ("page.audio", "Âm thanh"),
    ("page.calls", "Cuộc gọi"),
    ("page.camera", "Camera và tay điều khiển"),
    ("page.fullkvm", "Đăng nhập và UAC"),
    ("page.biounlock", "Mở khóa điện thoại"),
    ("page.ancs-home", "Màn hình chính iPhone"),
    ("page.ios-papps", "Chia sẻ ứng dụng"),
    ("page.ios-calls", "Cuộc gọi iPhone"),
    ("page.ios-overview", "Tổng quan iPhone"),
    ("page.android-overview", "Tổng quan Android"),
    ("page.tv-overview", "Tổng quan TV"),
    ("page.ios-mirror", "Phản chiếu iPhone"),
    ("page.ios-messages", "Tin nhắn iPhone"),
];

fn table(lang: &str) -> &'static [(&'static str, &'static str)] {
    match lang {
        "de" => DE, "es" => ES, "fr" => FR, "it" => IT, "pt" => PT, "nl" => NL,
        "ru" => RU, "tr" => TR, "zh" => ZH, "ja" => JA, "ko" => KO, "hi" => HI, "id" => ID,
        "pl" => PL, "sv" => SV, "uk" => UK, "vi" => VI,
        _ => EN,
    }
}

/// Translate a key for the given language, falling back to English when missing.
pub fn t(lang: &str, key: &str) -> &'static str {
    table(lang)
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .or_else(|| EN.iter().find(|(k, _)| *k == key).map(|(_, v)| *v))
        .unwrap_or("")
}

/// English (Latin-script) name for a language code, used in the picker when the
/// native script needs a fallback font that is not loaded yet.
pub fn english_name(code: &str) -> &'static str {
    match code {
        "en" => "English", "de" => "German", "es" => "Spanish", "fr" => "French",
        "it" => "Italian", "pt" => "Portuguese", "nl" => "Dutch", "ru" => "Russian",
        "tr" => "Turkish", "zh" => "Chinese", "ja" => "Japanese", "ko" => "Korean",
        "hi" => "Hindi", "id" => "Indonesian", "pl" => "Polish", "sv" => "Swedish",
        "uk" => "Ukrainian", "vi" => "Vietnamese", _ => "English",
    }
}

/// Native display name for a language code.
pub fn lang_name(code: &str) -> &'static str {
    LANGS.iter().find(|(c, _)| *c == code).map(|(_, n)| *n).unwrap_or("English")
}

/// Whether the code is one of the supported languages.
pub fn is_supported(code: &str) -> bool {
    LANGS.iter().any(|(c, _)| *c == code)
}

/// Translation key for a sidebar group (English group name from NAV_GROUPS).
pub fn nav_key(group: &str) -> &'static str {
    match group {
        "Start" => "nav.start",
        "Devices" => "nav.devices",
        "Screen & Input" => "nav.screen",
        "Share" => "nav.share",
        "Web & Mesh" => "nav.webmesh",
        "System" => "nav.system",
        _ => "",
    }
}

/// Translation key for a page title.
pub fn page_key(page: Page) -> &'static str {
    match page {
        Page::Home => "page.home",
        Page::Deck => "page.deck",
        Page::Connection => "page.connection",
        Page::Explore => "page.explore",
        Page::Devices => "page.devices",
        Page::Overview => "page.overview",
        Page::Phone => "page.phone",
        Page::PhoneFiles => "page.pfiles",
        Page::Drop => "page.drop",
        Page::Screen => "page.screen",
        Page::Cursor => "page.cursor",
        Page::Keyboard => "page.keyboard",
        Page::Clipboard => "page.clipboard",
        Page::Files => "page.files",
        Page::Notifications => "page.notifications",
        Page::Activity => "page.activity",
        Page::Rezume => "page.rezume",
        Page::Web => "page.web",
        Page::Api => "page.api",
        Page::Mesh => "page.multi",
        Page::MeshManager => "page.meshmgr",
        Page::Remote => "page.remote",
        Page::Papps => "page.papps",
        Page::Mirror => "page.mirror",
        Page::Media => "page.media",
        Page::Mount => "page.mount",
        Page::Messages => "page.messages",
        Page::Apps => "page.apps",
        Page::Calls => "page.calls",
        Page::Camera => "page.camera",
        Page::Biounlock => "page.biounlock",
        Page::Audio => "page.audio",
        Page::Fullkvm => "page.fullkvm",
        Page::AncsHome => "page.ancs-home",
        Page::IosPapps => "page.ios-papps",
        Page::IosCalls => "page.ios-calls",
        Page::IosOverview => "page.ios-overview",
        Page::AndroidOverview => "page.android-overview",
        Page::TvOverview => "page.tv-overview",
        Page::IosMirror => "page.ios-mirror",
        Page::IosMessages => "page.ios-messages",
        Page::Iphone => "page.iossign",
        Page::Terminal => "page.terminal",
        Page::Roadmap => "page.roadmap",
        Page::Debug => "page.debug",
        Page::Settings => "page.general",
        Page::About => "page.about",
    }
}

/// Translated page title (falls back to the English title if the key is missing).
pub fn page_title(page: Page, lang: &str) -> String {
    let s = t(lang, page_key(page));
    if s.is_empty() { page.title().to_string() } else { s.to_string() }
}

/// Translated sidebar group name.
pub fn nav_group(group: &str, lang: &str) -> String {
    let key = nav_key(group);
    if key.is_empty() {
        group.to_string()
    } else {
        let s = t(lang, key);
        if s.is_empty() { group.to_string() } else { s.to_string() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_resolves_every_key() {
        assert_eq!(LANGS.len(), 18);
        for (code, name) in LANGS {
            assert!(!name.is_empty());
            for (key, _) in EN {
                let v = t(code, key);
                assert!(!v.is_empty(), "missing {key} for {code}");
            }
            for page in Page::all() {
                assert!(!page_title(page, code).is_empty());
            }
        }
    }

    #[test]
    fn known_translations_and_fallbacks() {
        assert_eq!(t("en", "page.general"), "Settings");
        assert_eq!(t("de", "page.general"), "Einstellungen");
        assert_eq!(t("zh", "page.home"), "主页");
        assert_eq!(t("ja", "page.general"), "設定");
        assert_eq!(page_title(Page::Settings, "fr"), "Paramètres");
        assert_eq!(page_title(Page::Settings, "xx"), "Settings"); // unknown -> English
        assert_eq!(nav_group("Web & Mesh", "de"), "Web & Mesh");
        assert_eq!(nav_group("Share", "es"), "Compartir");
        assert_eq!(nav_group("Unknown", "de"), "Unknown");
        assert_eq!(lang_name("tr"), "Türkçe");
        assert_eq!(lang_name("nope"), "English");
        assert!(is_supported("ko"));
        assert!(!is_supported("xx"));
        assert_eq!(english_name("zh"), "Chinese");
        assert_eq!(english_name("hi"), "Hindi");
        assert_eq!(t("pl", "page.general"), "Ustawienia");
        assert_eq!(t("sv", "page.general"), "Inställningar");
        assert_eq!(t("uk", "page.general"), "Налаштування");
        assert_eq!(t("vi", "page.general"), "Cài đặt");
        assert_eq!(nav_group("Share", "pl"), "Udostępnianie");
        assert_eq!(page_title(Page::Files, "vi"), "Chia sẻ tệp");
    }

    #[test]
    fn language_codes_are_unique_and_keys_cover_all_pages() {
        let mut codes: Vec<&str> = LANGS.iter().map(|(c, _)| *c).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), LANGS.len());
        for page in Page::all() {
            let key = page_key(page);
            assert!(EN.iter().any(|(k, _)| *k == key), "no EN entry for {key}");
        }
        // Every sidebar group in NAV_GROUPS has a translation key.
        for (group, _) in crate::pages::NAV_GROUPS {
            assert!(!nav_key(group).is_empty(), "no nav key for {group}");
        }
    }
}
