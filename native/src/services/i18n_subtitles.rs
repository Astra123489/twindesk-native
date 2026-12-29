// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Translated page subtitles (the line under each page title) in all 18 upstream languages.
use crate::pages::Page;

macro_rules! table {
    ($(($k:literal, $v:literal)),* $(,)?) => { &[$(($k, $v)),*] };
}

const EN: &[(&str, &str)] = table![
    ("sub.home", "Your devices, at a glance."),
    ("sub.connection", "Pair with another computer on your network."),
    ("sub.explore", "Every TwinDesk feature, and how far the native port has got."),
    ("sub.devices", "The computer you are connected to."),
    ("sub.phone", "Android over ADB — groundwork for the full phone bridge."),
    ("sub.drop", "Messages and links with your connected device."),
    ("sub.screen", "This computer's screen, captured locally."),
    ("sub.clipboard", "Copy on one computer, paste on the other."),
    ("sub.files", "Send files between computers."),
    ("sub.notifications", "What happened on your desk."),
    ("sub.rezume", "Pick up where you left off on the other computer."),
    ("sub.web", "Join from any browser on your network — basic status and Drop."),
    ("sub.multi", "Every device on one desk — topology now, simultaneous mesh later."),
    ("sub.iossign", "Join an iPhone or iPad — QR to TwinDesk Web now; ANCS and the app are planned."),
    ("sub.terminal", "Run commands on this computer or the connected one."),
    ("sub.roadmap", "TwinDesk Web, Mesh, phones and the road ahead."),
    ("sub.debug", "Ports, paths, live memory and recent events for troubleshooting."),
    ("sub.general", "Make TwinDesk Native yours."),
    ("sub.about", "Low-RAM native TwinDesk."),
    ("sub.api", "Automate TwinDesk Native from scripts over a localhost JSON API."),
    ("sub.deck", "Big buttons for the things you do most — touch-friendly control deck."),
    ("sub.cursor", "Share pointers, hand off at screen edges and control the other computer's mouse and keyboard."),
    ("sub.keyboard", "Send keys, combos and typed text to the routed input computer — a virtual keyboard for touchscreens."),
];

const DE: &[(&str, &str)] = table![
    ("sub.home", "Ihre Geräte auf einen Blick."),
    ("sub.connection", "Mit einem anderen Computer in Ihrem Netzwerk koppeln."),
    ("sub.explore", "Jede TwinDesk-Funktion und wie weit der native Port ist."),
    ("sub.devices", "Der Computer, mit dem Sie verbunden sind."),
    ("sub.phone", "Android über ADB — Grundlage für die volle Telefon-Brücke."),
    ("sub.drop", "Nachrichten und Links mit Ihrem verbundenen Gerät."),
    ("sub.screen", "Der Bildschirm dieses Computers, lokal erfasst."),
    ("sub.clipboard", "Auf einem Computer kopieren, auf dem anderen einfügen."),
    ("sub.files", "Dateien zwischen Computern senden."),
    ("sub.notifications", "Was auf Ihrem Schreibtisch passiert ist."),
    ("sub.rezume", "Dort weitermachen, wo Sie am anderen Computer aufgehört haben."),
    ("sub.web", "Von jedem Browser in Ihrem Netzwerk beitreten — Status und Drop."),
    ("sub.multi", "Alle Geräte auf einem Schreibtisch — jetzt Topologie, später simultanes Mesh."),
    ("sub.iossign", "iPhone oder iPad beitreten — QR zu TwinDesk Web jetzt; ANCS und App geplant."),
    ("sub.terminal", "Befehle auf diesem oder dem verbundenen Computer ausführen."),
    ("sub.roadmap", "TwinDesk Web, Mesh, Telefone und die weitere Planung."),
    ("sub.debug", "Ports, Pfade, Arbeitsspeicher und letzte Ereignisse zur Fehlersuche."),
    ("sub.general", "Machen Sie TwinDesk Native zu Ihrem."),
    ("sub.about", "Speicherarmes natives TwinDesk."),
    ("sub.api", "TwinDesk Native per Skripte über eine lokale JSON-API automatisieren."),
    ("sub.deck", "Große Schaltflächen für die häufigsten Aufgaben — touchfreundliches Steuerpult."),
    ("sub.cursor", "Zeiger teilen, an Bildschirmrändern übergeben und Maus und Tastatur des anderen Computers steuern."),
    ("sub.keyboard", "Tasten, Kombinationen und Text an den gerouteten Eingabe-Computer senden — eine virtuelle Tastatur für Touchscreens."),
];

const ES: &[(&str, &str)] = table![
    ("sub.home", "Tus dispositivos, de un vistazo."),
    ("sub.connection", "Empareja con otro equipo de tu red."),
    ("sub.explore", "Todas las funciones de TwinDesk y cuánto lleva el port nativo."),
    ("sub.devices", "El equipo al que estás conectado."),
    ("sub.phone", "Android por ADB: base para el puente completo del teléfono."),
    ("sub.drop", "Mensajes y enlaces con tu dispositivo conectado."),
    ("sub.screen", "La pantalla de este equipo, capturada localmente."),
    ("sub.clipboard", "Copia en un equipo y pega en el otro."),
    ("sub.files", "Envía archivos entre equipos."),
    ("sub.notifications", "Lo que ha pasado en tu escritorio."),
    ("sub.rezume", "Retoma donde lo dejaste en el otro equipo."),
    ("sub.web", "Únete desde cualquier navegador de tu red: estado y Drop."),
    ("sub.multi", "Todos los dispositivos en un escritorio: topología ahora, mesh simultáneo después."),
    ("sub.iossign", "Únete desde un iPhone o iPad: QR a TwinDesk Web ya; ANCS y la app están planeados."),
    ("sub.terminal", "Ejecuta comandos en este equipo o en el conectado."),
    ("sub.roadmap", "TwinDesk Web, Mesh, teléfonos y lo que viene."),
    ("sub.debug", "Puertos, rutas, memoria en vivo y eventos recientes para diagnosticar."),
    ("sub.general", "Haz tuyo TwinDesk Native."),
    ("sub.about", "TwinDesk nativo de bajo consumo."),
    ("sub.api", "Automatiza TwinDesk Native desde scripts con una API JSON local."),
    ("sub.deck", "Botones grandes para lo que más haces: panel táctil."),
    ("sub.cursor", "Comparte punteros, pasa en los bordes de la pantalla y controla ratón y teclado del otro equipo."),
    ("sub.keyboard", "Envía teclas, combinaciones y texto al equipo de entrada enrutado: un teclado virtual para pantallas táctiles."),
];

const FR: &[(&str, &str)] = table![
    ("sub.home", "Vos appareils, en un coup d'œil."),
    ("sub.connection", "Associez-vous à un autre ordinateur de votre réseau."),
    ("sub.explore", "Toutes les fonctions TwinDesk et l'avancement du portage natif."),
    ("sub.devices", "L'ordinateur auquel vous êtes connecté."),
    ("sub.phone", "Android via ADB — base pour le pont téléphone complet."),
    ("sub.drop", "Messages et liens avec votre appareil connecté."),
    ("sub.screen", "L'écran de cet ordinateur, capturé localement."),
    ("sub.clipboard", "Copier sur un ordinateur, coller sur l'autre."),
    ("sub.files", "Envoyez des fichiers entre ordinateurs."),
    ("sub.notifications", "Ce qui s'est passé sur votre bureau."),
    ("sub.rezume", "Reprenez là où vous en étiez sur l'autre ordinateur."),
    ("sub.web", "Rejoignez depuis n'importe quel navigateur du réseau — statut et Drop."),
    ("sub.multi", "Tous les appareils sur un bureau — topologie maintenant, mesh simultané plus tard."),
    ("sub.iossign", "Rejoindre un iPhone ou iPad — QR vers TwinDesk Web ; ANCS et l'app sont prévus."),
    ("sub.terminal", "Exécutez des commandes sur cet ordinateur ou sur celui connecté."),
    ("sub.roadmap", "TwinDesk Web, Mesh, téléphones et la suite."),
    ("sub.debug", "Ports, chemins, mémoire en direct et événements récents pour le dépannage."),
    ("sub.general", "Personnalisez TwinDesk Native."),
    ("sub.about", "TwinDesk natif à faible mémoire."),
    ("sub.api", "Automatisez TwinDesk Native depuis des scripts via une API JSON locale."),
    ("sub.deck", "De grands boutons pour vos actions fréquentes — pupitre tactile."),
    ("sub.cursor", "Partagez les pointeurs, passez aux bords de l'écran et contrôlez la souris et le clavier de l'autre ordinateur."),
    ("sub.keyboard", "Envoyez touches, combinaisons et texte à l'ordinateur d'entrée routé — un clavier virtuel pour écrans tactiles."),
];

const IT: &[(&str, &str)] = table![
    ("sub.home", "I tuoi dispositivi, a colpo d'occhio."),
    ("sub.connection", "Associa un altro computer della tua rete."),
    ("sub.explore", "Ogni funzione di TwinDesk e a che punto è il port nativo."),
    ("sub.devices", "Il computer a cui sei connesso."),
    ("sub.phone", "Android via ADB — base per il ponte completo del telefono."),
    ("sub.drop", "Messaggi e link con il dispositivo connesso."),
    ("sub.screen", "Lo schermo di questo computer, catturato localmente."),
    ("sub.clipboard", "Copia su un computer, incolla sull'altro."),
    ("sub.files", "Invia file tra computer."),
    ("sub.notifications", "Cosa è successo sulla tua scrivania."),
    ("sub.rezume", "Riprendi da dove eri rimasto sull'altro computer."),
    ("sub.web", "Unisciti da qualsiasi browser della rete — stato e Drop."),
    ("sub.multi", "Tutti i dispositivi su una scrivania — topologia ora, mesh simultanea dopo."),
    ("sub.iossign", "Unisciti da iPhone o iPad — QR a TwinDesk Web ora; ANCS e app in programma."),
    ("sub.terminal", "Esegui comandi su questo computer o su quello connesso."),
    ("sub.roadmap", "TwinDesk Web, Mesh, telefoni e il futuro."),
    ("sub.debug", "Porte, percorsi, memoria in tempo reale ed eventi recenti per il debug."),
    ("sub.general", "Rendi tuo TwinDesk Native."),
    ("sub.about", "TwinDesk nativo a basso consumo."),
    ("sub.api", "Automatizza TwinDesk Native da script tramite un'API JSON locale."),
    ("sub.deck", "Pulsanti grandi per le azioni più comuni — pannello touch."),
    ("sub.cursor", "Condividi i puntatori, passa dai bordi dello schermo e controlla mouse e tastiera dell'altro computer."),
    ("sub.keyboard", "Invia tasti, combinazioni e testo al computer di input instradato — una tastiera virtuale per touchscreen."),
];

const PT: &[(&str, &str)] = table![
    ("sub.home", "Seus dispositivos, em um relance."),
    ("sub.connection", "Pareie com outro computador da sua rede."),
    ("sub.explore", "Todos os recursos do TwinDesk e o avanço do port nativo."),
    ("sub.devices", "O computador ao qual você está conectado."),
    ("sub.phone", "Android via ADB — base para a ponte completa do telefone."),
    ("sub.drop", "Mensagens e links com o dispositivo conectado."),
    ("sub.screen", "A tela deste computador, capturada localmente."),
    ("sub.clipboard", "Copie em um computador, cole no outro."),
    ("sub.files", "Envie arquivos entre computadores."),
    ("sub.notifications", "O que aconteceu na sua mesa."),
    ("sub.rezume", "Continue de onde parou no outro computador."),
    ("sub.web", "Entre de qualquer navegador da rede — status e Drop."),
    ("sub.multi", "Todos os dispositivos em uma mesa — topologia agora, mesh simultânea depois."),
    ("sub.iossign", "Entre com iPhone ou iPad — QR para o TwinDesk Web; ANCS e app estão planejados."),
    ("sub.terminal", "Execute comandos neste computador ou no conectado."),
    ("sub.roadmap", "TwinDesk Web, Mesh, telefones e o que vem a seguir."),
    ("sub.debug", "Portas, caminhos, memória ao vivo e eventos recentes para diagnóstico."),
    ("sub.general", "Deixe o TwinDesk Native do seu jeito."),
    ("sub.about", "TwinDesk nativo de baixo consumo."),
    ("sub.api", "Automatize o TwinDesk Native por scripts com uma API JSON local."),
    ("sub.deck", "Botões grandes para o que você mais faz — painel sensível ao toque."),
    ("sub.cursor", "Compartilhe ponteiros, passe nas bordas da tela e controle mouse e teclado do outro computador."),
    ("sub.keyboard", "Envie teclas, combinações e texto ao computador de entrada roteado — um teclado virtual para telas sensíveis ao toque."),
];

const NL: &[(&str, &str)] = table![
    ("sub.home", "Je apparaten in één oogopslag."),
    ("sub.connection", "Koppel met een andere computer op je netwerk."),
    ("sub.explore", "Elke TwinDesk-functie en hoe ver de native port is."),
    ("sub.devices", "De computer waarmee je verbonden bent."),
    ("sub.phone", "Android via ADB — basis voor de volledige telefoonbrug."),
    ("sub.drop", "Berichten en links met je verbonden apparaat."),
    ("sub.screen", "Het scherm van deze computer, lokaal vastgelegd."),
    ("sub.clipboard", "Kopieer op de ene computer, plak op de andere."),
    ("sub.files", "Verstuur bestanden tussen computers."),
    ("sub.notifications", "Wat er op je bureau is gebeurd."),
    ("sub.rezume", "Ga verder waar je op de andere computer gebleven was."),
    ("sub.web", "Doe mee vanuit elke browser op je netwerk — status en Drop."),
    ("sub.multi", "Elk apparaat op één bureau — nu topologie, later gelijktijdige mesh."),
    ("sub.iossign", "Doe mee met een iPhone of iPad — nu QR naar TwinDesk Web; ANCS en app gepland."),
    ("sub.terminal", "Voer opdrachten uit op deze of de verbonden computer."),
    ("sub.roadmap", "TwinDesk Web, Mesh, telefoons en de weg vooruit."),
    ("sub.debug", "Poorten, paden, actueel geheugen en recente gebeurtenissen voor probleemoplossing."),
    ("sub.general", "Maak TwinDesk Native van jou."),
    ("sub.about", "Geheugenzuinige native TwinDesk."),
    ("sub.api", "Automatiseer TwinDesk Native vanuit scripts via een lokale JSON-API."),
    ("sub.deck", "Grote knoppen voor wat je het vaakst doet — touchvriendelijk paneel."),
    ("sub.cursor", "Deel aanwijzers, wissel bij schermranden en bedien muis en toetsenbord van de andere computer."),
    ("sub.keyboard", "Stuur toetsen, combinaties en tekst naar de gerouteerde invoercomputer — een virtueel toetsenbord voor touchscreens."),
];

const RU: &[(&str, &str)] = table![
    ("sub.home", "Ваши устройства с первого взгляда."),
    ("sub.connection", "Подключитесь к другому компьютеру в вашей сети."),
    ("sub.explore", "Все функции TwinDesk и прогресс нативного порта."),
    ("sub.devices", "Компьютер, к которому вы подключены."),
    ("sub.phone", "Android через ADB — основа для полного моста телефона."),
    ("sub.drop", "Сообщения и ссылки с подключённым устройством."),
    ("sub.screen", "Экран этого компьютера, захваченный локально."),
    ("sub.clipboard", "Копируйте на одном компьютере, вставляйте на другом."),
    ("sub.files", "Отправляйте файлы между компьютерами."),
    ("sub.notifications", "Что произошло на вашем столе."),
    ("sub.rezume", "Продолжите с того места, где остановились на другом компьютере."),
    ("sub.web", "Подключайтесь из любого браузера сети — статус и Drop."),
    ("sub.multi", "Все устройства на одном столе — сейчас топология, позже одновременный Mesh."),
    ("sub.iossign", "Подключите iPhone или iPad — QR к TwinDesk Web уже есть; ANCS и приложение в планах."),
    ("sub.terminal", "Выполняйте команды на этом или подключённом компьютере."),
    ("sub.roadmap", "TwinDesk Web, Mesh, телефоны и планы."),
    ("sub.debug", "Порты, пути, память и последние события для диагностики."),
    ("sub.general", "Настройте TwinDesk Native под себя."),
    ("sub.about", "Нативный TwinDesk с низким потреблением памяти."),
    ("sub.api", "Автоматизируйте TwinDesk Native скриптами через локальный JSON API."),
    ("sub.deck", "Крупные кнопки для частых действий — сенсорный пульт."),
    ("sub.cursor", "Делитесь указателями, передавайте их на краях экрана и управляйте мышью и клавиатурой другого компьютера."),
    ("sub.keyboard", "Отправляйте клавиши, комбинации и текст на выбранный компьютер ввода — виртуальная клавиатура для сенсорных экранов."),
];

const TR: &[(&str, &str)] = table![
    ("sub.home", "Cihazlarınız tek bakışta."),
    ("sub.connection", "Ağınızdaki başka bir bilgisayarla eşleştirin."),
    ("sub.explore", "Her TwinDesk özelliği ve yerel portun geldiği nokta."),
    ("sub.devices", "Bağlı olduğunuz bilgisayar."),
    ("sub.phone", "ADB üzerinden Android — tam telefon köprüsü için temel."),
    ("sub.drop", "Bağlı cihazınızla mesajlar ve bağlantılar."),
    ("sub.screen", "Bu bilgisayarın ekranı, yerel olarak yakalandı."),
    ("sub.clipboard", "Bir bilgisayarda kopyalayın, diğerinde yapıştırın."),
    ("sub.files", "Bilgisayarlar arasında dosya gönderin."),
    ("sub.notifications", "Masanızda neler oldu."),
    ("sub.rezume", "Diğer bilgisayarda kaldığınız yerden devam edin."),
    ("sub.web", "Ağınızdaki herhangi bir tarayıcıdan katılın — durum ve Drop."),
    ("sub.multi", "Tek masada tüm cihazlar — şimdi topoloji, sonra eşzamanlı mesh."),
    ("sub.iossign", "iPhone veya iPad ile katılın — TwinDesk Web için QR hazır; ANCS ve uygulama planlı."),
    ("sub.terminal", "Komutları bu veya bağlı bilgisayarda çalıştırın."),
    ("sub.roadmap", "TwinDesk Web, Mesh, telefonlar ve yol haritası."),
    ("sub.debug", "Sorun giderme için bağlantı noktaları, yollar, bellek ve son olaylar."),
    ("sub.general", "TwinDesk Native'i kendinize göre yapın."),
    ("sub.about", "Düşük RAM'li yerel TwinDesk."),
    ("sub.api", "TwinDesk Native'i yerel bir JSON API ile betiklerden otomatikleştirin."),
    ("sub.deck", "En sık yaptıklarınız için büyük düğmeler — dokunmatik panel."),
    ("sub.cursor", "İşaretçileri paylaşın, ekran kenarlarında devredin ve diğer bilgisayarın faresini ve klavyesini kontrol edin."),
    ("sub.keyboard", "Tuşları, kombinasyonları ve metni yönlendirilen giriş bilgisayarına gönderin — dokunmatik ekranlar için sanal klavye."),
];

const ZH: &[(&str, &str)] = table![
    ("sub.home", "设备一览。"),
    ("sub.connection", "与网络中的另一台电脑配对。"),
    ("sub.explore", "TwinDesk 的全部功能以及原生移植进度。"),
    ("sub.devices", "你正在连接的电脑。"),
    ("sub.phone", "通过 ADB 连接 Android —— 完整手机桥接的基础。"),
    ("sub.drop", "与已连接设备互发消息和链接。"),
    ("sub.screen", "本机屏幕的本地捕获。"),
    ("sub.clipboard", "在一台电脑复制，在另一台粘贴。"),
    ("sub.files", "在电脑之间发送文件。"),
    ("sub.notifications", "桌面上发生了什么。"),
    ("sub.rezume", "在另一台电脑上接着上次的工作。"),
    ("sub.web", "从网络中的任意浏览器加入 —— 状态与 Drop。"),
    ("sub.multi", "一张桌面上的所有设备 —— 目前是拓扑视图，稍后支持同时 Mesh。"),
    ("sub.iossign", "加入 iPhone 或 iPad —— 现已支持二维码打开 TwinDesk Web；ANCS 和应用在计划中。"),
    ("sub.terminal", "在本机或已连接的电脑上运行命令。"),
    ("sub.roadmap", "TwinDesk Web、Mesh、手机与未来规划。"),
    ("sub.debug", "端口、路径、实时内存和最近事件，用于排查问题。"),
    ("sub.general", "把 TwinDesk Native 变成你的。"),
    ("sub.about", "低内存的原生 TwinDesk。"),
    ("sub.api", "通过本机 JSON API 用脚本自动化 TwinDesk Native。"),
    ("sub.deck", "常用操作的大按钮 —— 触控友好的控制台。"),
    ("sub.cursor", "共享指针、在屏幕边缘移交，并控制另一台电脑的鼠标和键盘。"),
    ("sub.keyboard", "向路由的输入电脑发送按键、组合键和文字 —— 触控屏虚拟键盘。"),
];

const JA: &[(&str, &str)] = table![
    ("sub.home", "デバイスをひと目で。"),
    ("sub.connection", "ネットワーク上の別のコンピューターとペアリングします。"),
    ("sub.explore", "TwinDesk のすべての機能とネイティブ移植の進捗。"),
    ("sub.devices", "接続中のコンピューター。"),
    ("sub.phone", "ADB 経由の Android — 完全な電話ブリッジの土台。"),
    ("sub.drop", "接続したデバイスとのメッセージとリンク。"),
    ("sub.screen", "このコンピューターの画面をローカルでキャプチャ。"),
    ("sub.clipboard", "一方でコピーし、もう一方で貼り付け。"),
    ("sub.files", "コンピューター間でファイルを送信。"),
    ("sub.notifications", "デスクで起きたこと。"),
    ("sub.rezume", "もう一方のコンピューターの続きから再開。"),
    ("sub.web", "ネットワーク上の任意のブラウザーから参加 — ステータスと Drop。"),
    ("sub.multi", "すべてのデバイスを 1 つのデスクに — 今はトポロジー、後で同時 Mesh。"),
    ("sub.iossign", "iPhone や iPad から参加 — TwinDesk Web への QR は対応済み、ANCS とアプリは予定。"),
    ("sub.terminal", "このコンピューターまたは接続先でコマンドを実行。"),
    ("sub.roadmap", "TwinDesk Web、Mesh、電話、そして今後の予定。"),
    ("sub.debug", "トラブルシューティング用のポート、パス、メモリ、最近のイベント。"),
    ("sub.general", "TwinDesk Native を自分好みに。"),
    ("sub.about", "低メモリのネイティブ TwinDesk。"),
    ("sub.api", "ローカルの JSON API でスクリプトから TwinDesk Native を自動化。"),
    ("sub.deck", "よく使う操作を大きなボタンで — タッチ操作向けのデッキ。"),
    ("sub.cursor", "ポインターを共有し、画面の端で引き継ぎ、もう一方のコンピューターのマウスとキーボードを操作します。"),
    ("sub.keyboard", "ルーティングされた入力先コンピューターへキー・組み合わせ・文字を送信 — タッチスクリーン向け仮想キーボード。"),
];

const KO: &[(&str, &str)] = table![
    ("sub.home", "기기를 한눈에."),
    ("sub.connection", "네트워크의 다른 컴퓨터와 페어링하세요."),
    ("sub.explore", "모든 TwinDesk 기능과 네이티브 포팅 진행 상황."),
    ("sub.devices", "연결된 컴퓨터."),
    ("sub.phone", "ADB를 통한 Android — 완전한 휴대폰 브리지의 기반."),
    ("sub.drop", "연결된 기기와 메시지 및 링크."),
    ("sub.screen", "이 컴퓨터의 화면을 로컬에서 캡처."),
    ("sub.clipboard", "한 컴퓨터에서 복사하고 다른 컴퓨터에 붙여넣기."),
    ("sub.files", "컴퓨터 간에 파일 보내기."),
    ("sub.notifications", "책상에서 일어난 일."),
    ("sub.rezume", "다른 컴퓨터에서 하던 작업을 이어서."),
    ("sub.web", "네트워크의 어떤 브라우저에서든 참여 — 상태 및 Drop."),
    ("sub.multi", "한 책상 위의 모든 기기 — 지금은 토폴로지, 나중에는 동시 Mesh."),
    ("sub.iossign", "iPhone 또는 iPad로 참여 — TwinDesk Web QR 지원, ANCS와 앱은 예정."),
    ("sub.terminal", "이 컴퓨터 또는 연결된 컴퓨터에서 명령 실행."),
    ("sub.roadmap", "TwinDesk Web, Mesh, 휴대폰 그리고 앞으로의 계획."),
    ("sub.debug", "문제 해결을 위한 포트, 경로, 실시간 메모리, 최근 이벤트."),
    ("sub.general", "TwinDesk Native를 내 것으로."),
    ("sub.about", "저메모리 네이티브 TwinDesk."),
    ("sub.api", "로컬 JSON API로 스크립트에서 TwinDesk Native를 자동화하세요."),
    ("sub.deck", "자주 하는 작업을 위한 큰 버튼 — 터치 친화적 덱."),
    ("sub.cursor", "포인터를 공유하고 화면 가장자리에서 넘기며 다른 컴퓨터의 마우스와 키보드를 제어하세요."),
    ("sub.keyboard", "라우팅된 입력 컴퓨터로 키, 조합, 텍스트를 보내세요 — 터치스크린용 가상 키보드."),
];

const HI: &[(&str, &str)] = table![
    ("sub.home", "आपके डिवाइस, एक नज़र में।"),
    ("sub.connection", "अपने नेटवर्क के दूसरे कंप्यूटर से पेयर करें।"),
    ("sub.explore", "TwinDesk की हर सुविधा और नेटिव पोर्ट की प्रगति।"),
    ("sub.devices", "वह कंप्यूटर जिससे आप जुड़े हैं।"),
    ("sub.phone", "ADB के ज़रिए Android — पूर्ण फ़ोन ब्रिज की नींव।"),
    ("sub.drop", "जुड़े डिवाइस के साथ संदेश और लिंक।"),
    ("sub.screen", "इस कंप्यूटर की स्क्रीन, स्थानीय रूप से कैप्चर।"),
    ("sub.clipboard", "एक कंप्यूटर पर कॉपी करें, दूसरे पर पेस्ट करें।"),
    ("sub.files", "कंप्यूटरों के बीच फ़ाइलें भेजें।"),
    ("sub.notifications", "आपके डेस्क पर क्या हुआ।"),
    ("sub.rezume", "दूसरे कंप्यूटर पर जहाँ छोड़ा था वहीं से जारी रखें।"),
    ("sub.web", "नेटवर्क के किसी भी ब्राउज़र से जुड़ें — स्थिति और Drop।"),
    ("sub.multi", "एक डेस्क पर सभी डिवाइस — अभी टोपोलॉजी, बाद में एक साथ Mesh।"),
    ("sub.iossign", "iPhone या iPad से जुड़ें — TwinDesk Web के लिए QR अब उपलब्ध; ANCS और ऐप योजना में।"),
    ("sub.terminal", "इस या जुड़े कंप्यूटर पर कमांड चलाएँ।"),
    ("sub.roadmap", "TwinDesk Web, Mesh, फ़ोन और आगे का रास्ता।"),
    ("sub.debug", "समस्या-निवारण के लिए पोर्ट, पथ, लाइव मेमोरी और हाल की घटनाएँ।"),
    ("sub.general", "TwinDesk Native को अपना बनाएँ।"),
    ("sub.about", "कम RAM वाला नेटिव TwinDesk।"),
    ("sub.api", "लोकल JSON API के ज़रिए स्क्रिप्ट से TwinDesk Native को स्वचालित करें।"),
    ("sub.deck", "सबसे आम कामों के लिए बड़े बटन — टच-फ्रेंडली डेक।"),
    ("sub.cursor", "पॉइंटर साझा करें, स्क्रीन किनारों पर हैंडऑफ़ करें और दूसरे कंप्यूटर के माउस व कीबोर्ड नियंत्रित करें।"),
    ("sub.keyboard", "रूट किए गए इनपुट कंप्यूटर पर कुंजियाँ, संयोजन और टेक्स्ट भेजें — टचस्क्रीन के लिए वर्चुअल कीबोर्ड।"),
];

const ID: &[(&str, &str)] = table![
    ("sub.home", "Perangkat Anda sekilas pandang."),
    ("sub.connection", "Pasangkan dengan komputer lain di jaringan Anda."),
    ("sub.explore", "Semua fitur TwinDesk dan kemajuan port native."),
    ("sub.devices", "Komputer yang sedang Anda sambungkan."),
    ("sub.phone", "Android lewat ADB — dasar untuk jembatan ponsel lengkap."),
    ("sub.drop", "Pesan dan tautan dengan perangkat yang terhubung."),
    ("sub.screen", "Layar komputer ini, diambil secara lokal."),
    ("sub.clipboard", "Salin di satu komputer, tempel di komputer lain."),
    ("sub.files", "Kirim file antar komputer."),
    ("sub.notifications", "Apa yang terjadi di meja Anda."),
    ("sub.rezume", "Lanjutkan dari tempat Anda berhenti di komputer lain."),
    ("sub.web", "Gabung dari browser apa pun di jaringan — status dan Drop."),
    ("sub.multi", "Semua perangkat di satu meja — topologi sekarang, mesh bersamaan nanti."),
    ("sub.iossign", "Gabung dari iPhone atau iPad — QR ke TwinDesk Web sudah ada; ANCS dan aplikasi direncanakan."),
    ("sub.terminal", "Jalankan perintah di komputer ini atau yang terhubung."),
    ("sub.roadmap", "TwinDesk Web, Mesh, ponsel, dan rencana ke depan."),
    ("sub.debug", "Port, jalur, memori langsung, dan kejadian terbaru untuk pemecahan masalah."),
    ("sub.general", "Jadikan TwinDesk Native milik Anda."),
    ("sub.about", "TwinDesk native hemat RAM."),
    ("sub.api", "Otomatiskan TwinDesk Native dari skrip melalui API JSON lokal."),
    ("sub.deck", "Tombol besar untuk hal yang paling sering Anda lakukan — dek ramah sentuh."),
    ("sub.cursor", "Bagikan penunjuk, serahkan di tepi layar, dan kendalikan mouse serta keyboard komputer lain."),
    ("sub.keyboard", "Kirim tombol, kombinasi, dan teks ke komputer input yang dirutekan — keyboard virtual untuk layar sentuh."),
];

const PL: &[(&str, &str)] = table![
    ("sub.home", "Twoje urządzenia w skrócie."),
    ("sub.connection", "Sparuj z innym komputerem w swojej sieci."),
    ("sub.explore", "Wszystkie funkcje TwinDesk i postęp natywnego portu."),
    ("sub.devices", "Komputer, z którym jesteś połączony."),
    ("sub.phone", "Android przez ADB — podstawa pełnego mostu telefonu."),
    ("sub.drop", "Wiadomości i linki z połączonym urządzeniem."),
    ("sub.screen", "Ekran tego komputera, przechwycony lokalnie."),
    ("sub.clipboard", "Kopiuj na jednym komputerze, wklejaj na drugim."),
    ("sub.files", "Wysyłaj pliki między komputerami."),
    ("sub.notifications", "Co wydarzyło się na biurku."),
    ("sub.rezume", "Kontynuuj tam, gdzie skończyłeś na drugim komputerze."),
    ("sub.web", "Dołącz z dowolnej przeglądarki w sieci — status i Drop."),
    ("sub.multi", "Wszystkie urządzenia na jednym biurku — teraz topologia, później jednoczesny Mesh."),
    ("sub.iossign", "Dołącz z iPhone'a lub iPada — QR do TwinDesk Web już jest; ANCS i aplikacja w planach."),
    ("sub.terminal", "Uruchamiaj polecenia na tym lub połączonym komputerze."),
    ("sub.roadmap", "TwinDesk Web, Mesh, telefony i dalsze plany."),
    ("sub.debug", "Porty, ścieżki, pamięć na żywo i ostatnie zdarzenia do diagnostyki."),
    ("sub.general", "Dostosuj TwinDesk Native do siebie."),
    ("sub.about", "Natywny TwinDesk o niskim zużyciu pamięci."),
    ("sub.api", "Automatyzuj TwinDesk Native ze skryptów przez lokalne API JSON."),
    ("sub.deck", "Duże przyciski do najczęstszych zadań — panel przyjazny dotykowi."),
    ("sub.cursor", "Udostępniaj wskaźniki, przekazuj na krawędziach ekranu i steruj myszą oraz klawiaturą drugiego komputera."),
    ("sub.keyboard", "Wysyłaj klawisze, kombinacje i tekst do wskazanego komputera wejściowego — wirtualna klawiatura dla ekranów dotykowych."),
];

const SV: &[(&str, &str)] = table![
    ("sub.home", "Dina enheter i en överblick."),
    ("sub.connection", "Parkoppla med en annan dator i ditt nätverk."),
    ("sub.explore", "Alla TwinDesk-funktioner och hur långt den inbyggda porten har kommit."),
    ("sub.devices", "Datorn du är ansluten till."),
    ("sub.phone", "Android via ADB — grund för den fulla telefonbryggan."),
    ("sub.drop", "Meddelanden och länkar med din anslutna enhet."),
    ("sub.screen", "Den här datorns skärm, fångad lokalt."),
    ("sub.clipboard", "Kopiera på en dator, klistra in på den andra."),
    ("sub.files", "Skicka filer mellan datorer."),
    ("sub.notifications", "Vad som hände på ditt skrivbord."),
    ("sub.rezume", "Fortsätt där du slutade på den andra datorn."),
    ("sub.web", "Gå med från valfri webbläsare i nätverket — status och Drop."),
    ("sub.multi", "Alla enheter på ett skrivbord — topologi nu, samtidig mesh senare."),
    ("sub.iossign", "Gå med från iPhone eller iPad — QR till TwinDesk Web finns; ANCS och appen är planerade."),
    ("sub.terminal", "Kör kommandon på den här eller den anslutna datorn."),
    ("sub.roadmap", "TwinDesk Web, Mesh, telefoner och vägen framåt."),
    ("sub.debug", "Portar, sökvägar, live-minne och senaste händelser för felsökning."),
    ("sub.general", "Gör TwinDesk Native till ditt."),
    ("sub.about", "Minneseffektivt inbyggt TwinDesk."),
    ("sub.api", "Automatisera TwinDesk Native från skript via ett lokalt JSON-API."),
    ("sub.deck", "Stora knappar för det du gör oftast — touchvänlig panel."),
    ("sub.cursor", "Dela pekare, lämna över vid skärmkanter och styr den andra datorns mus och tangentbord."),
    ("sub.keyboard", "Skicka tangenter, kombinationer och text till den routade inmatningsdatorn — ett virtuellt tangentbord för pekskärmar."),
];

const UK: &[(&str, &str)] = table![
    ("sub.home", "Ваші пристрої з першого погляду."),
    ("sub.connection", "Підключіться до іншого комп'ютера у вашій мережі."),
    ("sub.explore", "Усі функції TwinDesk і прогрес нативного порту."),
    ("sub.devices", "Комп'ютер, до якого ви підключені."),
    ("sub.phone", "Android через ADB — основа для повного моста телефону."),
    ("sub.drop", "Повідомлення та посилання з підключеним пристроєм."),
    ("sub.screen", "Екран цього комп'ютера, захоплений локально."),
    ("sub.clipboard", "Копіюйте на одному комп'ютері, вставляйте на іншому."),
    ("sub.files", "Надсилайте файли між комп'ютерами."),
    ("sub.notifications", "Що сталося на вашому столі."),
    ("sub.rezume", "Продовжте з того місця, де зупинилися на іншому комп'ютері."),
    ("sub.web", "Приєднуйтесь з будь-якого браузера мережі — статус і Drop."),
    ("sub.multi", "Усі пристрої на одному столі — зараз топологія, згодом одночасний Mesh."),
    ("sub.iossign", "Приєднайте iPhone чи iPad — QR до TwinDesk Web уже є; ANCS і застосунок у планах."),
    ("sub.terminal", "Виконуйте команди на цьому або підключеному комп'ютері."),
    ("sub.roadmap", "TwinDesk Web, Mesh, телефони та подальші плани."),
    ("sub.debug", "Порти, шляхи, пам'ять у реальному часі й останні події для діагностики."),
    ("sub.general", "Зробіть TwinDesk Native своїм."),
    ("sub.about", "Нативний TwinDesk із низьким споживанням пам'яті."),
    ("sub.api", "Автоматизуйте TwinDesk Native зі скриптів через локальний JSON API."),
    ("sub.deck", "Великі кнопки для частих дій — сенсорний пульт."),
    ("sub.cursor", "Діліться вказівниками, передавайте на краях екрана та керуйте мишею й клавіатурою іншого комп'ютера."),
    ("sub.keyboard", "Надсилайте клавіші, комбінації та текст на вибраний комп'ютер вводу — віртуальна клавіатура для сенсорних екранів."),
];

const VI: &[(&str, &str)] = table![
    ("sub.home", "Thiết bị của bạn trong nháy mắt."),
    ("sub.connection", "Ghép nối với máy tính khác trong mạng của bạn."),
    ("sub.explore", "Mọi tính năng TwinDesk và tiến độ bản native."),
    ("sub.devices", "Máy tính bạn đang kết nối."),
    ("sub.phone", "Android qua ADB — nền tảng cho cầu nối điện thoại đầy đủ."),
    ("sub.drop", "Tin nhắn và liên kết với thiết bị đã kết nối."),
    ("sub.screen", "Màn hình của máy này, chụp cục bộ."),
    ("sub.clipboard", "Sao chép trên một máy, dán trên máy kia."),
    ("sub.files", "Gửi tệp giữa các máy tính."),
    ("sub.notifications", "Những gì đã xảy ra trên bàn làm việc của bạn."),
    ("sub.rezume", "Tiếp tục nơi bạn đã dừng trên máy tính kia."),
    ("sub.web", "Tham gia từ bất kỳ trình duyệt nào trong mạng — trạng thái và Drop."),
    ("sub.multi", "Mọi thiết bị trên một bàn — hiện là sơ đồ, sau này là mesh đồng thời."),
    ("sub.iossign", "Tham gia từ iPhone hoặc iPad — đã có QR tới TwinDesk Web; ANCS và ứng dụng đang được lên kế hoạch."),
    ("sub.terminal", "Chạy lệnh trên máy này hoặc máy đã kết nối."),
    ("sub.roadmap", "TwinDesk Web, Mesh, điện thoại và chặng đường phía trước."),
    ("sub.debug", "Cổng, đường dẫn, bộ nhớ trực tiếp và sự kiện gần đây để khắc phục sự cố."),
    ("sub.general", "Cá nhân hóa TwinDesk Native."),
    ("sub.about", "TwinDesk native tiết kiệm RAM."),
    ("sub.api", "Tự động hóa TwinDesk Native từ script qua API JSON cục bộ."),
    ("sub.deck", "Nút lớn cho những việc bạn làm nhiều nhất — bảng điều khiển thân thiện cảm ứng."),
    ("sub.cursor", "Chia sẻ con trỏ, chuyển giao ở mép màn hình và điều khiển chuột, bàn phím của máy kia."),
    ("sub.keyboard", "Gửi phím, tổ hợp và văn bản tới máy nhận nhập liệu đã định tuyến — bàn phím ảo cho màn hình cảm ứng."),
];

fn sub_key(page: Page) -> &'static str {
    match page {
        Page::Home => "sub.home",
        Page::Deck => "sub.deck",
        Page::Connection => "sub.connection",
        Page::Explore => "sub.explore",
        Page::Devices => "sub.devices",
        Page::Phone => "sub.phone",
        Page::Drop => "sub.drop",
        Page::Screen => "sub.screen",
        Page::Cursor => "sub.cursor",
        Page::Keyboard => "sub.keyboard",
        Page::Clipboard => "sub.clipboard",
        Page::Files => "sub.files",
        Page::Notifications => "sub.notifications",
        Page::Rezume => "sub.rezume",
        Page::Web => "sub.web",
        Page::Mesh => "sub.multi",
        Page::Iphone => "sub.iossign",
        Page::Terminal => "sub.terminal",
        Page::Roadmap => "sub.roadmap",
        Page::Debug => "sub.debug",
        Page::Settings => "sub.general",
        Page::About => "sub.about",
        Page::Api => "sub.api",
    }
}

fn table(lang: &str) -> &'static [(&'static str, &'static str)] {
    match lang {
        "de" => DE, "es" => ES, "fr" => FR, "it" => IT, "pt" => PT, "nl" => NL,
        "ru" => RU, "tr" => TR, "zh" => ZH, "ja" => JA, "ko" => KO, "hi" => HI, "id" => ID,
        "pl" => PL, "sv" => SV, "uk" => UK, "vi" => VI,
        _ => EN,
    }
}

/// Translated page subtitle, falling back to English when a key is missing.
pub fn page_subtitle(page: Page, lang: &str) -> String {
    let key = sub_key(page);
    table(lang)
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .or_else(|| EN.iter().find(|(k, _)| *k == key).map(|(_, v)| *v))
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_subtitle() {
        assert_eq!(table("en").len(), 23);
        for (code, _) in crate::services::i18n::LANGS {
            let tbl = table(code);
            assert_eq!(tbl.len(), 23, "language {code} has {} subtitle entries", tbl.len());
            for page in Page::all() {
                let s = page_subtitle(page, code);
                assert!(!s.is_empty(), "missing subtitle for {:?} in {code}", page);
                assert!(!s.contains("sub."), "untranslated key leaked for {code}");
            }
        }
    }

    #[test]
    fn known_subtitle_translations_and_fallback() {
        assert_eq!(page_subtitle(Page::Settings, "en"), "Make TwinDesk Native yours.");
        assert_eq!(page_subtitle(Page::Settings, "de"), "Machen Sie TwinDesk Native zu Ihrem.");
        assert_eq!(page_subtitle(Page::Home, "zh"), "设备一览。");
        assert_eq!(page_subtitle(Page::Settings, "pl"), "Dostosuj TwinDesk Native do siebie.");
        assert_eq!(page_subtitle(Page::Files, "vi"), "Gửi tệp giữa các máy tính.");
        assert_eq!(page_subtitle(Page::Home, "xx"), "Your devices, at a glance.");
    }
}
