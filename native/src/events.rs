// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// Events sent from background threads to the UI thread.
use crate::model::Peer;

#[derive(Clone, Debug)]
pub struct ClipImage {
    pub width: usize,
    pub height: usize,
    pub png: Vec<u8>,
}

#[derive(Clone, Debug)]
pub enum NetEvent {
    PeerFound,
    Connected { peer_id: String, name: String, address: String },
    Disconnected { peer_id: String, reason: String },
    Paired(Peer),
    PairingResult { ok: bool, message: String },
    ClipReceived { from: String, text: String },
    ClipImageReceived { from: String, width: usize, height: usize, png: Vec<u8> },
    ScreenFrameReceived { width: usize, height: usize, png: Vec<u8> },
    VideoFrameReceived { width: usize, height: usize, key: bool, pts_ms: u64, data: Vec<u8>, codec: String },
    /// One Opus packet (48 kHz stereo, 20 ms) of the other computer's shared sound.
    AudioFrameReceived { from: String, data: Vec<u8> },
    DropReceived { from: String, text: String },
    FileIncoming { id: String, name: String, size: u64, path: String },
    FileProgress { id: String, received: u64, total: u64, outgoing: bool },
    FileDone { id: String, name: String, path: String, outgoing: bool, error: Option<String> },
    TerminalResult { command: String, output: String, code: i32, ok: bool },
    RezumeReceived { from: String, kind: String, value: String, title: String },
    NotifyReceived { from: String, kind: String, title: String, body: String },
    PointerReceived { from: String, x: f32, y: f32 },
    DriveFileReceived { path: String, size: u64, ok: bool },
    DriveTrashed { path: String },
    /// Reply to a mesh-manager power request (lock/sleep/restart/shutdown).
    MeshPowerRes { id: String, ok: bool, message: String },
    Error(String),
}

#[derive(Clone, Debug)]
pub enum AppEvent {
    Net(NetEvent),
    ClipboardLocal(String),
    ClipboardLocalImage(ClipImage),
    WebDrop(String),
    WebInput { kind: String, x: f32, y: f32, value: String },
    /// Input received over the opt-in tdv2 UDP lane (already token-checked by the lane).
    LaneInput { kind: String, x: f32, y: f32, value: String },
    WebClip(String),
    WebClipImage(Vec<u8>),
    WebPaired { token: String },
    /// The Android companion app paired with a one-time code (token is stored in the settings).
    HubPaired { token: String, device: String },
    /// The paired companion app connected (or reconnected) to the phone hub.
    HubConnected { device: String },
    /// The companion app closed its phone-hub connection.
    HubDisconnected,
    /// A notification forwarded by the companion app.
    HubNotif { app: String, title: String, text: String },
    /// The companion app answered an SMS request.
    HubSmsResult { id: String, to: String, ok: bool, error: String },
    /// Result of a ReZume "Capture browser tab" attempt (URL or None).
    BrowserUrl(Option<String>),
    /// POST /api/notify from TwinDesk Web: (kind, title, body).
    WebNotify { kind: String, title: String, body: String },
    WebUpload { name: String, size: u64 },
    UpdateChecked(Result<crate::services::updater::UpdateCheck, String>),
    UpdateDownloaded(Result<crate::services::updater::DownloadReport, String>),
    PointerHanded { to: String },
    ApiNotify { kind: String, title: String, body: String },
    /// POST /v1/files/send: local paths to queue on the File Shelf (or Flick straight away).
    ApiSendFiles { paths: Vec<String>, flick: bool },
    /// POST /v1/connect: connect to host:port (optionally with the host's 6-digit pairing code).
    ApiConnect { addr: String, code: Option<String> },
    /// POST /v1/pairing: turn this computer's pairing mode (host code) on or off.
    ApiPairing { on: bool },
    PhoneFrame(Vec<u8>),
    /// One decoded RGBA frame from the in-app H.264 phone stream.
    PhoneStreamFrame { width: usize, height: usize, rgba: Vec<u8> },
    /// The phone stream worker finished (error is set when it stopped because of a problem).
    PhoneStreamEnded { error: Option<String> },
    /// One decoded RGBA frame from the scrcpy protocol stream.
    ScrcpyFrame { width: usize, height: usize, rgba: Vec<u8> },
    /// The scrcpy session ended (error is set when it stopped because of a problem).
    ScrcpyEnded { error: Option<String> },
    TerminalDone { command: String, output: String, code: i32, remote: bool, ssh: bool },
    /// Real TwinDesk for Android SAS pairing code (empty while waiting for the phone's nonce).
    UpstreamPairCode { code: String, device: String },
    /// An Android device paired over the upstream WSS protocol and started a session.
    UpstreamConnected { device: String, os: String },
    UpstreamDisconnected { device: String },
    /// The Android device asked for the PC's current clipboard text.
    UpstreamClipRequest,
    /// The Android device sent its `drop.hi` message id list; reply with `drop.msgs`.
    UpstreamDropHi,
    /// Phone info reported by an Android device on connect.
    UpstreamPhoneInfo { model: String, maker: String, battery: u64 },
}
