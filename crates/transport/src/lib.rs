//! Shared service TLS. The caller authorizes the verified leaf fingerprint
//! against a provisioned identity. Ingress clients have no realm identity.
use anyhow::{Context, Result, ensure};
use axum::{
    Router,
    extract::connect_info::Connected,
    serve::{IncomingStream, Listener},
};
use futures_util::{FutureExt, StreamExt, future::BoxFuture, stream::FuturesUnordered};
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnectOptions, PgSslMode};
use std::{env, fs, io, net::SocketAddr, path::PathBuf, sync::Arc, time::Duration};
use tokio::{
    net::{TcpListener, TcpStream},
    time::timeout,
};
use tokio_rustls::{
    TlsAcceptor,
    rustls::{
        RootCertStore, ServerConfig,
        pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject},
        server::WebPkiClientVerifier,
    },
    server::TlsStream,
};

#[derive(Clone, Copy, Debug)]
pub struct Peer(pub Option<[u8; 32]>, pub std::net::IpAddr);

type Connection = (TlsStream<TcpStream>, Peer);
struct Secure {
    tcp: TcpListener,
    acceptor: TlsAcceptor,
    pending: FuturesUnordered<BoxFuture<'static, Option<Connection>>>,
}

impl Connected<IncomingStream<'_, Secure>> for Peer {
    fn connect_info(stream: IncomingStream<'_, Secure>) -> Self {
        *stream.remote_addr()
    }
}

impl Listener for Secure {
    type Io = TlsStream<TcpStream>;
    type Addr = Peer;
    fn local_addr(&self) -> io::Result<Peer> {
        Ok(Peer(None, self.tcp.local_addr()?.ip()))
    }
    async fn accept(&mut self) -> Connection {
        loop {
            tokio::select! {
            Some(done)=self.pending.next(), if !self.pending.is_empty()=>if let Some(connection)=done{return connection},
            (socket,address)=Listener::accept(&mut self.tcp),if self.pending.len()<64=>{
            let acceptor=self.acceptor.clone();
            self.pending.push(async move{
            let stream=timeout(Duration::from_secs(5),acceptor.accept(socket)).await.ok()?.ok()?;
            let peer=stream.get_ref().1.peer_certificates().and_then(|c|c.first()).map(|c|Sha256::digest(c.as_ref()).into());
            Some((stream,Peer(peer,address.ip().to_canonical())))
            }.boxed());
            }
            }
        }
    }
}

pub struct Identity {
    ca: Vec<u8>,
    cert: Vec<u8>,
    key: Vec<u8>,
}
impl Identity {
    pub fn load() -> Result<Self> {
        let dir = PathBuf::from(env::var("SERVICE_TLS_DIR")?);
        Ok(Self {
            ca: fs::read(env::var("INTERNAL_CA")?)?,
            cert: fs::read(dir.join("tls.crt"))?,
            key: fs::read(dir.join("tls.key"))?,
        })
    }
    pub fn client(&self) -> Result<reqwest::Client> {
        let mut pem = self.cert.clone();
        pem.extend_from_slice(&self.key);
        let mut builder = reqwest::Client::builder();
        if let Some(address) = env::var_os("ACCOUNT_CONNECT") {
            let target: SocketAddr = address
                .to_str()
                .context("Invalid account address")?
                .parse()?;
            builder = builder.resolve("accounts", target);
        }
        Ok(builder
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .tls_certs_only(reqwest::Certificate::from_pem_bundle(&self.ca)?)
            .identity(reqwest::Identity::from_pem(&pem)?)
            .https_only(true)
            .build()?)
    }
    fn acceptor(&self) -> Result<TlsAcceptor> {
        let mut roots = RootCertStore::empty();
        for cert in CertificateDer::pem_slice_iter(&self.ca) {
            roots.add(cert?)?
        }
        let provider = Arc::new(tokio_rustls::rustls::crypto::aws_lc_rs::default_provider());
        let verifier =
            WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider.clone())
                .allow_unauthenticated()
                .build()?;
        let certs = CertificateDer::pem_slice_iter(&self.cert).collect::<Result<Vec<_>, _>>()?;
        let cfg = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()?
            .with_client_cert_verifier(verifier)
            .with_single_cert(certs, PrivateKeyDer::from_pem_slice(&self.key)?)?;
        Ok(TlsAcceptor::from(Arc::new(cfg)))
    }
    pub async fn serve(
        self,
        tcp: TcpListener,
        router: Router,
        stop: impl Future<Output = ()> + Send + 'static,
    ) -> Result<()> {
        let listener = Secure {
            tcp,
            acceptor: self.acceptor()?,
            pending: FuturesUnordered::new(),
        };
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<Peer>(),
        )
        .with_graceful_shutdown(stop)
        .await?;
        Ok(())
    }
}

pub fn database(url: &str) -> Result<PgConnectOptions> {
    let cfg = url
        .parse::<PgConnectOptions>()
        .ok()
        .context("Invalid database settings")?;
    ensure!(!cfg.get_host().starts_with('/'), "Expected TCP database");
    Ok(cfg
        .ssl_mode(PgSslMode::VerifyFull)
        .ssl_root_cert(env::var("INTERNAL_CA")?))
}

pub async fn probe(address: SocketAddr, path: &str) -> Result<()> {
    let name = env::var("SERVICE_DNS")?;
    ensure!(
        name.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.'),
        "Invalid service DNS name"
    );
    let ip = if address.ip().is_unspecified() {
        std::net::Ipv4Addr::LOCALHOST.into()
    } else {
        address.ip()
    };
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .tls_certs_only(reqwest::Certificate::from_pem_bundle(&fs::read(
            env::var("INTERNAL_CA")?,
        )?)?)
        .resolve(&name, SocketAddr::new(ip, address.port()))
        .timeout(Duration::from_secs(3))
        .build()?;
    ensure!(
        client
            .get(format!("https://{name}:{}{path}", address.port()))
            .send()
            .await?
            .status()
            .is_success(),
        "Service unavailable"
    );
    Ok(())
}
