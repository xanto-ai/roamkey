//! Clipboard image transfer over the authenticated TLS file channel.
//!
//! Images are normalized to RGBA by `arboard`. Only a bounded metadata offer
//! travels over the datagram channel. The pixels are fetched over TLS and are
//! written to the local clipboard only after their length, dimensions and
//! SHA-256 digest match the offer.

use std::collections::VecDeque;
use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use input_event::ClipboardImage;
use roamkey_proto::{ImageOffer, MAX_IMAGE_BYTES};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::sync::Mutex as AsyncMutex;

use super::text::{Audience, TextClipboard, Written};
use super::{
    Ctx, REQ_PUSH, STATUS_DENIED, STATUS_OK, STATUS_UNKNOWN, TransferEvent, Upstream, check_status,
    open_stream, tls,
};

pub(super) const REQ_IMAGE_FETCH_V1: u8 = 6;
const OUTDATED: u64 = u64::MAX;
const MAX_SEEN: usize = 64;

#[derive(Debug, Clone)]
pub(crate) struct ImageSource {
    pub(crate) upstream: Upstream,
    pub(crate) expected: Option<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct ImageAnnouncement {
    pub(crate) generation: u64,
    offer: ImageOffer,
    pub(crate) origin: String,
    pub(crate) audience: Audience,
    pub(crate) first: bool,
}

impl ImageAnnouncement {
    pub(crate) fn offer(&self) -> ImageOffer {
        self.offer
    }
}

#[derive(Clone)]
pub(super) struct LocalImage {
    pub(super) offer: ImageOffer,
    pub(super) image: Arc<ClipboardImage>,
}

struct Inner {
    generation: u64,
    current: Option<LocalImage>,
    cancel: tokio_util::sync::CancellationToken,
    seen: VecDeque<u64>,
}

pub(super) struct State {
    inner: Mutex<Inner>,
    clipboard: TextClipboard,
    fetching: AsyncMutex<()>,
}

impl State {
    pub(super) fn new(clipboard: TextClipboard) -> Self {
        Self {
            inner: Mutex::new(Inner {
                generation: 0,
                current: None,
                cancel: Default::default(),
                seen: VecDeque::new(),
            }),
            clipboard,
            fetching: AsyncMutex::new(()),
        }
    }

    pub(super) fn supersede(&self) -> u64 {
        let mut inner = self.inner.lock().expect("lock");
        inner.generation += 1;
        inner.cancel.cancel();
        inner.cancel = Default::default();
        inner.current = None;
        inner.generation
    }

    pub(super) fn generation(&self) -> u64 {
        self.inner.lock().expect("lock").generation
    }

    pub(super) fn is_current(&self, generation: u64) -> bool {
        self.generation() == generation
    }

    fn first_seen(&self, id: u64) -> bool {
        let mut inner = self.inner.lock().expect("lock");
        if inner.seen.contains(&id) {
            return false;
        }
        if inner.seen.len() == MAX_SEEN {
            inner.seen.pop_front();
        }
        inner.seen.push_back(id);
        true
    }

    fn hold(&self, generation: u64, image: LocalImage) -> bool {
        let mut inner = self.inner.lock().expect("lock");
        if inner.generation != generation {
            return false;
        }
        inner.current = Some(image);
        true
    }

    pub(super) fn get(&self, id: u64) -> Option<LocalImage> {
        self.inner
            .lock()
            .expect("lock")
            .current
            .clone()
            .filter(|image| image.offer.id == id)
    }

    pub(super) async fn announce(
        ctx: &Arc<Ctx>,
        generation: u64,
        offer: ImageOffer,
        origin: String,
        audience: Audience,
    ) {
        // The first announcement is repeated so a lost datagram does not
        // permanently lose the image.
        for delay in [0, 1, 2] {
            if delay != 0 {
                tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
            }
            if !ctx.image.is_current(generation) {
                return;
            }
            let _ = ctx
                .events
                .send(TransferEvent::AnnounceImage(ImageAnnouncement {
                    generation,
                    offer,
                    origin: origin.clone(),
                    audience: audience.clone(),
                    first: delay == 0,
                }));
            if matches!(audience, Audience::Later) {
                return;
            }
        }
    }

    pub(super) async fn offer_local_with_ctx(
        &self,
        ctx: &Arc<Ctx>,
        image: ClipboardImage,
        origin: &str,
    ) {
        let generation = self.generation();
        let origin = origin.to_owned();
        let image = Arc::new(image);
        let state = ctx.clone();
        let bytes = image.rgba.len();
        if bytes > MAX_IMAGE_BYTES
            || image.width == 0
            || image.height == 0
            || image
                .width
                .checked_mul(image.height)
                .and_then(|p| p.checked_mul(4))
                != Some(bytes)
            || image.width > u32::MAX as usize
            || image.height > u32::MAX as usize
        {
            log::warn!("clipboard image is too large or malformed: {bytes} bytes");
            return;
        }
        let rgba = image.rgba.clone();
        let sha256 = match tokio::task::spawn_blocking(move || Sha256::digest(rgba).into()).await {
            Ok(hash) => hash,
            Err(e) => return log::warn!("cannot hash clipboard image: {e}"),
        };
        let offer = ImageOffer {
            id: tls::random_u64(),
            bytes: bytes as u64,
            width: image.width as u32,
            height: image.height as u32,
            sha256,
            age_ms: 0,
        };
        if !state.image.hold(generation, LocalImage { offer, image }) {
            return log::debug!("dropping stale clipboard image {offer}");
        }
        log::info!("local clipboard holds {offer}");
        Self::announce(&state, generation, offer, origin, Audience::Everyone(None)).await;
    }

    pub(super) async fn fetch(
        &self,
        ctx: &Arc<Ctx>,
        offer: ImageOffer,
        source: ImageSource,
        origin: String,
        audience: Audience,
    ) {
        if offer.bytes > MAX_IMAGE_BYTES as u64
            || offer.width == 0
            || offer.height == 0
            || u64::from(offer.width)
                .checked_mul(u64::from(offer.height))
                .and_then(|p| p.checked_mul(4))
                != Some(offer.bytes)
        {
            return log::warn!("ignoring malformed clipboard image offer {offer}");
        }
        if !self.first_seen(offer.id) {
            return log::debug!("ignoring repeated clipboard image offer {offer}");
        }
        // Take a fresh marker before starting the transfer. A local copy made
        // while the pixels are in flight must win over this older offer.
        self.clipboard.look();
        let copied_before = Instant::now()
            .checked_sub(Duration::from_millis(offer.age_ms.into()))
            .unwrap_or_else(Instant::now);
        let generation = self.supersede();
        let ctx = ctx.clone();
        let _fetching = ctx.image.fetching.lock().await;
        let image = match fetch_once(&ctx, &source, offer).await {
            Ok(image) => image,
            Err(e) => {
                log::warn!("failed to receive {offer}: {e}");
                return;
            }
        };
        let image_for_write = image.clone();
        let state = ctx.clone();
        let written = tokio::task::spawn_blocking(move || {
            let wanted = || {
                state.image.is_current(generation)
                    && state
                        .image
                        .clipboard
                        .changed_at()
                        .is_none_or(|at| at <= copied_before)
            };
            state.image.clipboard.write_image(
                &image_for_write,
                input_capture::clipboard::ReadBack::Yes,
                wanted,
            )
        })
        .await;
        let Ok(Ok(Written::Done(_))) = written else {
            log::info!("not applying {offer}: clipboard changed or unavailable");
            return;
        };
        if !ctx.image.hold(
            generation,
            LocalImage {
                offer,
                image: Arc::new(image),
            },
        ) {
            return;
        }
        log::info!("applied clipboard image {offer}");
        Self::announce(&ctx, generation, offer, origin, audience).await;
    }
}

async fn fetch_once(
    ctx: &Arc<Ctx>,
    source: &ImageSource,
    offer: ImageOffer,
) -> io::Result<ClipboardImage> {
    let stream = open_stream(
        ctx,
        &source.upstream,
        offer.id,
        REQ_IMAGE_FETCH_V1,
        source.expected.clone(),
    )
    .await?;
    read_body(stream, offer).await
}

async fn read_body(
    mut input: impl AsyncRead + Unpin,
    offer: ImageOffer,
) -> io::Result<ClipboardImage> {
    let len = input.read_u64().await?;
    if len == OUTDATED {
        return Err(io::ErrorKind::NotFound.into());
    }
    let width = input.read_u32().await?;
    let height = input.read_u32().await?;
    if len != offer.bytes
        || width != offer.width
        || height != offer.height
        || len > MAX_IMAGE_BYTES as u64
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "clipboard image metadata mismatch",
        ));
    }
    let len = len as usize;
    let mut rgba = vec![0; len];
    input.read_exact(&mut rgba).await?;
    let hash: [u8; 32] = Sha256::digest(&rgba).into();
    if hash != offer.sha256 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "clipboard image is damaged",
        ));
    }
    Ok(ClipboardImage {
        width: width as usize,
        height: height as usize,
        rgba,
    })
}

async fn write_body<W: AsyncWrite + Unpin>(image: &ClipboardImage, out: &mut W) -> io::Result<()> {
    out.write_u64(image.rgba.len() as u64).await?;
    out.write_u32(image.width as u32).await?;
    out.write_u32(image.height as u32).await?;
    out.write_all(&image.rgba).await?;
    out.shutdown().await
}

pub(super) async fn serve<W: AsyncWrite + Unpin>(
    ctx: &Ctx,
    fingerprint: &str,
    id: u64,
    out: &mut W,
) -> io::Result<()> {
    let allowed = ctx
        .authorized
        .read()
        .expect("lock")
        .get(fingerprint)
        .is_some_and(|peer| peer.clipboard_send);
    let Some(image) = allowed.then(|| ctx.image.get(id)).flatten() else {
        out.write_u8(if allowed {
            STATUS_UNKNOWN
        } else {
            STATUS_DENIED
        })
        .await?;
        return out.shutdown().await;
    };
    out.write_u8(STATUS_OK).await?;
    write_body(&image.image, out).await
}

pub(super) async fn push(
    ctx: &Arc<Ctx>,
    addr: SocketAddr,
    fingerprint: String,
    token: u64,
    image: LocalImage,
) -> io::Result<()> {
    let mut stream = super::dial(ctx, addr, fingerprint).await?;
    super::write_request(&mut stream, REQ_PUSH, token).await?;
    check_status(&mut stream).await?;
    write_body(&image.image, &mut stream).await
}
