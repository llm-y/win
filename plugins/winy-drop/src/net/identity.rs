//! Who this PC is on the network: a key and a certificate made at every start and kept only in memory. A device is known by the
//! SHA-256 of its certificate (LocalSend's "fingerprint"), so there is no authority and no name to check.
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig, SignatureScheme};
use sha2::{Digest, Sha256};
use std::sync::Arc;

pub struct Identity {
    pub fingerprint: String,
    pub server: Arc<ServerConfig>,
    provider: Arc<CryptoProvider>,
    cert: CertificateDer<'static>,
    key: Vec<u8>,
}

pub fn fingerprint(cert: &[u8]) -> String {
    hex(&Sha256::digest(cert))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

/// The library LocalSend uses as well. Marked deprecated for having no post-quantum key exchange; the other one needs a C and
/// assembler toolchain on every build machine.
#[allow(deprecated)]
fn provider() -> CryptoProvider {
    rustls::crypto::ring::default_provider()
}

/// 128 random bits.
pub fn token() -> String {
    let mut b = [0; 16];
    provider().secure_random.fill(&mut b).expect("no random numbers"); // then there is no encryption either
    hex(&b)
}

fn private(key: &[u8]) -> PrivateKeyDer<'static> {
    PrivatePkcs8KeyDer::from(key.to_vec()).into()
}

impl Identity {
    pub fn new() -> Result<Self, String> {
        let provider = Arc::new(provider());
        let pair = rcgen::KeyPair::generate().map_err(|e| e.to_string())?;
        let mut params = rcgen::CertificateParams::default();
        params.distinguished_name = rcgen::DistinguishedName::new();
        params.distinguished_name.push(rcgen::DnType::CommonName, "LocalSend User"); // what every LocalSend device calls itself
        let cert = params.self_signed(&pair).map_err(|e| e.to_string())?.der().clone();
        let key = pair.serialize_der();
        let server = ServerConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .with_client_cert_verifier(Arc::new(Peer { expected: None, provider: provider.clone() }))
            .with_single_cert(vec![cert.clone()], private(&key))
            .map_err(|e| e.to_string())?;
        Ok(Self { fingerprint: fingerprint(&cert), server: Arc::new(server), provider, cert, key })
    }

    /// The handshake fails, before anything is sent, unless the other side proves it has the certificate `expected`.
    pub fn client(&self, expected: Option<&str>) -> Result<Arc<ClientConfig>, String> {
        let peer = Peer { expected: expected.map(str::to_ascii_uppercase), provider: self.provider.clone() };
        let c = ClientConfig::builder_with_provider(self.provider.clone())
            .with_safe_default_protocol_versions()
            .map_err(|e| e.to_string())?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(peer))
            .with_client_auth_cert(vec![self.cert.clone()], private(&self.key))
            .map_err(|e| e.to_string())?;
        Ok(Arc::new(c))
    }
}

/// Checks that the other side holds the key of the certificate it shows, and that it is the expected one if there is one.
#[derive(Debug)]
struct Peer {
    expected: Option<String>,
    provider: Arc<CryptoProvider>,
}

impl Peer {
    fn known(&self, cert: &CertificateDer<'_>) -> Result<(), Error> {
        match &self.expected {
            Some(e) if *e != fingerprint(cert) => Err(Error::InvalidCertificate(CertificateError::ApplicationVerificationFailure)),
            _ => Ok(()),
        }
    }

    fn tls12(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        verify_tls12_signature(m, c, d, &self.provider.signature_verification_algorithms)
    }

    fn tls13(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        verify_tls13_signature(m, c, d, &self.provider.signature_verification_algorithms)
    }

    fn schemes(&self) -> Vec<SignatureScheme> {
        self.provider.signature_verification_algorithms.supported_schemes()
    }
}

impl ServerCertVerifier for Peer {
    fn verify_server_cert(&self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, Error> {
        self.known(cert).map(|()| ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.tls12(m, c, d)
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.tls13(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.schemes()
    }
}

impl ClientCertVerifier for Peer {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }
    /// Older LocalSend versions show none; they are then asked back before they are listed (`discover`).
    fn client_auth_mandatory(&self) -> bool {
        false
    }
    fn verify_client_cert(&self, _: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: UnixTime) -> Result<ClientCertVerified, Error> {
        Ok(ClientCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.tls12(m, c, d)
    }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, d: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.tls13(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.schemes()
    }
}
