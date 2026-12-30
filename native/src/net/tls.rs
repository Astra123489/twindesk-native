// TwinDesk Native — Copyright (C) 2026 TwinDesk Native contributors. GPL-3.0.
// TLS transport for native peer sessions: self-signed identity per installation, pinned on reconnect.
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::{ClientConfig, ClientConnection, DigitallySignedStruct, Error as TlsError, ServerConfig, ServerConnection, SignatureScheme};
use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::{Arc, Mutex};

pub struct Identity {
    cert_der: Vec<u8>,
    key_der: Vec<u8>,
    pub fingerprint: Vec<u8>,
}

impl Identity {
    pub fn load_or_create(dir: &Path) -> Result<Self, String> {
        let cert_path = dir.join("tls-cert.der");
        let key_path = dir.join("tls-key.der");
        let (cert_der, key_der) = match (fs::read(&cert_path), fs::read(&key_path)) {
            (Ok(c), Ok(k)) if !c.is_empty() && !k.is_empty() => (c, k),
            _ => {
                let ck = rcgen::generate_simple_self_signed(vec!["twindesk-native".to_string()]).map_err(|e| format!("cert generate: {e}"))?;
                let c = ck.cert.der().to_vec();
                let k = ck.key_pair.serialize_der();
                let _ = fs::create_dir_all(dir);
                let _ = fs::write(&cert_path, &c);
                let _ = fs::write(&key_path, &k);
                (c, k)
            }
        };
        let fingerprint = fingerprint(&cert_der);
        Ok(Self { cert_der, key_der, fingerprint })
    }
}

pub fn fingerprint(der: &[u8]) -> Vec<u8> {
    // SHA-256 of the DER certificate using ring.
    let digest = ring::digest::digest(&ring::digest::SHA256, der);
    digest.as_ref().to_vec()
}

pub fn fp_hex(fp: &[u8]) -> String {
    fp.iter().map(|b| format!("{b:02x}")).collect()
}

fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

pub fn server_config(id: &Identity) -> Result<Arc<ServerConfig>, String> {
    let cert = CertificateDer::from(id.cert_der.clone());
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(id.key_der.clone()));
    let cfg = ServerConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .map_err(|e| e.to_string())?;
    Ok(Arc::new(cfg))
}

#[derive(Debug)]
struct PinOrFirstUse {
    pinned: Option<Vec<u8>>,
    seen: Arc<Mutex<Option<Vec<u8>>>>,
    provider: Arc<rustls::crypto::CryptoProvider>,
}

impl ServerCertVerifier for PinOrFirstUse {
    fn verify_server_cert(&self, end_entity: &CertificateDer<'_>, _intermediates: &[CertificateDer<'_>], _server_name: &ServerName<'_>, _ocsp_response: &[u8], _now: UnixTime) -> Result<ServerCertVerified, TlsError> {
        let der = end_entity.as_ref().to_vec();
        if let Some(pin) = &self.pinned {
            if pin != &fingerprint(&der) {
                return Err(TlsError::General("peer certificate does not match the pinned fingerprint".into()));
            }
        }
        *self.seen.lock().unwrap() = Some(fingerprint(&der));
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }
    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.provider.signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

pub enum ConnStream {
    Client(rustls::StreamOwned<ClientConnection, TcpStream>),
    Server(rustls::StreamOwned<ServerConnection, TcpStream>),
}

impl Read for ConnStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            ConnStream::Client(s) => s.read(buf),
            ConnStream::Server(s) => s.read(buf),
        }
    }
}

impl Write for ConnStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            ConnStream::Client(s) => s.write(buf),
            ConnStream::Server(s) => s.write(buf),
        }
    }
    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            ConnStream::Client(s) => s.flush(),
            ConnStream::Server(s) => s.flush(),
        }
    }
}

impl ConnStream {
    pub fn set_read_timeout(&self, dur: Option<std::time::Duration>) {
        let sock = match self {
            ConnStream::Client(s) => &s.sock,
            ConnStream::Server(s) => &s.sock,
        };
        let _ = sock.set_read_timeout(dur);
    }
}

/// TLS server handshake for an accepted TCP connection.
pub fn accept(id: &Identity, stream: TcpStream) -> Result<ConnStream, String> {
    let cfg = server_config(id)?;
    let conn = ServerConnection::new(cfg).map_err(|e| e.to_string())?;
    let mut s = rustls::StreamOwned::new(conn, stream);
    let _ = s.sock.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    s.conn.complete_io(&mut s.sock).map_err(|e| format!("TLS handshake failed: {e}"))?;
    let _ = s.sock.set_read_timeout(Some(std::time::Duration::from_millis(15)));
    Ok(ConnStream::Server(s))
}

/// TLS client handshake. Returns the stream and the fingerprint of the certificate presented by the server.
pub fn connect(stream: TcpStream, pinned: Option<Vec<u8>>) -> Result<(ConnStream, Vec<u8>), String> {
    let seen = Arc::new(Mutex::new(None));
    let verifier = Arc::new(PinOrFirstUse { pinned, seen: seen.clone(), provider: provider() });
    let cfg = ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()
        .map_err(|e| e.to_string())?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    let name = ServerName::try_from("twindesk-native").map_err(|e| e.to_string())?;
    let conn = ClientConnection::new(Arc::new(cfg), name).map_err(|e| e.to_string())?;
    let mut s = rustls::StreamOwned::new(conn, stream);
    let _ = s.sock.set_read_timeout(Some(std::time::Duration::from_secs(10)));
    s.conn.complete_io(&mut s.sock).map_err(|e| format!("TLS handshake failed: {e}"))?;
    let _ = s.sock.set_read_timeout(Some(std::time::Duration::from_millis(15)));
    let fp = seen.lock().unwrap().clone().ok_or("TLS peer presented no certificate")?;
    Ok((ConnStream::Client(s), fp))
}
