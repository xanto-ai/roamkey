//! `REQ_WALLPAPER_V1`: a host asks a connected computer for its wallpaper
//! picture (contracts 5.8).
//!
//! The picture is private. It is only given to a computer whose certificate
//! is authorized and that has an incoming session with this one right now;
//! the list of those is kept by the service. What another computer sends is
//! not trusted: its size is limited before it is read and it has to decode
//! completely before anything else sees it. Contents are never logged.

use std::collections::HashSet;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use roamkey_ipc::picture::{PICTURE_MAX_BYTES, Picture};
use tokio::io::{AsyncReadExt, AsyncWrite, AsyncWriteExt};

use super::{
    Ctx, FileTransfer, STATUS_DENIED, STATUS_OK, TransferEvent, check_status, dial, peer_key,
    write_request,
};

pub(super) const REQ_WALLPAPER_V1: u8 = 4;
const NO_WALLPAPER: u8 = 0;
const UNCHANGED: u8 = 1;
const PICTURE: u8 = 2;

/// Limit for a whole request, from connecting to the checked picture.
const REQUEST_LIMIT: Duration = Duration::from_secs(15);
/// Longest side accepted; more than any version sends.
const MAX_RECEIVED_SIDE: u32 = 1024;
/// Every JPEG ends with an end-of-image marker.
const JPEG_END: [u8; 2] = [0xff, 0xd9];

/// What requests are answered from.
#[derive(Default)]
pub(super) struct Served {
    picture: Option<Picture>,
    /// Peers with an established incoming session, see [`peer_key`].
    connected: HashSet<String>,
}

impl Served {
    pub(super) fn forget(&mut self, fingerprint: &str) {
        self.connected.remove(&peer_key(fingerprint));
    }
}

/// Answer to a request for a wallpaper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Answer {
    /// The other computer has no wallpaper it can show.
    NoWallpaper,
    /// The picture named in the request is still current.
    Unchanged,
    Picture(Picture),
}

impl FileTransfer {
    /// This computer's own picture, for connected hosts.
    pub(crate) fn set_wallpaper(&self, picture: Option<Picture>) {
        self.ctx.wallpaper.lock().expect("lock").picture = picture;
    }

    /// Certificates of the peers with an established incoming session:
    /// the only ones that get the picture.
    pub(crate) fn set_connected_peers<'a>(&self, peers: impl Iterator<Item = &'a str>) {
        let connected = peers.map(peer_key).collect();
        self.ctx.wallpaper.lock().expect("lock").connected = connected;
    }

    /// Ask the computer at `addr`, whose live session presented the
    /// certificate `fingerprint`, for its wallpaper. `known` is the
    /// [`Picture::id`] already at hand, 0 for none. Ends with exactly one
    /// [`TransferEvent::Wallpaper`].
    pub(crate) fn fetch_wallpaper(&self, addr: SocketAddr, fingerprint: String, known: u64) {
        let ctx = self.ctx.clone();
        self.rt().spawn(async move {
            let result = fetch(&ctx, addr, &fingerprint, known, REQUEST_LIMIT).await;
            let _ = ctx.events.send(TransferEvent::Wallpaper {
                fingerprint,
                result,
            });
        });
    }
}

/// Answer the request of the peer with the certificate `fingerprint`.
pub(super) async fn serve<W: AsyncWrite + Unpin>(
    ctx: &Ctx,
    fingerprint: &str,
    known: u64,
    out: &mut W,
) -> io::Result<()> {
    // The handshake checked it too, but it can be revoked meanwhile.
    let authorized = ctx
        .authorized
        .read()
        .expect("lock")
        .contains_key(fingerprint);
    let picture = {
        let served = ctx.wallpaper.lock().expect("lock");
        let allowed = authorized && served.connected.contains(&peer_key(fingerprint));
        allowed.then(|| served.picture.clone())
    };
    match picture {
        None => {
            log::debug!("wallpaper refused to {fingerprint}: not connected");
            out.write_u8(STATUS_DENIED).await?;
        }
        Some(None) => out.write_all(&[STATUS_OK, NO_WALLPAPER]).await?,
        Some(Some(picture)) if picture.id() == known => {
            out.write_all(&[STATUS_OK, UNCHANGED]).await?
        }
        Some(Some(picture)) => {
            out.write_all(&[STATUS_OK, PICTURE]).await?;
            out.write_u32(picture.jpeg().len() as u32).await?;
            out.write_all(picture.jpeg()).await?;
        }
    }
    out.shutdown().await
}

async fn fetch(
    ctx: &Arc<Ctx>,
    addr: SocketAddr,
    fingerprint: &str,
    known: u64,
    limit: Duration,
) -> io::Result<Answer> {
    let request = async {
        let mut stream = dial(ctx, addr, fingerprint.to_owned()).await?;
        write_request(&mut stream, REQ_WALLPAPER_V1, known).await?;
        check_status(&mut stream).await?;
        match stream.read_u8().await? {
            NO_WALLPAPER => return Ok(Answer::NoWallpaper),
            UNCHANGED => return Ok(Answer::Unchanged),
            PICTURE => {}
            other => return Err(invalid(format!("unknown answer {other}"))),
        }
        let len = stream.read_u32().await? as usize;
        if len > PICTURE_MAX_BYTES {
            return Err(invalid(format!("picture of {len} bytes")));
        }
        let mut jpeg = vec![0; len];
        stream.read_exact(&mut jpeg).await?;
        drop(stream);
        tokio::task::spawn_blocking(move || checked(jpeg))
            .await
            .map_err(io::Error::other)?
            .map(Answer::Picture)
    };
    tokio::time::timeout(limit, request)
        .await
        .unwrap_or_else(|_| {
            Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("no answer within {limit:?}"),
            ))
        })
}

/// The picture, once it turned out to be a whole JPEG of a sensible size.
/// Blocking.
fn checked(jpeg: Vec<u8>) -> io::Result<Picture> {
    // The decoder fills in what is missing at the end of a file.
    if !jpeg.ends_with(&JPEG_END) {
        return Err(invalid("incomplete picture"));
    }
    let mut reader =
        image::ImageReader::with_format(io::Cursor::new(&jpeg), image::ImageFormat::Jpeg);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_RECEIVED_SIDE);
    limits.max_image_height = Some(MAX_RECEIVED_SIDE);
    limits.max_alloc = Some(16 << 20);
    reader.limits(limits);
    reader
        .decode()
        .map_err(|_| invalid("damaged or oversized picture"))?;
    Picture::new(jpeg).ok_or_else(|| invalid("not a picture"))
}

fn invalid(what: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.into())
}

#[cfg(test)]
mod tests {
    use super::super::tests::{authorized, authorized_with, cert, fp, node};
    use super::super::{STREAM_MAGIC, tls};
    use super::*;
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;
    use webrtc_dtls::crypto::Certificate;

    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, y| image::Rgb([x as u8, y as u8, 90]));
        let mut out = io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Jpeg).unwrap();
        out.into_inner()
    }

    fn set(ctx: &Ctx, picture: Option<&Picture>, connected: &[&Certificate]) {
        *ctx.wallpaper.lock().unwrap() = Served {
            picture: picture.cloned(),
            connected: connected.iter().map(|c| peer_key(&fp(c))).collect(),
        };
    }

    async fn ask(ctx: &Arc<Ctx>, addr: SocketAddr, of: &str, known: u64) -> io::Result<Answer> {
        fetch(ctx, addr, of, known, REQUEST_LIMIT).await
    }

    #[tokio::test]
    async fn a_connected_peer_gets_the_picture_then_unchanged_then_none() {
        let (member, host) = (cert(), cert());
        // Neither the clipboard nor the file switch matters.
        let (m, _rx, addr) = node(&member, authorized_with(&[(&host, false, false)])).await;
        let (h, _rx_h, _) = node(&host, authorized(&[])).await;
        let of = fp(&member);
        let first = Picture::new(jpeg(640, 360)).unwrap();
        set(&m, Some(&first), &[&host]);

        let got = ask(&h, addr, &of, 0).await.unwrap();
        assert_eq!(got, Answer::Picture(first.clone()));
        let got = ask(&h, addr, &of, first.id()).await.unwrap();
        assert_eq!(got, Answer::Unchanged);

        // Another wallpaper there: the old number gets the new picture.
        let second = Picture::new(jpeg(360, 640)).unwrap();
        set(&m, Some(&second), &[&host]);
        let got = ask(&h, addr, &of, first.id()).await.unwrap();
        assert_eq!(got, Answer::Picture(second));

        set(&m, None, &[&host]);
        let got = ask(&h, addr, &of, first.id()).await.unwrap();
        assert_eq!(got, Answer::NoWallpaper);
    }

    #[tokio::test]
    async fn only_authorized_and_connected_peers_get_an_answer() {
        let (member, host, other) = (cert(), cert(), cert());
        let peers = authorized(&[(&host, true), (&other, true)]);
        let (m, _rx, addr) = node(&member, peers.clone()).await;
        let (h, _rx_h, _) = node(&host, authorized(&[])).await;
        let of = fp(&member);
        let picture = Picture::new(jpeg(64, 40)).unwrap();
        let denied = |result: io::Result<Answer>| {
            let error = result.expect_err("refused");
            assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        };

        // Authorized, but it is another computer that is connected.
        set(&m, Some(&picture), &[&other]);
        denied(ask(&h, addr, &of, 0).await);
        // Not even whether the picture changed.
        denied(ask(&h, addr, &of, picture.id()).await);

        // Connected, then its access is revoked.
        set(&m, Some(&picture), &[&host]);
        assert!(ask(&h, addr, &of, 0).await.is_ok());
        m.wallpaper
            .lock()
            .unwrap()
            .forget(&fp(&host).to_uppercase());
        denied(ask(&h, addr, &of, 0).await);

        // Connected but no longer authorized: turned away by the handshake.
        set(&m, Some(&picture), &[&host]);
        peers.write().unwrap().remove(&fp(&host));
        assert!(ask(&h, addr, &of, 0).await.is_err());
        // Were the entry removed after the handshake, the answer is no.
        let mut out = Vec::new();
        serve(&m, &fp(&host), 0, &mut out).await.unwrap();
        assert_eq!(out, [STATUS_DENIED]);
    }

    /// A peer with a valid certificate that answers with `answer`, then
    /// keeps the connection open.
    async fn rogue(cert: &Certificate, peer: &Certificate, answer: Vec<u8>) -> SocketAddr {
        let config = tls::server_config(cert, authorized(&[(peer, true)])).unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let mut stream = TlsAcceptor::from(config).accept(tcp).await.unwrap();
            let mut request = [0u8; 17];
            stream.read_exact(&mut request).await.unwrap();
            assert_eq!(&request[..8], STREAM_MAGIC);
            assert_eq!(request[8], REQ_WALLPAPER_V1);
            let _ = stream.write_all(&answer).await;
            let _ = stream.flush().await;
            std::future::pending::<()>().await;
        });
        addr
    }

    #[tokio::test]
    async fn oversized_and_damaged_pictures_are_discarded() {
        let (member, host) = (cert(), cert());
        let (h, _rx, _) = node(&host, authorized(&[])).await;
        let of = fp(&member);
        let framed = |jpeg: &[u8]| {
            let mut answer = vec![STATUS_OK, PICTURE];
            answer.extend((jpeg.len() as u32).to_be_bytes());
            answer.extend(jpeg);
            answer
        };
        let mut cut = jpeg(200, 100);
        cut.truncate(cut.len() / 2);
        let mut headless = jpeg(200, 100);
        headless.drain(..200);
        let mut announced = vec![STATUS_OK, PICTURE];
        // Refused by its length alone: nothing follows.
        announced.extend((PICTURE_MAX_BYTES as u32 + 1).to_be_bytes());
        for (what, answer) in [
            ("over-long", announced),
            ("empty", framed(&[])),
            ("cut off", framed(&cut)),
            ("without a header", framed(&headless)),
            ("too wide", framed(&jpeg(MAX_RECEIVED_SIDE + 1, 8))),
            ("unknown kind", vec![STATUS_OK, 9]),
        ] {
            let addr = rogue(&member, &host, answer).await;
            let error = ask(&h, addr, &of, 0).await.expect_err(what);
            assert_eq!(error.kind(), io::ErrorKind::InvalidData, "{what}: {error}");
        }
        // The same path accepts a sound one.
        let good = jpeg(MAX_RECEIVED_SIDE, 8);
        let addr = rogue(&member, &host, framed(&good)).await;
        let got = ask(&h, addr, &of, 0).await.unwrap();
        assert_eq!(got, Answer::Picture(Picture::new(good).unwrap()));
    }

    #[tokio::test]
    async fn a_peer_that_does_not_finish_runs_into_the_time_limit() {
        let (member, host) = (cert(), cert());
        let (h, _rx, _) = node(&host, authorized(&[])).await;
        let addr = rogue(&member, &host, vec![STATUS_OK, PICTURE, 0, 0, 1, 0, 7]).await;
        let limit = Duration::from_millis(300);
        let error = fetch(&h, addr, &fp(&member), 0, limit).await.unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(h.streams.lock().unwrap().streams.is_empty(), "closed");
    }

    #[tokio::test]
    async fn another_computer_at_the_address_is_not_asked() {
        let (member, host, other) = (cert(), cert(), cert());
        let (o, _rx, addr) = node(&other, authorized(&[(&host, true)])).await;
        set(&o, Picture::new(jpeg(64, 40)).as_ref(), &[&host]);
        let (h, _rx_h, _) = node(&host, authorized(&[])).await;
        assert!(ask(&h, addr, &fp(&member), 0).await.is_err());
    }
}
