//! TLS-over-TCP configuration for the file channel, reusing the device's
//! DTLS identity. Trust mirrors the DTLS layer, with one addition:
//!
//! - Server side: the client certificate's fingerprint must be an
//!   authorized peer, exactly like the DTLS listener.
//! - Client side: the server certificate's fingerprint must equal the one
//!   observed on the live DTLS session to that peer (the DTLS dialer itself
//!   skips server verification).

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use mousehop_ipc::IncomingPeerConfig;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{
    ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig, SignatureScheme,
};
use webrtc_dtls::crypto::Certificate;

use crate::crypto::generate_fingerprint;

pub(crate) type AuthorizedPeers = Arc<RwLock<HashMap<String, IncomingPeerConfig>>>;

/// Name sent as SNI; certificates are pinned by fingerprint, not name.
pub(crate) const SERVER_NAME: &str = "mousehop";

fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn identity(cert: &Certificate) -> (Vec<CertificateDer<'static>>, PrivateKeyDer<'static>) {
    let chain = cert
        .certificate
        .iter()
        .map(|c| CertificateDer::from(c.as_ref().to_vec()))
        .collect();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        cert.private_key.serialized_der.clone(),
    ));
    (chain, key)
}

pub(crate) fn random_u64() -> u64 {
    let mut bytes = [0u8; 8];
    rustls::crypto::ring::default_provider()
        .secure_random
        .fill(&mut bytes)
        .expect("system RNG");
    u64::from_ne_bytes(bytes)
}

#[derive(Debug)]
struct AuthorizedClients {
    authorized: AuthorizedPeers,
    algorithms: WebPkiSupportedAlgorithms,
}

impl ClientCertVerifier for AuthorizedClients {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        let fingerprint = generate_fingerprint(end_entity);
        if self
            .authorized
            .read()
            .expect("lock")
            .contains_key(&fingerprint)
        {
            Ok(ClientCertVerified::assertion())
        } else {
            log::warn!("file channel: rejecting unauthorized client {fingerprint}");
            Err(Error::General("unauthorized peer".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

#[derive(Debug)]
struct PinnedServer {
    fingerprint: String,
    algorithms: WebPkiSupportedAlgorithms,
}

impl ServerCertVerifier for PinnedServer {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let fingerprint = generate_fingerprint(end_entity);
        if fingerprint == self.fingerprint {
            Ok(ServerCertVerified::assertion())
        } else {
            log::warn!(
                "file channel: server fingerprint {fingerprint} does not match DTLS peer {}",
                self.fingerprint
            );
            Err(Error::General("server fingerprint mismatch".into()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &self.algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

pub(crate) fn server_config(
    cert: &Certificate,
    authorized: AuthorizedPeers,
) -> Result<Arc<ServerConfig>, Error> {
    let provider = provider();
    let verifier = Arc::new(AuthorizedClients {
        authorized,
        algorithms: provider.signature_verification_algorithms,
    });
    let (chain, key) = identity(cert);
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_client_cert_verifier(verifier)
        .with_single_cert(chain, key)?;
    Ok(Arc::new(config))
}

pub(crate) fn client_config(
    cert: &Certificate,
    server_fingerprint: String,
) -> Result<Arc<ClientConfig>, Error> {
    let provider = provider();
    let verifier = Arc::new(PinnedServer {
        fingerprint: server_fingerprint,
        algorithms: provider.signature_verification_algorithms,
    });
    let (chain, key) = identity(cert);
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_client_auth_cert(chain, key)?;
    Ok(Arc::new(config))
}
