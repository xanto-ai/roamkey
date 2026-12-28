use input_event::{
    ClipboardEvent, Event as InputEvent, KeyboardEvent, PointerEvent,
    display::{DisplayLayout, DisplayRect},
};
use num_enum::{IntoPrimitive, TryFromPrimitive, TryFromPrimitiveError};
use paste::paste;
use std::{
    fmt::{Debug, Display, Formatter},
    mem::size_of,
};
use thiserror::Error;

mod update;

pub use update::{
    UPDATE_FLAG_NEEDS_PERMISSION, UPDATE_FLAG_TRANSFERRING, UPDATE_VERSION_TEXT_MAX, UpdateOrder,
    UpdateReport, UpdateStep, decode_update, encode_update,
};

/// Defines the maximum size a fixed-buffer encoded event can take up.
/// Clipboard and display-topology events use their dedicated variable-length
/// codecs; every other event fits in this size. Transactional input adds a
/// serial and an inner event tag to the largest legacy input frame.
pub const MAX_EVENT_SIZE: usize =
    size_of::<u8>() + size_of::<u32>() + size_of::<u8>() + size_of::<u32>() + 2 * size_of::<f64>();

/// Maximum total clipboard payload size on the wire (originator
/// fingerprint + content + length prefixes). 4 KiB is conservative
/// against typical UDP MTU.
pub const MAX_CLIPBOARD_SIZE: usize = 4 * 1024;

/// Longest clipboard text that is synchronized at all, in UTF-8 bytes. Text
/// that does not fit into a clipboard frame ([`clipboard_text_fits`]) is
/// announced with a [`TextOffer`] and fetched over the TLS file channel.
pub const MAX_TEXT_BYTES: usize = 100 * 1024 * 1024;

/// Longest RGBA clipboard image synchronized through the TLS file channel.
pub const MAX_IMAGE_BYTES: usize = 100 * 1024 * 1024;

/// Version of the variable-length [`ProtoEvent::DisplayLayout`] wire payload.
pub const DISPLAY_LAYOUT_VERSION: u8 = 1;

/// Maximum display rectangles carried in one topology datagram.
pub const MAX_DISPLAY_RECTS: usize = 64;

/// Largest encoded topology frame: tag + version + sender epoch + generation + count + 64 rectangles,
/// each represented as `(i32 x, i32 y, u32 width, u32 height)`. At 1039 bytes
/// this remains below a conservative 1200-byte UDP/DTLS payload budget.
pub const MAX_DISPLAY_LAYOUT_SIZE: usize = 15 + MAX_DISPLAY_RECTS * 16;
const _: () = assert!(MAX_DISPLAY_LAYOUT_SIZE < 1200);

/// Legacy/default [`ProtoEvent::Leave`] mode. The peer is expected to
/// take over with its own `Enter` + [`ProtoEvent::CursorPos`], so the
/// receiver must release capture without applying a competing host warp.
///
/// Older roamkey versions always sent zero. Keeping zero's current
/// handover behavior prevents a new receiver from reintroducing the cursor
/// warp race when it is paired with an older sender.
pub const LEAVE_HANDOVER: u32 = 0;

/// Explicit [`ProtoEvent::Leave`] mode for a one-way return. The sender has
/// only an EnterOnly capture at that edge, so no `Enter` +
/// [`ProtoEvent::CursorPos`] will follow. The receiver should apply its
/// modeled host warp when releasing capture.
pub const LEAVE_RELEASE_ONLY: u32 = 1;

/// 8-byte protocol magic identifying a roamkey peer, carried in
/// every [`ProtoEvent::Hello`]. The `Hello` is exchanged right after
/// the DTLS handshake authenticates; a peer that fails to present
/// this exact magic within the handshake window is not a roamkey
/// instance and has its connection refused. roamkey is deliberately
/// **not** wire-compatible with lan-mouse or any other fork — change
/// this magic to force a hard break against a future divergence.
pub const PROTOCOL_MAGIC: [u8; 8] = *b"ROAMKEY1";

/// Peer supports the session-scoped, retransmittable
/// [`ProtoEvent::HandoverEnter`] handshake.
///
/// Capability bits are appended to [`ProtoEvent::Hello`]. An older peer
/// decodes the legacy Hello prefix and ignores this trailing field; a current
/// decoder treats a legacy 17-byte Hello as having zero capabilities.
pub const CAP_ATOMIC_HANDOVER: u32 = 1 << 0;

/// Peer scopes input and cleanup to an atomic-handover serial. This adds
/// retry-safe leave acknowledgement, explicit ownership-loss recovery, and a
/// handover acknowledgement that reports whether the requested cursor warp
/// was actually applied.
pub const CAP_TRANSACTIONAL_HANDOVER: u32 = 1 << 1;

/// Capabilities implemented completely by this protocol build.
pub const CAP_FILE_DRAG_V1: u32 = 1 << 2;
pub const CAP_DRAG_PREVIEW_V1: u32 = 1 << 3;
/// Supports events 32-34 (`ExitEdges`, `ExitEdgesAck`, `EdgeExit`; multi-hop crossing).
pub const CAP_GRID_V1: u32 = 1 << 4;
/// Supports events 35 and 36 (`GroupLayout` layout push and `GroupControl` group notices).
pub const CAP_GROUP_V1: u32 = 1 << 5;
/// Answers requests for its wallpaper picture on the file channel.
pub const CAP_WALLPAPER_V1: u32 = 1 << 6;
/// Supports event 37 (`ClipboardTextOffer`) and fetches the text it announces.
pub const CAP_LARGE_TEXT_V1: u32 = 1 << 7;
/// Supports events 38-40 (`InputFrame`, `InputAck`, `InputLeave`): input that is
/// numbered, acknowledged once executed, and repeated until then.
pub const CAP_RELIABLE_INPUT_V1: u32 = 1 << 8;
/// Supports events 41 and 42 (`UpdateOrder`, `UpdateReport`): a host updating its computers.
pub const CAP_UPDATE_V1: u32 = 1 << 9;
/// Supports image clipboard offers and fetches them over the TLS file channel.
pub const CAP_IMAGE_CLIPBOARD_V1: u32 = 1 << 10;
pub const PROTOCOL_CAPABILITIES: u32 = capabilities_for(cfg!(any(target_os = "macos", windows)));

/// Capability bitmap for a build with or without file drag support.
const fn capabilities_for(file_drag: bool) -> u32 {
    CAP_ATOMIC_HANDOVER
        | CAP_TRANSACTIONAL_HANDOVER
        | CAP_GRID_V1
        | CAP_GROUP_V1
        | CAP_WALLPAPER_V1
        | CAP_LARGE_TEXT_V1
        | CAP_RELIABLE_INPUT_V1
        | CAP_UPDATE_V1
        | CAP_IMAGE_CLIPBOARD_V1
        | if file_drag {
            CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1
        } else {
            0
        }
}
const FILE_DRAG_VERSION: u8 = 1;

/// Version byte of events 32-36 (the 2nd byte of each frame).
pub const GRID_VERSION: u8 = 1;
/// Wire value of `host_side` in [`ProtoEvent::ExitEdges`]: the host is not adjacent to this machine.
const GRID_NO_SIDE: u8 = 0xFF;
/// Maximum entries carried by one [`ProtoEvent::GroupLayout`] part.
pub const GROUP_LAYOUT_MAX_ENTRIES: usize = 10;
/// Byte limit for device names in layout entries and `OwnerTransfer` (same as the broadcast).
pub const GROUP_NAME_MAX: usize = 63;
/// `GroupLayout` header: tag, ver, epoch, seq, part, parts, host_fp, count.
const GROUP_LAYOUT_HEADER_SIZE: usize = 47;
/// Length of one layout entry without the name: fp, x, y, os, name_len.
const GROUP_LAYOUT_ENTRY_FIXED_SIZE: usize = 38;
/// Maximum length of one `GroupLayout` part: 47 + 10 × (38 + 63) = 1057 bytes.
pub const GROUP_LAYOUT_MAX_SIZE: usize = GROUP_LAYOUT_HEADER_SIZE
    + GROUP_LAYOUT_MAX_ENTRIES * (GROUP_LAYOUT_ENTRY_FIXED_SIZE + GROUP_NAME_MAX);
const _: () = assert!(GROUP_LAYOUT_MAX_SIZE < 1200);
/// `GroupControl` header: tag, ver, op, id.
const GROUP_CONTROL_HEADER_SIZE: usize = 11;

/// Version byte of [`ProtoEvent::InputFrame`].
pub const INPUT_FRAME_VERSION: u8 = 1;
/// Maximum length of one encoded [`ProtoEvent::InputFrame`].
pub const MAX_INPUT_FRAME_SIZE: usize = 1200;
/// Maximum number of held keys listed in one [`ProtoEvent::InputFrame`].
pub const MAX_HELD_KEYS: usize = 32;
/// `InputFrame` header without the held keys: tag, ver, serial, first_seq,
/// held count, item count.
const INPUT_FRAME_HEADER_SIZE: usize = 17;

/// error type for protocol violations
#[derive(Debug, Error)]
pub enum ProtocolError {
    /// event type does not exist
    #[error("invalid event id: `{0}`")]
    InvalidEventId(#[from] TryFromPrimitiveError<EventType>),
    /// position type does not exist
    #[error("invalid event id: `{0}`")]
    InvalidPosition(#[from] TryFromPrimitiveError<Position>),
    /// host-input state does not exist
    #[error("invalid host-input state: `{0}`")]
    InvalidHostInputState(#[from] TryFromPrimitiveError<HostInputState>),
    /// transactional handover acknowledgement has an unknown warp result
    #[error("invalid handover warp status: `{0}`")]
    InvalidHandoverWarpStatus(#[from] TryFromPrimitiveError<HandoverWarpStatus>),
    /// clipboard payload exceeds [`MAX_CLIPBOARD_SIZE`]
    #[error("clipboard payload too large: {0} bytes")]
    ClipboardTooLarge(usize),
    /// clipboard text is not valid UTF-8
    #[error("invalid UTF-8 in clipboard payload")]
    InvalidUtf8(#[from] std::string::FromUtf8Error),
    /// clipboard image metadata is inconsistent or exceeds the bounded size
    #[error("invalid clipboard image metadata")]
    InvalidClipboardImage,
    /// display-layout payload uses a wire version this build cannot decode
    #[error("unsupported display-layout wire version: {0}")]
    UnsupportedDisplayLayoutVersion(u8),
    /// display-layout payload claims more rectangles than the bounded codec
    #[error("invalid display-layout rectangle count: {0}")]
    InvalidDisplayRectCount(usize),
    /// display-layout payload contains an empty or overflowing rectangle
    #[error("invalid display-layout rectangle at index {0}")]
    InvalidDisplayRectangle(usize),
    /// display-layout payload exceeds [`MAX_DISPLAY_LAYOUT_SIZE`]
    #[error("display-layout payload too large: {0} bytes")]
    DisplayLayoutTooLarge(usize),
    /// display-layout payload has bytes beyond the declared rectangle count
    #[error("display-layout payload has trailing data")]
    DisplayLayoutTrailingData,
    /// fixed-size event has a non-canonical or truncated wire length
    #[error("invalid {event_type:?} event length: got {actual}, expected {expected}")]
    InvalidEventLength {
        event_type: EventType,
        actual: usize,
        expected: &'static str,
    },
    /// atomic handover serial zero is reserved for the legacy Enter/Ack flow
    #[error("atomic handover serial must be non-zero")]
    InvalidHandoverSerial,
    #[error("unsupported file drag protocol version or invalid file ID")]
    InvalidFileDrag,
    /// optional-value discriminator is neither zero nor one
    #[error("invalid optional-value flag: {0}")]
    InvalidOptionalFlag(u8),
    /// normalized handover landing point is not finite and inside 0..=1
    #[error("invalid handover cross-axis fraction: {0}")]
    InvalidCrossFraction(f32),
    /// transactional input contains a control-plane event instead of input
    #[error("invalid transactional input event type: {0:?}")]
    InvalidTransactionalInput(EventType),
    /// not enough bytes left in the buffer
    #[error("buffer too small for protocol payload")]
    BufferTooSmall,
    /// version byte of events 32-36 is unsupported; carries the received version
    #[error("unsupported grid/group event version: {0}")]
    InvalidGrid(u8),
    /// other structural errors in events 32-36 (out of range, truncated, extra bytes, etc.)
    #[error("invalid grid/group frame: {0}")]
    InvalidGroupFrame(&'static str),
    /// version byte of an [`ProtoEvent::InputFrame`] is unsupported; carries the received version
    #[error("unsupported input frame version: {0}")]
    UnsupportedInputFrameVersion(u8),
    /// structural error in an [`ProtoEvent::InputFrame`]
    #[error("invalid input frame: {0}")]
    InvalidInputFrame(&'static str),
    /// an `UpdateOrder` or `UpdateReport` that breaks a rule of its format
    #[error("invalid update frame: {0}")]
    InvalidUpdateFrame(&'static str),
}

/// Position of a client
#[derive(Clone, Copy, Debug, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum Position {
    Left,
    Right,
    Top,
    Bottom,
}

/// Confirmed input availability of the capturing host. This is sent only for
/// OS state the sender can verify; connection loss is represented locally by
/// the receiver as "unavailable", never guessed on the wire.
#[derive(Clone, Copy, Debug, Eq, PartialEq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum HostInputState {
    Unlocked = 0,
    Locked = 1,
}

/// Result of the optional cursor warp in a transactional handover.
#[derive(Clone, Copy, Debug, Eq, PartialEq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum HandoverWarpStatus {
    NotRequested = 0,
    Applied = 1,
    Unsupported = 2,
}

impl Display for Position {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let pos = match self {
            Position::Left => "left",
            Position::Right => "right",
            Position::Top => "top",
            Position::Bottom => "bottom",
        };
        write!(f, "{pos}")
    }
}

/// main roamkey protocol event type
#[derive(Clone, Debug)]
pub enum ProtoEvent {
    /// notify a client that the cursor entered its region at the given position
    /// [`ProtoEvent::Ack`] with the same serial is used for synchronization between devices
    Enter(Position),
    /// Notify a client that the cursor left its region. The payload is one
    /// of [`LEAVE_HANDOVER`] or [`LEAVE_RELEASE_ONLY`]. Unknown values are
    /// reserved for future release modes.
    Leave(u32),
    /// acknowledge of an [`ProtoEvent::Enter`] or [`ProtoEvent::Leave`] event
    Ack(u32),
    /// Input event
    Input(InputEvent),
    /// Ping event for tracking unresponsive clients.
    /// A client has to respond with [`ProtoEvent::Pong`].
    Ping,
    /// Response to [`ProtoEvent::Ping`], true if emulation is enabled / available
    Pong(bool),
    /// Display geometry of the receiving device. Sent by the
    /// emulation side immediately before the [`ProtoEvent::Ack`] of
    /// an [`ProtoEvent::Enter`] so the capturing peer can model the
    /// guest cursor's position along the entry axis. Width and
    /// height are in pixels of the union of all displays on the
    /// emulating device.
    Bounds { width: u32, height: u32 },
    /// Absolute cursor warp on the receiving device. Sent by the
    /// capturing peer after [`ProtoEvent::Enter`] so the guest's
    /// cursor lands at the position that visually corresponds to
    /// where the user's physical cursor was at the moment of
    /// crossing. `x` and `y` are pixel coordinates in the receiver's
    /// screen space, computed by the capturing peer using its own
    /// display bounds and the receiver-supplied [`ProtoEvent::Bounds`]
    /// from a prior Enter.
    MotionAbsolute { x: i32, y: i32 },
    /// Self-sufficient counterpart to [`ProtoEvent::MotionAbsolute`].
    /// Carries the host's cursor position normalized to the host's
    /// own display bounds (0..1 along each axis) plus the entry
    /// side from the receiver's frame. The receiver scales nx/ny
    /// against its own bounds and pins the on-axis dimension to
    /// the entry edge, eliminating the bootstrap problem where
    /// MotionAbsolute couldn't be sent on the first crossing
    /// because the host had no cached peer geometry.
    CursorPos { pos: Position, nx: f32, ny: f32 },
    /// Protocol handshake. Sent by the connect side immediately
    /// after the DTLS connection authenticates — retransmitted until
    /// the peer echoes one back — and mirrored by the listen side.
    /// `magic` must equal [`PROTOCOL_MAGIC`]; a peer that does not
    /// present a valid `Hello` within the handshake window has its
    /// connection refused. This is the deliberate hard cut-over that
    /// keeps roamkey from silently half-interoperating with
    /// lan-mouse. `commit` is the 8-byte ASCII short commit hash
    /// from `shadow_rs`'s `SHORT_COMMIT`, surfaced in the GUI as the
    /// peer's build. Construct via [`ProtoEvent::hello`].
    Hello {
        magic: [u8; 8],
        commit: [u8; 8],
        /// Feature bitmap. Appended after the legacy 17-byte Hello prefix.
        capabilities: u32,
    },
    /// The receiver's per-pair motion-sensitivity multiplier.
    /// Sent by the emulating peer immediately before the
    /// [`ProtoEvent::Ack`] of an [`ProtoEvent::Enter`] so the
    /// capturing peer can scale its wall-press auto-release model
    /// to match. Without this, a sensitivity multiplier below 1.0
    /// would make the host's model accumulate "wall pressure"
    /// faster than the receiver's actual cursor moves, firing
    /// AutoRelease before the cursor has reached the edge. Old
    /// peers that don't recognize the event type silently skip it
    /// per the existing forward-compat handling.
    ReceiverSensitivity { mouse_sensitivity: f64 },
    /// Clipboard text content propagated from the originating peer.
    /// `from_fingerprint` is the TLS fingerprint of the peer that
    /// originally read the clipboard (not necessarily the sender —
    /// intermediate peers preserve the originator field when they
    /// fan-out to other peers). The receiver uses it to short-circuit
    /// the N-peer forwarding loop along with a recent-content cache.
    /// `content` is the clipboard text, a file or text offer, or a pull
    /// request (see [`ClipboardPayload`]). Encoded with the variable-
    /// length [`encode_clipboard_event`] / [`decode_clipboard_event`]
    /// helpers; the fixed-buffer codec panics on this variant.
    Clipboard {
        from_fingerprint: String,
        content: ClipboardPayload,
    },
    /// Confirmed lock/unlock state of the capturing host. A locked sender has
    /// already released capture; an unlocked event is informational and does
    /// not resume forwarding without a fresh edge crossing.
    HostInputState {
        state: HostInputState,
        generation: u32,
    },
    /// Receiver confirmation that a [`ProtoEvent::HostInputState`] datagram
    /// was processed. DTLS authenticates the peer but remains unreliable over
    /// UDP, so the sender retries recovery state until this arrives.
    HostInputStateAck {
        state: HostInputState,
        generation: u32,
    },
    /// Full logical monitor topology of the emulating device. Sent after
    /// legacy [`ProtoEvent::Bounds`] and before [`ProtoEvent::Ack`] so the
    /// capturing peer initializes its real-contour cursor model before
    /// Ack-gated input is released. The variable-length frame is bounded by
    /// [`MAX_DISPLAY_RECTS`] and carries an explicit format `version` plus a
    /// sender-process `epoch` and wrapping monotonic `generation` used to
    /// reject reordered hotplug snapshots across both reconnects and peer
    /// restarts.
    DisplayLayout {
        version: u8,
        epoch: u64,
        generation: u32,
        layout: DisplayLayout,
    },
    /// Atomic, retry-safe ownership transfer. `serial` is non-zero and unique
    /// within the authenticated DTLS session; [`ProtoEvent::Ack`] carrying the
    /// same value confirms that the receiver released local capture and
    /// applied the optional cursor landing. `cross_fraction` is normalized
    /// along the entry edge. `None` explicitly means that the capture backend
    /// could not report a cursor and no warp should occur.
    HandoverEnter {
        serial: u32,
        pos: Position,
        cross_fraction: Option<f32>,
    },
    /// Input owned by one completed atomic handover. A receiver accepts it
    /// only while the exact `serial` owns this authenticated transport.
    HandoverInput { serial: u32, event: InputEvent },
    /// Transactional counterpart to [`ProtoEvent::Ack`]. `warp` reports
    /// whether the receiver applied, did not need, or could not support the
    /// requested absolute warp.
    HandoverAck {
        serial: u32,
        warp: HandoverWarpStatus,
    },
    /// Retry-safe, serial-scoped cleanup. `mode` has the same meaning as the
    /// payload of legacy [`ProtoEvent::Leave`].
    HandoverLeave { serial: u32, mode: u32 },
    /// Confirms that a [`ProtoEvent::HandoverLeave`] was applied or found to be
    /// stale relative to a newer handover.
    HandoverLeaveAck { serial: u32 },
    /// The receiver no longer owns `serial` (for example after its heartbeat
    /// watchdog released held keys). The sender must release an exactly
    /// matching active capture instead of continuing to send into a void.
    OwnershipLost { serial: u32 },
    /// Drop the file on the receiving side of the current handover. Only a random ID is sent, never the source path.
    FileDrop { serial: u32, offer_id: u64 },
    /// Return to the controller with the file and release the handover; reuses HandoverLeaveAck.
    FileReturn { serial: u32, offer_id: u64 },
    /// Briefly show a drag hint; carries no file ID and does not allow download.
    FileHover { serial: u32 },
    /// Hover or return message carrying a drag preview. Only the return message carries a one-time file ID.
    FilePreview {
        serial: u32,
        return_offer: Option<std::num::NonZeroU64>,
        preview: input_event::DragPreview,
    },
    /// Host -> controlled: on which sides the controlled machine should build exits for this session. `report_mask`
    /// uses `1 << Position` (left 1, right 2, top 4, bottom 8) to mark the "report only" edges;
    /// `host_side` is the return edge (the side where the host is) and must not also appear in the mask.
    /// `rev` is a counter the host capture task increments each time it rebuilds the routing table.
    ExitEdges {
        serial: u32,
        rev: u32,
        report_mask: u8,
        host_side: Option<Position>,
    },
    /// Controlled -> host: acknowledges the [`ProtoEvent::ExitEdges`] for `(serial, rev)`.
    ExitEdgesAck { serial: u32, rev: u32 },
    /// Controlled -> host: the cursor hit an exit edge. `fraction` is the position of the hit point on that edge of this machine's desktop
    /// bounding rectangle (0 is the left or top end); `None` maps to present = 0 on the wire.
    EdgeExit {
        serial: u32,
        side: Position,
        fraction: Option<f32>,
    },
    /// Host -> controlled: one part of the layout. Variable-length frame, goes through
    /// [`encode_group_layout`] / [`decode_group_layout`]; the fixed-length encoder panics on it.
    GroupLayout(GroupLayoutPart),
    /// Bidirectional group notice. Variable-length frame, goes through [`encode_group_control`] /
    /// [`decode_group_control`]; the fixed-length encoder panics on it.
    GroupControl(GroupControl),
    /// Host -> controlled: consecutively numbered input of one handover.
    /// Variable-length frame, goes through [`encode_input_frame`] /
    /// [`decode_input_frame`]; the fixed-length encoder panics on it.
    InputFrame(InputFrame),
    /// Controlled -> host: every item up to and including `applied_seq` was
    /// executed. 0 means none was.
    InputAck { serial: u32, applied_seq: u64 },
    /// Host -> controlled: the handover ends once `last_seq` was executed.
    /// Confirmed with [`ProtoEvent::HandoverLeaveAck`]; `mode` is the one of
    /// [`ProtoEvent::HandoverLeave`].
    InputLeave {
        serial: u32,
        mode: u32,
        last_seq: u64,
    },
    /// Host -> controlled: the step of an update this computer should be at.
    /// Encoded with [`encode_update`].
    UpdateOrder(UpdateOrder),
    /// Controlled -> host: how far this computer is. Encoded with
    /// [`encode_update`].
    UpdateReport(UpdateReport),
}

impl Display for ProtoEvent {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ProtoEvent::ExitEdges {
                serial,
                rev,
                report_mask,
                host_side,
            } => match host_side {
                Some(side) => write!(
                    f,
                    "ExitEdges({serial}, rev={rev}, report=0x{report_mask:x}, host={side})"
                ),
                None => write!(
                    f,
                    "ExitEdges({serial}, rev={rev}, report=0x{report_mask:x}, host=none)"
                ),
            },
            ProtoEvent::ExitEdgesAck { serial, rev } => {
                write!(f, "ExitEdgesAck({serial}, rev={rev})")
            }
            ProtoEvent::EdgeExit {
                serial,
                side,
                fraction,
            } => match fraction {
                Some(fraction) => write!(f, "EdgeExit({serial}, {side}, {fraction:.4})"),
                None => write!(f, "EdgeExit({serial}, {side}, no-fraction)"),
            },
            ProtoEvent::GroupLayout(part) => write!(
                f,
                "GroupLayout(epoch={}, seq={}, part {}/{}, {} entries)",
                part.epoch,
                part.seq,
                part.part,
                part.parts,
                part.entries.len()
            ),
            ProtoEvent::GroupControl(control) => {
                write!(f, "GroupControl(id={}, {})", control.id, control.op)
            }
            ProtoEvent::FilePreview { serial, .. } => write!(f, "file drag preview({serial})"),
            ProtoEvent::FileHover { serial } => write!(f, "drag hover({serial})"),
            ProtoEvent::FileDrop { serial, .. } => write!(f, "file drop({serial})"),
            ProtoEvent::FileReturn { serial, .. } => write!(f, "return with file({serial})"),
            ProtoEvent::Enter(s) => write!(f, "Enter({s})"),
            ProtoEvent::Leave(s) => write!(f, "Leave({s})"),
            ProtoEvent::Ack(s) => write!(f, "Ack({s})"),
            ProtoEvent::Input(e) => write!(f, "{e}"),
            ProtoEvent::Ping => write!(f, "ping"),
            ProtoEvent::Pong(alive) => {
                write!(
                    f,
                    "pong: {}",
                    if *alive { "alive" } else { "not available" }
                )
            }
            ProtoEvent::Bounds { width, height } => write!(f, "Bounds({width}x{height})"),
            ProtoEvent::MotionAbsolute { x, y } => write!(f, "MotionAbsolute({x}, {y})"),
            ProtoEvent::CursorPos { pos, nx, ny } => {
                write!(f, "CursorPos({pos}, {nx:.4}, {ny:.4})")
            }
            ProtoEvent::ReceiverSensitivity { mouse_sensitivity } => {
                write!(f, "ReceiverSensitivity({mouse_sensitivity:.2})")
            }
            ProtoEvent::Hello {
                magic,
                commit,
                capabilities,
            } => {
                let s = std::str::from_utf8(commit).unwrap_or("????????");
                if *magic == PROTOCOL_MAGIC {
                    write!(f, "Hello({s}, capabilities=0x{capabilities:08x})")
                } else {
                    write!(f, "Hello(foreign:{s}, capabilities=0x{capabilities:08x})")
                }
            }
            ProtoEvent::Clipboard {
                from_fingerprint,
                content,
            } => {
                let from = &from_fingerprint[..from_fingerprint.len().min(8)];
                match content {
                    // Ends up in logs: never show what was copied.
                    ClipboardPayload::Text(content) => {
                        write!(f, "Clipboard(from={from}…, {} bytes)", content.len())
                    }
                    ClipboardPayload::TextOffer(offer) => {
                        write!(f, "ClipboardTextOffer(from={from}…, {offer})")
                    }
                    ClipboardPayload::ImageOffer(offer) => {
                        write!(f, "ClipboardImageOffer(from={from}…, {offer})")
                    }
                    ClipboardPayload::FileOffer(offer) => {
                        write!(f, "ClipboardFiles(from={from}…, {offer})")
                    }
                    ClipboardPayload::FilePull { offer_id, token } => write!(
                        f,
                        "ClipboardFilePull(from={from}…, offer={offer_id:016x}, token={token:016x})"
                    ),
                }
            }
            ProtoEvent::HostInputState { state, generation } => {
                write!(f, "HostInputState({state:?}, generation={generation})")
            }
            ProtoEvent::HostInputStateAck { state, generation } => {
                write!(f, "HostInputStateAck({state:?}, generation={generation})")
            }
            ProtoEvent::DisplayLayout {
                version,
                epoch,
                generation,
                layout,
            } => {
                write!(
                    f,
                    "DisplayLayout(v{version}, epoch={epoch}, generation={generation}, {} rects)",
                    layout.len()
                )
            }
            ProtoEvent::HandoverEnter {
                serial,
                pos,
                cross_fraction,
            } => match cross_fraction {
                Some(fraction) => {
                    write!(f, "HandoverEnter({serial}, {pos}, {fraction:.4})")
                }
                None => write!(f, "HandoverEnter({serial}, {pos}, no-warp)"),
            },
            ProtoEvent::HandoverInput { serial, event } => {
                write!(f, "HandoverInput({serial}, {event})")
            }
            ProtoEvent::HandoverAck { serial, warp } => {
                write!(f, "HandoverAck({serial}, warp={warp:?})")
            }
            ProtoEvent::HandoverLeave { serial, mode } => {
                write!(f, "HandoverLeave({serial}, mode={mode})")
            }
            ProtoEvent::HandoverLeaveAck { serial } => {
                write!(f, "HandoverLeaveAck({serial})")
            }
            ProtoEvent::OwnershipLost { serial } => write!(f, "OwnershipLost({serial})"),
            ProtoEvent::InputFrame(frame) => write!(f, "{frame}"),
            ProtoEvent::InputAck {
                serial,
                applied_seq,
            } => write!(f, "InputAck({serial}, applied={applied_seq})"),
            ProtoEvent::InputLeave {
                serial,
                mode,
                last_seq,
            } => write!(f, "InputLeave({serial}, mode={mode}, last={last_seq})"),
            ProtoEvent::UpdateOrder(order) => write!(
                f,
                "UpdateOrder({:016x}/{}, {:?}, secs={}, version={:?})",
                order.run, order.attempt, order.step, order.secs, order.version
            ),
            ProtoEvent::UpdateReport(report) => write!(
                f,
                "UpdateReport({:016x}/{}, version={:?}, support={}, state={}, {}%, error={}, flags={})",
                report.run,
                report.attempt,
                report.version,
                report.support,
                report.state,
                report.percent,
                report.error,
                report.flags
            ),
        }
    }
}

#[derive(Clone, Copy, TryFromPrimitive, IntoPrimitive, Debug)]
#[repr(u8)]
pub enum EventType {
    PointerMotion,
    PointerButton,
    PointerAxis,
    PointerAxisValue120,
    KeyboardKey,
    KeyboardModifiers,
    Ping,
    Pong,
    Enter,
    Leave,
    Ack,
    Bounds,
    MotionAbsolute,
    CursorPos,
    Hello,
    ReceiverSensitivity,
    /// Variable-length clipboard frame; not decodable through the
    /// fixed-size [`MAX_EVENT_SIZE`] buffer path. See
    /// [`decode_clipboard_event`].
    Clipboard,
    /// Fixed-size host lock/unlock state. Appended after Clipboard so every
    /// existing event tag remains wire-stable for older peers.
    HostInputState,
    /// Acknowledgement for [`EventType::HostInputState`].
    HostInputStateAck,
    /// Variable-length full monitor topology. Appended so existing event tags
    /// remain wire-stable and old peers simply skip the unknown datagram.
    DisplayLayout,
    /// Atomic Enter + optional cursor landing handshake. Appended so all
    /// legacy tags remain wire-stable.
    HandoverEnter,
    /// Serial-scoped input frame carrying one nested legacy input payload.
    HandoverInput,
    /// Atomic handover acknowledgement with cursor-warp outcome.
    HandoverAck,
    /// Serial-scoped, retry-safe leave.
    HandoverLeave,
    /// Acknowledgement for [`EventType::HandoverLeave`].
    HandoverLeaveAck,
    /// Receiver reports that a handover serial no longer owns input.
    OwnershipLost,
    /// Variable-length clipboard file offer ([`ClipboardPayload::FileOffer`]).
    /// Appended so legacy tags stay wire-stable; old peers skip it.
    ClipboardFileOffer,
    /// Variable-length file pull request ([`ClipboardPayload::FilePull`]).
    ClipboardFilePull,
    FileDrop,
    FileReturn,
    FileHover,
    FilePreview,
    /// 32: exit spec sent by the host (fixed 12 bytes).
    ExitEdges,
    /// 33: acknowledgement of [`EventType::ExitEdges`] (fixed 10 bytes).
    ExitEdgesAck,
    /// 34: controlled machine reports the cursor hit an exit edge (fixed 12 bytes).
    EdgeExit,
    /// 35: variable-length layout part, see [`decode_group_layout`].
    GroupLayout,
    /// 36: variable-length group notice, see [`decode_group_control`].
    GroupControl,
    /// 37: variable-length announcement of a long clipboard text
    /// ([`ClipboardPayload::TextOffer`]).
    ClipboardTextOffer,
    /// 38: variable-length numbered input, see [`decode_input_frame`].
    InputFrame = 38,
    /// 39: executed-up-to acknowledgement of [`EventType::InputFrame`] (fixed 13 bytes).
    InputAck,
    /// 40: end of a handover that uses [`EventType::InputFrame`] (fixed 17 bytes).
    InputLeave,
    /// 41: variable-length step of an update, see [`decode_update`].
    UpdateOrder,
    /// 42: variable-length state of an update, see [`decode_update`].
    UpdateReport,
    /// 43: variable-length announcement of a clipboard image.
    ClipboardImageOffer,
}

impl EventType {
    /// Tags decoded by [`decode_clipboard_event`] rather than the
    /// fixed-buffer codec.
    pub fn is_clipboard(self) -> bool {
        matches!(
            self,
            EventType::Clipboard
                | EventType::ClipboardFileOffer
                | EventType::ClipboardFilePull
                | EventType::ClipboardTextOffer
                | EventType::ClipboardImageOffer
        )
    }
}

fn input_event_wire_len(event_type: EventType) -> Option<usize> {
    match event_type {
        EventType::PointerMotion => Some(21),
        EventType::PointerButton => Some(13),
        EventType::PointerAxis => Some(15),
        EventType::PointerAxisValue120 => Some(6),
        EventType::KeyboardKey => Some(10),
        EventType::KeyboardModifiers => Some(17),
        _ => None,
    }
}

fn decode_input_payload(
    event_type: EventType,
    buf: &mut &[u8],
) -> Result<InputEvent, ProtocolError> {
    match event_type {
        EventType::PointerMotion => Ok(InputEvent::Pointer(PointerEvent::Motion {
            time: decode_u32(buf)?,
            dx: decode_f64(buf)?,
            dy: decode_f64(buf)?,
        })),
        EventType::PointerButton => Ok(InputEvent::Pointer(PointerEvent::Button {
            time: decode_u32(buf)?,
            button: decode_u32(buf)?,
            state: decode_u32(buf)?,
        })),
        EventType::PointerAxis => Ok(InputEvent::Pointer(PointerEvent::Axis {
            time: decode_u32(buf)?,
            axis: decode_u8(buf)?,
            value: decode_f64(buf)?,
            momentum: decode_u8(buf)? != 0,
        })),
        EventType::PointerAxisValue120 => Ok(InputEvent::Pointer(PointerEvent::AxisDiscrete120 {
            axis: decode_u8(buf)?,
            value: decode_i32(buf)?,
        })),
        EventType::KeyboardKey => Ok(InputEvent::Keyboard(KeyboardEvent::Key {
            time: decode_u32(buf)?,
            key: decode_u32(buf)?,
            state: decode_u8(buf)?,
        })),
        EventType::KeyboardModifiers => Ok(InputEvent::Keyboard(KeyboardEvent::Modifiers {
            depressed: decode_u32(buf)?,
            latched: decode_u32(buf)?,
            locked: decode_u32(buf)?,
            group: decode_u32(buf)?,
        })),
        other => Err(ProtocolError::InvalidTransactionalInput(other)),
    }
}

impl ProtoEvent {
    /// Construct a [`ProtoEvent::Hello`] stamped with this build's
    /// [`PROTOCOL_MAGIC`] and the given short commit hash.
    pub fn hello(commit: [u8; 8]) -> Self {
        ProtoEvent::Hello {
            magic: PROTOCOL_MAGIC,
            commit,
            capabilities: PROTOCOL_CAPABILITIES,
        }
    }

    /// Construct a topology event using this build's supported wire version.
    pub fn display_layout(layout: DisplayLayout) -> Self {
        Self::display_layout_generation(layout, 0, 0)
    }

    /// Construct a topology event with a wrapping monotonic generation.
    pub fn display_layout_generation(layout: DisplayLayout, epoch: u64, generation: u32) -> Self {
        Self::DisplayLayout {
            version: DISPLAY_LAYOUT_VERSION,
            epoch,
            generation,
            layout,
        }
    }

    fn event_type(&self) -> EventType {
        match self {
            ProtoEvent::Input(e) => match e {
                InputEvent::Pointer(p) => match p {
                    PointerEvent::Motion { .. } => EventType::PointerMotion,
                    PointerEvent::Button { .. } => EventType::PointerButton,
                    PointerEvent::Axis { .. } => EventType::PointerAxis,
                    PointerEvent::AxisDiscrete120 { .. } => EventType::PointerAxisValue120,
                },
                InputEvent::Keyboard(k) => match k {
                    KeyboardEvent::Key { .. } => EventType::KeyboardKey,
                    KeyboardEvent::Modifiers { .. } => EventType::KeyboardModifiers,
                },
                InputEvent::Clipboard(c) => match c {
                    ClipboardEvent::Text(_) => EventType::Clipboard,
                    ClipboardEvent::Image(_) => EventType::ClipboardImageOffer,
                    // Local paths never go on the wire; the service turns
                    // them into a `ClipboardPayload::FileOffer` first.
                    ClipboardEvent::Files(_) => EventType::ClipboardFileOffer,
                },
            },
            ProtoEvent::Ping => EventType::Ping,
            ProtoEvent::Pong(_) => EventType::Pong,
            ProtoEvent::Enter(_) => EventType::Enter,
            ProtoEvent::Leave(_) => EventType::Leave,
            ProtoEvent::Ack(_) => EventType::Ack,
            ProtoEvent::Bounds { .. } => EventType::Bounds,
            ProtoEvent::MotionAbsolute { .. } => EventType::MotionAbsolute,
            ProtoEvent::CursorPos { .. } => EventType::CursorPos,
            ProtoEvent::Hello { .. } => EventType::Hello,
            ProtoEvent::ReceiverSensitivity { .. } => EventType::ReceiverSensitivity,
            ProtoEvent::Clipboard { content, .. } => content.event_type(),
            ProtoEvent::HostInputState { .. } => EventType::HostInputState,
            ProtoEvent::HostInputStateAck { .. } => EventType::HostInputStateAck,
            ProtoEvent::DisplayLayout { .. } => EventType::DisplayLayout,
            ProtoEvent::HandoverEnter { .. } => EventType::HandoverEnter,
            ProtoEvent::FilePreview { .. } => EventType::FilePreview,
            ProtoEvent::FileHover { .. } => EventType::FileHover,
            ProtoEvent::FileDrop { .. } => EventType::FileDrop,
            ProtoEvent::FileReturn { .. } => EventType::FileReturn,
            ProtoEvent::HandoverInput { .. } => EventType::HandoverInput,
            ProtoEvent::HandoverAck { .. } => EventType::HandoverAck,
            ProtoEvent::HandoverLeave { .. } => EventType::HandoverLeave,
            ProtoEvent::HandoverLeaveAck { .. } => EventType::HandoverLeaveAck,
            ProtoEvent::OwnershipLost { .. } => EventType::OwnershipLost,
            ProtoEvent::ExitEdges { .. } => EventType::ExitEdges,
            ProtoEvent::ExitEdgesAck { .. } => EventType::ExitEdgesAck,
            ProtoEvent::EdgeExit { .. } => EventType::EdgeExit,
            ProtoEvent::GroupLayout(_) => EventType::GroupLayout,
            ProtoEvent::GroupControl(_) => EventType::GroupControl,
            ProtoEvent::InputFrame(_) => EventType::InputFrame,
            ProtoEvent::InputAck { .. } => EventType::InputAck,
            ProtoEvent::InputLeave { .. } => EventType::InputLeave,
            ProtoEvent::UpdateOrder(_) => EventType::UpdateOrder,
            ProtoEvent::UpdateReport(_) => EventType::UpdateReport,
        }
    }
}

impl TryFrom<[u8; MAX_EVENT_SIZE]> for ProtoEvent {
    type Error = ProtocolError;

    fn try_from(buf: [u8; MAX_EVENT_SIZE]) -> Result<Self, Self::Error> {
        let mut buf = &buf[..];
        let event_type = decode_u8(&mut buf)?;
        match EventType::try_from(event_type)? {
            event_type @ (EventType::PointerMotion
            | EventType::PointerButton
            | EventType::PointerAxis
            | EventType::PointerAxisValue120
            | EventType::KeyboardKey
            | EventType::KeyboardModifiers) => {
                Ok(Self::Input(decode_input_payload(event_type, &mut buf)?))
            }
            EventType::Ping => Ok(Self::Ping),
            EventType::Pong => Ok(Self::Pong(decode_u8(&mut buf)? != 0)),
            EventType::Enter => Ok(Self::Enter(decode_u8(&mut buf)?.try_into()?)),
            EventType::Leave => Ok(Self::Leave(decode_u32(&mut buf)?)),
            EventType::Ack => Ok(Self::Ack(decode_u32(&mut buf)?)),
            EventType::Bounds => Ok(Self::Bounds {
                width: decode_u32(&mut buf)?,
                height: decode_u32(&mut buf)?,
            }),
            EventType::MotionAbsolute => Ok(Self::MotionAbsolute {
                x: decode_i32(&mut buf)?,
                y: decode_i32(&mut buf)?,
            }),
            EventType::CursorPos => Ok(Self::CursorPos {
                pos: decode_u8(&mut buf)?.try_into()?,
                nx: decode_f32(&mut buf)?,
                ny: decode_f32(&mut buf)?,
            }),
            EventType::Hello => {
                let mut magic = [0u8; 8];
                for b in magic.iter_mut() {
                    *b = decode_u8(&mut buf)?;
                }
                let mut commit = [0u8; 8];
                for b in commit.iter_mut() {
                    *b = decode_u8(&mut buf)?;
                }
                Ok(Self::Hello {
                    magic,
                    commit,
                    capabilities: decode_u32(&mut buf)?,
                })
            }
            EventType::ReceiverSensitivity => Ok(Self::ReceiverSensitivity {
                mouse_sensitivity: decode_f64(&mut buf)?,
            }),
            // Clipboard frames are variable-length and never arrive
            // through the fixed-size buffer path; the connect/listen
            // layer routes them through `decode_clipboard_event`.
            EventType::Clipboard
            | EventType::ClipboardFileOffer
            | EventType::ClipboardFilePull
            | EventType::ClipboardTextOffer => Err(ProtocolError::BufferTooSmall),
            EventType::HostInputState => Ok(Self::HostInputState {
                state: decode_u8(&mut buf)?.try_into()?,
                generation: decode_u32(&mut buf)?,
            }),
            EventType::HostInputStateAck => Ok(Self::HostInputStateAck {
                state: decode_u8(&mut buf)?.try_into()?,
                generation: decode_u32(&mut buf)?,
            }),
            // DisplayLayout frames are variable-length and never arrive
            // through the fixed-size buffer path.
            EventType::DisplayLayout | EventType::FilePreview => Err(ProtocolError::BufferTooSmall),
            EventType::HandoverEnter => {
                let serial = decode_u32(&mut buf)?;
                if serial == 0 {
                    return Err(ProtocolError::InvalidHandoverSerial);
                }
                let pos = decode_u8(&mut buf)?.try_into()?;
                let present = decode_u8(&mut buf)?;
                let fraction = decode_f32(&mut buf)?;
                let cross_fraction = match present {
                    0 => None,
                    1 if fraction.is_finite() && (0.0..=1.0).contains(&fraction) => Some(fraction),
                    1 => return Err(ProtocolError::InvalidCrossFraction(fraction)),
                    flag => return Err(ProtocolError::InvalidOptionalFlag(flag)),
                };
                Ok(Self::HandoverEnter {
                    serial,
                    pos,
                    cross_fraction,
                })
            }
            EventType::HandoverInput => {
                let serial = decode_nonzero_handover_serial(&mut buf)?;
                let input_type = EventType::try_from(decode_u8(&mut buf)?)?;
                Ok(Self::HandoverInput {
                    serial,
                    event: decode_input_payload(input_type, &mut buf)?,
                })
            }
            EventType::HandoverAck => Ok(Self::HandoverAck {
                serial: decode_nonzero_handover_serial(&mut buf)?,
                warp: decode_u8(&mut buf)?.try_into()?,
            }),
            EventType::FileHover => {
                if decode_u8(&mut buf)? != FILE_DRAG_VERSION {
                    return Err(ProtocolError::InvalidFileDrag);
                }
                Ok(Self::FileHover {
                    serial: decode_nonzero_handover_serial(&mut buf)?,
                })
            }
            EventType::FileDrop | EventType::FileReturn => {
                let version = decode_u8(&mut buf)?;
                let serial = decode_nonzero_handover_serial(&mut buf)?;
                let offer_id = decode_u64(&mut buf)?;
                if version != FILE_DRAG_VERSION || offer_id == 0 {
                    return Err(ProtocolError::InvalidFileDrag);
                }
                if event_type == EventType::FileDrop as u8 {
                    Ok(Self::FileDrop { serial, offer_id })
                } else {
                    Ok(Self::FileReturn { serial, offer_id })
                }
            }
            EventType::HandoverLeave => Ok(Self::HandoverLeave {
                serial: decode_nonzero_handover_serial(&mut buf)?,
                mode: decode_u32(&mut buf)?,
            }),
            EventType::HandoverLeaveAck => Ok(Self::HandoverLeaveAck {
                serial: decode_nonzero_handover_serial(&mut buf)?,
            }),
            EventType::OwnershipLost => Ok(Self::OwnershipLost {
                serial: decode_nonzero_handover_serial(&mut buf)?,
            }),
            EventType::ExitEdges => {
                decode_grid_version(&mut buf)?;
                let serial = decode_nonzero_handover_serial(&mut buf)?;
                let rev = decode_u32(&mut buf)?;
                let report_mask = decode_u8(&mut buf)?;
                if report_mask & !0x0F != 0 {
                    return Err(ProtocolError::InvalidGroupFrame(
                        "ExitEdges report_mask uses bits above the four edges",
                    ));
                }
                let host_side = match decode_u8(&mut buf)? {
                    GRID_NO_SIDE => None,
                    side => Some(Position::try_from(side).map_err(|_| {
                        ProtocolError::InvalidGroupFrame("ExitEdges host_side out of range")
                    })?),
                };
                if host_side.is_some_and(|side| report_mask & (1 << u8::from(side)) != 0) {
                    return Err(ProtocolError::InvalidGroupFrame(
                        "ExitEdges host_side is also in report_mask",
                    ));
                }
                Ok(Self::ExitEdges {
                    serial,
                    rev,
                    report_mask,
                    host_side,
                })
            }
            EventType::ExitEdgesAck => {
                decode_grid_version(&mut buf)?;
                Ok(Self::ExitEdgesAck {
                    serial: decode_nonzero_handover_serial(&mut buf)?,
                    rev: decode_u32(&mut buf)?,
                })
            }
            EventType::EdgeExit => {
                decode_grid_version(&mut buf)?;
                let serial = decode_nonzero_handover_serial(&mut buf)?;
                let side = Position::try_from(decode_u8(&mut buf)?)
                    .map_err(|_| ProtocolError::InvalidGroupFrame("EdgeExit side out of range"))?;
                let present = decode_u8(&mut buf)?;
                let fraction = decode_f32(&mut buf)?;
                let fraction = match present {
                    // present = 0: write 0 in the fraction byte, ignore it when reading
                    0 => None,
                    1 if fraction.is_finite() && (0.0..=1.0).contains(&fraction) => Some(fraction),
                    1 => return Err(ProtocolError::InvalidCrossFraction(fraction)),
                    _ => {
                        return Err(ProtocolError::InvalidGroupFrame(
                            "EdgeExit present flag out of range",
                        ));
                    }
                };
                Ok(Self::EdgeExit {
                    serial,
                    side,
                    fraction,
                })
            }
            // Layout and group frames are variable-length and decoded by decode_group_layout / decode_group_control.
            EventType::GroupLayout
            | EventType::GroupControl
            | EventType::UpdateOrder
            | EventType::UpdateReport
            | EventType::ClipboardImageOffer => Err(ProtocolError::BufferTooSmall),
            // Variable-length, decoded by decode_input_frame.
            EventType::InputFrame => Err(ProtocolError::BufferTooSmall),
            EventType::InputAck => Ok(Self::InputAck {
                serial: decode_nonzero_handover_serial(&mut buf)?,
                applied_seq: decode_u64(&mut buf)?,
            }),
            EventType::InputLeave => Ok(Self::InputLeave {
                serial: decode_nonzero_handover_serial(&mut buf)?,
                mode: decode_u32(&mut buf)?,
                last_seq: decode_u64(&mut buf)?,
            }),
        }
    }
}

/// Read the version byte of events 32-36; if it is not [`GRID_VERSION`], report `InvalidGrid(received version)`.
fn decode_grid_version(buf: &mut &[u8]) -> Result<(), ProtocolError> {
    match decode_u8(buf)? {
        GRID_VERSION => Ok(()),
        version => Err(ProtocolError::InvalidGrid(version)),
    }
}

/// Decode one canonical fixed-size protocol datagram.
///
/// Unlike [`TryFrom<[u8; MAX_EVENT_SIZE]>`], this entry point retains the
/// datagram's received length and rejects both truncated and overlong frames.
/// A legacy 17-byte [`ProtoEvent::Hello`] is the sole exception: its omitted
/// trailing capability bitmap is decoded as zero. Variable-length Clipboard
/// and DisplayLayout frames must use their dedicated decoders.
pub fn decode_fixed_event(bytes: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    let Some(&tag) = bytes.first() else {
        return Err(ProtocolError::BufferTooSmall);
    };
    let event_type = EventType::try_from(tag)?;
    let (length_is_valid, expected) = match event_type {
        EventType::PointerMotion => (bytes.len() == 21, "21 bytes"),
        EventType::PointerButton => (bytes.len() == 13, "13 bytes"),
        EventType::PointerAxis => (bytes.len() == 15, "15 bytes"),
        EventType::PointerAxisValue120 => (bytes.len() == 6, "6 bytes"),
        EventType::KeyboardKey => (bytes.len() == 10, "10 bytes"),
        EventType::KeyboardModifiers => (bytes.len() == 17, "17 bytes"),
        EventType::Ping => (bytes.len() == 1, "1 byte"),
        EventType::Pong | EventType::Enter => (bytes.len() == 2, "2 bytes"),
        EventType::Leave | EventType::Ack => (bytes.len() == 5, "5 bytes"),
        EventType::Bounds | EventType::MotionAbsolute | EventType::ReceiverSensitivity => {
            (bytes.len() == 9, "9 bytes")
        }
        EventType::CursorPos => (bytes.len() == 10, "10 bytes"),
        EventType::Hello => (matches!(bytes.len(), 17 | 21), "17 or 21 bytes"),
        EventType::HostInputState | EventType::HostInputStateAck => (bytes.len() == 6, "6 bytes"),
        EventType::HandoverEnter => (bytes.len() == 11, "11 bytes"),
        EventType::HandoverInput => {
            let valid = bytes
                .get(5)
                .and_then(|tag| EventType::try_from(*tag).ok())
                .and_then(input_event_wire_len)
                .is_some_and(|input_len| bytes.len() == 5 + input_len);
            (
                valid,
                "a 5-byte transaction header plus one canonical input frame",
            )
        }
        EventType::HandoverAck => (bytes.len() == 6, "6 bytes"),
        EventType::FileHover => (bytes.len() == 6, "6 bytes"),
        EventType::FileDrop | EventType::FileReturn => (bytes.len() == 14, "14 bytes"),
        EventType::HandoverLeave => (bytes.len() == 9, "9 bytes"),
        EventType::HandoverLeaveAck | EventType::OwnershipLost => (bytes.len() == 5, "5 bytes"),
        EventType::ExitEdges | EventType::EdgeExit => (bytes.len() == 12, "12 bytes"),
        EventType::ExitEdgesAck => (bytes.len() == 10, "10 bytes"),
        EventType::InputAck => (bytes.len() == 13, "13 bytes"),
        EventType::InputLeave => (bytes.len() == 17, "17 bytes"),
        EventType::Clipboard
        | EventType::ClipboardFileOffer
        | EventType::ClipboardFilePull
        | EventType::ClipboardTextOffer
        | EventType::ClipboardImageOffer
        | EventType::FilePreview
        | EventType::DisplayLayout
        | EventType::GroupLayout
        | EventType::InputFrame
        | EventType::UpdateOrder
        | EventType::UpdateReport
        | EventType::GroupControl => (false, "a dedicated variable-length frame"),
    };
    if !length_is_valid {
        return Err(ProtocolError::InvalidEventLength {
            event_type,
            actual: bytes.len(),
            expected,
        });
    }

    let mut padded = [0u8; MAX_EVENT_SIZE];
    padded[..bytes.len()].copy_from_slice(bytes);
    padded.try_into()
}

impl From<ProtoEvent> for ([u8; MAX_EVENT_SIZE], usize) {
    fn from(event: ProtoEvent) -> Self {
        let mut buf = [0u8; MAX_EVENT_SIZE];
        let mut len = 0usize;
        {
            let mut buf = &mut buf[..];
            let buf = &mut buf;
            let len = &mut len;
            encode_u8(buf, len, event.event_type() as u8);
            match event {
                ProtoEvent::Input(event) => match event {
                    InputEvent::Pointer(p) => match p {
                        PointerEvent::Motion { time, dx, dy } => {
                            encode_u32(buf, len, time);
                            encode_f64(buf, len, dx);
                            encode_f64(buf, len, dy);
                        }
                        PointerEvent::Button {
                            time,
                            button,
                            state,
                        } => {
                            encode_u32(buf, len, time);
                            encode_u32(buf, len, button);
                            encode_u32(buf, len, state);
                        }
                        PointerEvent::Axis {
                            time,
                            axis,
                            value,
                            momentum,
                        } => {
                            encode_u32(buf, len, time);
                            encode_u8(buf, len, axis);
                            encode_f64(buf, len, value);
                            encode_u8(buf, len, momentum as u8);
                        }
                        PointerEvent::AxisDiscrete120 { axis, value } => {
                            encode_u8(buf, len, axis);
                            encode_i32(buf, len, value);
                        }
                    },
                    InputEvent::Keyboard(k) => match k {
                        KeyboardEvent::Key { time, key, state } => {
                            encode_u32(buf, len, time);
                            encode_u32(buf, len, key);
                            encode_u8(buf, len, state);
                        }
                        KeyboardEvent::Modifiers {
                            depressed,
                            latched,
                            locked,
                            group,
                        } => {
                            encode_u32(buf, len, depressed);
                            encode_u32(buf, len, latched);
                            encode_u32(buf, len, locked);
                            encode_u32(buf, len, group);
                        }
                    },
                    InputEvent::Clipboard(_) => {
                        panic!(
                            "ProtoEvent::Input(Clipboard) cannot use the fixed-buffer \
                             encoder; route via encode_clipboard_event"
                        );
                    }
                },
                ProtoEvent::Ping => {}
                ProtoEvent::Pong(alive) => encode_u8(buf, len, alive as u8),
                ProtoEvent::Enter(pos) => encode_u8(buf, len, pos as u8),
                ProtoEvent::Leave(serial) => encode_u32(buf, len, serial),
                ProtoEvent::Ack(serial) => encode_u32(buf, len, serial),
                ProtoEvent::Bounds { width, height } => {
                    encode_u32(buf, len, width);
                    encode_u32(buf, len, height);
                }
                ProtoEvent::MotionAbsolute { x, y } => {
                    encode_i32(buf, len, x);
                    encode_i32(buf, len, y);
                }
                ProtoEvent::CursorPos { pos, nx, ny } => {
                    encode_u8(buf, len, pos as u8);
                    encode_f32(buf, len, nx);
                    encode_f32(buf, len, ny);
                }
                ProtoEvent::Hello {
                    magic,
                    commit,
                    capabilities,
                } => {
                    for b in magic.iter() {
                        encode_u8(buf, len, *b);
                    }
                    for b in commit.iter() {
                        encode_u8(buf, len, *b);
                    }
                    encode_u32(buf, len, capabilities);
                }
                ProtoEvent::ReceiverSensitivity { mouse_sensitivity } => {
                    encode_f64(buf, len, mouse_sensitivity);
                }
                ProtoEvent::Clipboard { .. } => {
                    panic!(
                        "ProtoEvent::Clipboard cannot use the fixed-buffer encoder; \
                         route via encode_clipboard_event"
                    );
                }
                ProtoEvent::HostInputState { state, generation }
                | ProtoEvent::HostInputStateAck { state, generation } => {
                    encode_u8(buf, len, state as u8);
                    encode_u32(buf, len, generation);
                }
                ProtoEvent::DisplayLayout { .. } => {
                    panic!(
                        "ProtoEvent::DisplayLayout cannot use the fixed-buffer encoder; \
                         route via encode_display_layout_event"
                    );
                }
                ProtoEvent::HandoverEnter {
                    serial,
                    pos,
                    cross_fraction,
                } => {
                    encode_u32(buf, len, serial);
                    encode_u8(buf, len, pos as u8);
                    encode_u8(buf, len, cross_fraction.is_some() as u8);
                    encode_f32(buf, len, cross_fraction.unwrap_or(0.0));
                }
                ProtoEvent::HandoverInput { serial, event } => {
                    encode_u32(buf, len, serial);
                    let (inner, inner_len): ([u8; MAX_EVENT_SIZE], usize) =
                        ProtoEvent::Input(event).into();
                    for byte in &inner[..inner_len] {
                        encode_u8(buf, len, *byte);
                    }
                }
                ProtoEvent::HandoverAck { serial, warp } => {
                    encode_u32(buf, len, serial);
                    encode_u8(buf, len, warp as u8);
                }
                ProtoEvent::FilePreview { .. } => {
                    panic!("file drag preview needs variable-length encoding")
                }
                ProtoEvent::FileHover { serial } => {
                    encode_u8(buf, len, FILE_DRAG_VERSION);
                    encode_u32(buf, len, serial);
                }
                ProtoEvent::FileDrop { serial, offer_id }
                | ProtoEvent::FileReturn { serial, offer_id } => {
                    encode_u8(buf, len, FILE_DRAG_VERSION);
                    encode_u32(buf, len, serial);
                    encode_u64(buf, len, offer_id);
                }
                ProtoEvent::HandoverLeave { serial, mode } => {
                    encode_u32(buf, len, serial);
                    encode_u32(buf, len, mode);
                }
                ProtoEvent::HandoverLeaveAck { serial } | ProtoEvent::OwnershipLost { serial } => {
                    encode_u32(buf, len, serial)
                }
                ProtoEvent::ExitEdges {
                    serial,
                    rev,
                    report_mask,
                    host_side,
                } => {
                    encode_u8(buf, len, GRID_VERSION);
                    encode_u32(buf, len, serial);
                    encode_u32(buf, len, rev);
                    encode_u8(buf, len, report_mask);
                    encode_u8(buf, len, host_side.map_or(GRID_NO_SIDE, u8::from));
                }
                ProtoEvent::ExitEdgesAck { serial, rev } => {
                    encode_u8(buf, len, GRID_VERSION);
                    encode_u32(buf, len, serial);
                    encode_u32(buf, len, rev);
                }
                ProtoEvent::EdgeExit {
                    serial,
                    side,
                    fraction,
                } => {
                    encode_u8(buf, len, GRID_VERSION);
                    encode_u32(buf, len, serial);
                    encode_u8(buf, len, side as u8);
                    encode_u8(buf, len, fraction.is_some() as u8);
                    encode_f32(buf, len, fraction.unwrap_or(0.0));
                }
                ProtoEvent::GroupLayout(_) => {
                    panic!(
                        "ProtoEvent::GroupLayout cannot use the fixed-buffer encoder; \
                         route via encode_group_layout"
                    );
                }
                ProtoEvent::UpdateOrder(_) | ProtoEvent::UpdateReport(_) => {
                    panic!(
                        "update events cannot use the fixed-buffer encoder; \
                         route via encode_update"
                    );
                }
                ProtoEvent::GroupControl(_) => {
                    panic!(
                        "ProtoEvent::GroupControl cannot use the fixed-buffer encoder; \
                         route via encode_group_control"
                    );
                }
                ProtoEvent::InputFrame(_) => {
                    panic!(
                        "ProtoEvent::InputFrame cannot use the fixed-buffer encoder; \
                         route via encode_input_frame"
                    );
                }
                ProtoEvent::InputAck {
                    serial,
                    applied_seq,
                } => {
                    encode_u32(buf, len, serial);
                    encode_u64(buf, len, applied_seq);
                }
                ProtoEvent::InputLeave {
                    serial,
                    mode,
                    last_seq,
                } => {
                    encode_u32(buf, len, serial);
                    encode_u32(buf, len, mode);
                    encode_u64(buf, len, last_seq);
                }
            }
        }
        (buf, len)
    }
}

macro_rules! decode_impl {
    ($t:ty) => {
        paste! {
            fn [<decode_ $t>](data: &mut &[u8]) -> Result<$t, ProtocolError> {
                let (int_bytes, rest) = data.split_at(size_of::<$t>());
                *data = rest;
                Ok($t::from_be_bytes(int_bytes.try_into().unwrap()))
            }
        }
    };
}

decode_impl!(u8);
decode_impl!(u32);
decode_impl!(u64);
decode_impl!(i32);
decode_impl!(f32);
decode_impl!(f64);

fn decode_nonzero_handover_serial(data: &mut &[u8]) -> Result<u32, ProtocolError> {
    let serial = decode_u32(data)?;
    if serial == 0 {
        Err(ProtocolError::InvalidHandoverSerial)
    } else {
        Ok(serial)
    }
}

macro_rules! encode_impl {
    ($t:ty) => {
        paste! {
            fn [<encode_ $t>](buf: &mut &mut [u8], amt: &mut usize, n: $t) {
                let src = n.to_be_bytes();
                let data = std::mem::take(buf);
                let (int_bytes, rest) = data.split_at_mut(size_of::<$t>());
                int_bytes.copy_from_slice(&src);
                *amt += size_of::<$t>();
                *buf = rest
            }
        }
    };
}

encode_impl!(u8);
encode_impl!(u32);
encode_impl!(u64);
encode_impl!(i32);
encode_impl!(f32);
encode_impl!(f64);

/// Content of a [`ProtoEvent::InputFrame`]: the input numbered `first_seq`,
/// `first_seq + 1`, ... of handover `serial`.
#[derive(Clone, PartialEq)]
pub struct InputFrame {
    pub serial: u32,
    /// Number of the first item; numbering starts at 1. An empty frame carries
    /// the number the next item will get.
    pub first_seq: u64,
    /// Keys the host still holds at the time of sending, at most [`MAX_HELD_KEYS`].
    pub held_keys: Vec<u32>,
    pub items: Vec<InputEvent>,
}

impl InputFrame {
    /// Encoded length of a frame with `held_keys` held keys and no items.
    pub const fn empty_len(held_keys: usize) -> usize {
        INPUT_FRAME_HEADER_SIZE + held_keys * size_of::<u32>()
    }

    /// Length `item` adds to a frame. `None` if it can't travel in one.
    pub fn item_len(item: &InputEvent) -> Option<usize> {
        match item {
            InputEvent::Clipboard(_) => None,
            item => input_event_wire_len(ProtoEvent::Input(item.clone()).event_type()),
        }
    }
}

/// Ends up in logs: never shows which keys were pressed.
impl Display for InputFrame {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "InputFrame({}, first={}, {} items, {} held)",
            self.serial,
            self.first_seq,
            self.items.len(),
            self.held_keys.len()
        )
    }
}

impl Debug for InputFrame {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

/// Encode one input frame (event 38).
///
/// Wire format: `[tag=38][ver=1][serial u32][first_seq u64][held count u8]
/// [item count u16][held keys u32 each]`, followed by the items, each in the
/// encoding of [`ProtoEvent::Input`] including its tag and without padding.
/// Integers are big-endian.
pub fn encode_input_frame(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError> {
    let ProtoEvent::InputFrame(frame) = event else {
        return Err(ProtocolError::InvalidInputFrame("not an input frame"));
    };
    if frame.serial == 0 {
        return Err(ProtocolError::InvalidHandoverSerial);
    }
    check_input_seq(frame.first_seq, frame.items.len())?;
    if frame.held_keys.len() > MAX_HELD_KEYS {
        return Err(ProtocolError::InvalidInputFrame("too many held keys"));
    }
    let mut len = InputFrame::empty_len(frame.held_keys.len());
    for item in &frame.items {
        len += InputFrame::item_len(item)
            .ok_or(ProtocolError::InvalidInputFrame("item is not input"))?;
    }
    if len > MAX_INPUT_FRAME_SIZE {
        return Err(ProtocolError::InvalidInputFrame("frame too large"));
    }
    let mut buf = Vec::with_capacity(len);
    buf.push(EventType::InputFrame as u8);
    buf.push(INPUT_FRAME_VERSION);
    buf.extend_from_slice(&frame.serial.to_be_bytes());
    buf.extend_from_slice(&frame.first_seq.to_be_bytes());
    buf.push(frame.held_keys.len() as u8);
    buf.extend_from_slice(&(frame.items.len() as u16).to_be_bytes());
    for key in &frame.held_keys {
        buf.extend_from_slice(&key.to_be_bytes());
    }
    for item in &frame.items {
        let (bytes, item_len): ([u8; MAX_EVENT_SIZE], usize) =
            ProtoEvent::Input(item.clone()).into();
        buf.extend_from_slice(&bytes[..item_len]);
    }
    debug_assert_eq!(buf.len(), len);
    Ok(buf)
}

/// Decode a frame produced by [`encode_input_frame`]. Unknown versions, serial
/// or number zero, items that are not input, truncation and extra bytes are
/// rejected.
pub fn decode_input_frame(buf: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    let mut data = buf;
    if take(&mut data, 1)?[0] != EventType::InputFrame as u8 {
        return Err(ProtocolError::InvalidInputFrame("unexpected event tag"));
    }
    let version = take(&mut data, 1)?[0];
    if version != INPUT_FRAME_VERSION {
        return Err(ProtocolError::UnsupportedInputFrameVersion(version));
    }
    if buf.len() > MAX_INPUT_FRAME_SIZE {
        return Err(ProtocolError::InvalidInputFrame("frame too large"));
    }
    let serial = take_u32(&mut data)?;
    if serial == 0 {
        return Err(ProtocolError::InvalidHandoverSerial);
    }
    let first_seq = take_u64(&mut data)?;
    let held_count = usize::from(take(&mut data, 1)?[0]);
    let item_count = usize::from(take_u16(&mut data)?);
    check_input_seq(first_seq, item_count)?;
    if held_count > MAX_HELD_KEYS {
        return Err(ProtocolError::InvalidInputFrame("too many held keys"));
    }
    let mut held_keys = Vec::with_capacity(held_count);
    for _ in 0..held_count {
        held_keys.push(take_u32(&mut data)?);
    }
    // Not reserved from the claimed count: the frame may be far shorter.
    let mut items = Vec::new();
    for _ in 0..item_count {
        let tag = EventType::try_from(*data.first().ok_or(ProtocolError::BufferTooSmall)?)?;
        let len = input_event_wire_len(tag).ok_or(ProtocolError::InvalidTransactionalInput(tag))?;
        let mut item = &take(&mut data, len)?[1..];
        items.push(decode_input_payload(tag, &mut item)?);
    }
    if !data.is_empty() {
        return Err(ProtocolError::InvalidInputFrame("trailing data"));
    }
    Ok(ProtoEvent::InputFrame(InputFrame {
        serial,
        first_seq,
        held_keys,
        items,
    }))
}

fn check_input_seq(first_seq: u64, items: usize) -> Result<(), ProtocolError> {
    if first_seq == 0 || first_seq.checked_add(items as u64).is_none() {
        return Err(ProtocolError::InvalidInputFrame("number out of range"));
    }
    Ok(())
}

/// Variable-length frame with its own version. The file name limit keeps one packet under 1200 bytes.
pub fn encode_drag_preview(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError> {
    let ProtoEvent::FilePreview {
        serial,
        return_offer,
        preview,
    } = event
    else {
        return Err(ProtocolError::InvalidFileDrag);
    };
    if *serial == 0 || !preview.valid() {
        return Err(ProtocolError::InvalidFileDrag);
    }
    let mut buf = vec![EventType::FilePreview as u8, 1];
    buf.extend_from_slice(&serial.to_be_bytes());
    buf.extend_from_slice(&return_offer.map_or(0, |id| id.get()).to_be_bytes());
    buf.extend_from_slice(&preview.count.to_be_bytes());
    buf.push(u8::from(preview.folder));
    buf.extend_from_slice(&(preview.name.len() as u16).to_be_bytes());
    buf.extend_from_slice(preview.name.as_bytes());
    Ok(buf)
}

pub fn decode_drag_preview(mut buf: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    if !(22..=1045).contains(&buf.len())
        || decode_u8(&mut buf)? != EventType::FilePreview as u8
        || decode_u8(&mut buf)? != 1
    {
        return Err(ProtocolError::InvalidFileDrag);
    }
    let serial = decode_nonzero_handover_serial(&mut buf)?;
    let return_offer = std::num::NonZeroU64::new(decode_u64(&mut buf)?);
    let count = decode_u32(&mut buf)?;
    let folder = decode_u8(&mut buf)?;
    let len = u16::from_be_bytes([decode_u8(&mut buf)?, decode_u8(&mut buf)?]);
    if buf.len() != usize::from(len) || folder > 1 {
        return Err(ProtocolError::InvalidFileDrag);
    }
    let preview = input_event::DragPreview {
        name: String::from_utf8(buf.to_vec())?,
        folder: folder == 1,
        count,
    };
    if !preview.valid() {
        return Err(ProtocolError::InvalidFileDrag);
    }
    Ok(ProtoEvent::FilePreview {
        serial,
        return_offer,
        preview,
    })
}

/// Encode a bounded full-display topology frame.
///
/// Wire format:
/// `[event_type: u8][version: u8][epoch: u64][generation: u32][count: u8][rects: count * 16 bytes]`,
/// where each rectangle is `(i32 x, i32 y, u32 width, u32 height)` in
/// big-endian order. Layouts larger than [`MAX_DISPLAY_RECTS`] are rejected so
/// callers can retain the complete rectangular `Bounds` fallback rather than
/// advertise a partial, incorrect contour.
pub fn encode_display_layout_event(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError> {
    let (version, epoch, generation, layout) = match event {
        ProtoEvent::DisplayLayout {
            version,
            epoch,
            generation,
            layout,
        } => (*version, *epoch, *generation, layout),
        _ => panic!("encode_display_layout_event called on non-display-layout event"),
    };
    if version != DISPLAY_LAYOUT_VERSION {
        return Err(ProtocolError::UnsupportedDisplayLayoutVersion(version));
    }
    if layout.len() > MAX_DISPLAY_RECTS {
        return Err(ProtocolError::InvalidDisplayRectCount(layout.len()));
    }

    let rects: Vec<DisplayRect> = layout.rectangles().map(|(_, rect)| rect).collect();
    let mut buf = Vec::with_capacity(15 + rects.len() * 16);
    buf.push(EventType::DisplayLayout as u8);
    buf.push(version);
    buf.extend_from_slice(&epoch.to_be_bytes());
    buf.extend_from_slice(&generation.to_be_bytes());
    buf.push(rects.len() as u8);
    for rect in rects {
        let (x, y) = rect.origin();
        let (width, height) = rect.size();
        buf.extend_from_slice(&x.to_be_bytes());
        buf.extend_from_slice(&y.to_be_bytes());
        buf.extend_from_slice(&width.to_be_bytes());
        buf.extend_from_slice(&height.to_be_bytes());
    }
    debug_assert!(buf.len() <= MAX_DISPLAY_LAYOUT_SIZE);
    Ok(buf)
}

/// Decode a topology frame produced by [`encode_display_layout_event`].
/// Unknown versions, excessive counts, invalid rectangles, truncation, and
/// trailing bytes are rejected without allocating from untrusted sizes.
pub fn decode_display_layout_event(buf: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    if buf.len() > MAX_DISPLAY_LAYOUT_SIZE {
        return Err(ProtocolError::DisplayLayoutTooLarge(buf.len()));
    }
    if buf.len() < 15 {
        return Err(ProtocolError::BufferTooSmall);
    }
    if !matches!(EventType::try_from(buf[0])?, EventType::DisplayLayout) {
        return Err(ProtocolError::BufferTooSmall);
    }
    let version = buf[1];
    if version != DISPLAY_LAYOUT_VERSION {
        return Err(ProtocolError::UnsupportedDisplayLayoutVersion(version));
    }
    let epoch = u64::from_be_bytes(buf[2..10].try_into().expect("eight bytes"));
    let generation = u32::from_be_bytes(buf[10..14].try_into().expect("four bytes"));
    let count = usize::from(buf[14]);
    if count > MAX_DISPLAY_RECTS {
        return Err(ProtocolError::InvalidDisplayRectCount(count));
    }
    let expected_len = 15 + count * 16;
    if buf.len() < expected_len {
        return Err(ProtocolError::BufferTooSmall);
    }
    if buf.len() > expected_len {
        return Err(ProtocolError::DisplayLayoutTrailingData);
    }

    let mut data = &buf[15..];
    let mut rects = Vec::with_capacity(count);
    for index in 0..count {
        let x = decode_layout_i32(&mut data)?;
        let y = decode_layout_i32(&mut data)?;
        let width = decode_layout_u32(&mut data)?;
        let height = decode_layout_u32(&mut data)?;
        let rect = DisplayRect::new(x, y, width, height)
            .ok_or(ProtocolError::InvalidDisplayRectangle(index))?;
        rects.push(rect);
    }
    Ok(ProtoEvent::DisplayLayout {
        version,
        epoch,
        generation,
        layout: DisplayLayout::from_rects(rects),
    })
}

fn decode_layout_i32(data: &mut &[u8]) -> Result<i32, ProtocolError> {
    if data.len() < size_of::<i32>() {
        return Err(ProtocolError::BufferTooSmall);
    }
    let (bytes, rest) = data.split_at(size_of::<i32>());
    *data = rest;
    Ok(i32::from_be_bytes(bytes.try_into().expect("four bytes")))
}

fn decode_layout_u32(data: &mut &[u8]) -> Result<u32, ProtocolError> {
    if data.len() < size_of::<u32>() {
        return Err(ProtocolError::BufferTooSmall);
    }
    let (bytes, rest) = data.split_at(size_of::<u32>());
    *data = rest;
    Ok(u32::from_be_bytes(bytes.try_into().expect("four bytes")))
}

/// Payload carried by a [`ProtoEvent::Clipboard`] frame.
#[derive(Clone, PartialEq, Eq)]
pub enum ClipboardPayload {
    /// Clipboard text.
    Text(String),
    /// Text too long for a frame was copied on the originator. The receiver
    /// fetches it over the TLS file channel right away.
    TextOffer(TextOffer),
    /// Image content was copied on the originator. The pixels are fetched
    /// over the TLS file channel after this small announcement.
    ImageOffer(ImageOffer),
    /// Files were copied on the originator. Only this metadata travels on
    /// the DTLS channel; the bytes are pulled over the TLS file channel
    /// when the user pastes.
    FileOffer(FileOffer),
    /// Point-to-point control frame: the sender asks the peer that dialed
    /// it to open a TLS file connection back and push offer `offer_id`,
    /// tagged with `token`. Never applied to a clipboard or re-fanned.
    /// `offer_id` may also name a [`TextOffer`].
    FilePull { offer_id: u64, token: u64 },
}

/// Ends up in logs: never shows the text.
impl Debug for ClipboardPayload {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ClipboardPayload::Text(text) => write!(f, "Text({} bytes)", text.len()),
            ClipboardPayload::TextOffer(offer) => write!(f, "TextOffer({offer})"),
            ClipboardPayload::ImageOffer(offer) => write!(f, "ImageOffer({offer})"),
            ClipboardPayload::FileOffer(offer) => write!(f, "FileOffer({offer})"),
            ClipboardPayload::FilePull { offer_id, token } => {
                write!(f, "FilePull({offer_id:016x}, token={token:016x})")
            }
        }
    }
}

impl ClipboardPayload {
    fn event_type(&self) -> EventType {
        match self {
            ClipboardPayload::Text(_) => EventType::Clipboard,
            ClipboardPayload::TextOffer(_) => EventType::ClipboardTextOffer,
            ClipboardPayload::ImageOffer(_) => EventType::ClipboardImageOffer,
            ClipboardPayload::FileOffer(_) => EventType::ClipboardFileOffer,
            ClipboardPayload::FilePull { .. } => EventType::ClipboardFilePull,
        }
    }
}

impl From<String> for ClipboardPayload {
    fn from(text: String) -> Self {
        ClipboardPayload::Text(text)
    }
}

impl From<&str> for ClipboardPayload {
    fn from(text: &str) -> Self {
        ClipboardPayload::Text(text.to_owned())
    }
}

/// Metadata of a set of copied files. `id` is random per copy and names
/// the offer for the whole relay chain; `names` are the top-level entry
/// names for logs and notifications and may be truncated to fit the frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileOffer {
    pub id: u64,
    pub total_bytes: u64,
    pub file_count: u64,
    pub names: Vec<String>,
}

impl Display for FileOffer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "offer {:016x}: {} file(s), {} bytes, {:?}",
            self.id, self.file_count, self.total_bytes, self.names
        )
    }
}

/// Announces a text that is too long for a clipboard frame. `id` is random
/// per copy and names the text for the whole relay chain.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct TextOffer {
    pub id: u64,
    /// Length of the UTF-8 text.
    pub bytes: u64,
    pub sha256: [u8; 32],
    /// Milliseconds from the copy until this was sent.
    pub age_ms: u32,
}

/// Announces an image that is fetched over the TLS file channel.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ImageOffer {
    pub id: u64,
    /// Length of the RGBA pixel buffer.
    pub bytes: u64,
    pub width: u32,
    pub height: u32,
    pub sha256: [u8; 32],
    /// Milliseconds from the copy until this was sent.
    pub age_ms: u32,
}

impl Display for ImageOffer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "image {:016x}: {}x{}, {} bytes",
            self.id, self.width, self.height, self.bytes
        )
    }
}

impl Debug for ImageOffer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

impl Display for TextOffer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "text {:016x}: {} bytes", self.id, self.bytes)
    }
}

impl Debug for TextOffer {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self, f)
    }
}

/// Length of the frame that carries `text` itself.
fn text_frame_len(from_fingerprint: &str, text: &str) -> usize {
    1 + 4 + from_fingerprint.len() + 4 + text.len()
}

/// Whether `text` travels in a clipboard frame of its own, as opposed to
/// being announced with a [`TextOffer`].
pub fn clipboard_text_fits(from_fingerprint: &str, text: &str) -> bool {
    text_frame_len(from_fingerprint, text) <= MAX_CLIPBOARD_SIZE
}

/// Wire format for clipboard frames. Every variant starts with
/// `[event_type: u8][fp_len: u32 BE][fp: utf8]`, followed by:
///
/// - [`EventType::Clipboard`]: `[text_len: u32 BE][text: utf8]`
/// - [`EventType::ClipboardFileOffer`]: `[id: u64][total_bytes: u64]
///   [file_count: u64][name_count: u16]` then per name `[len: u16][utf8]`
/// - [`EventType::ClipboardFilePull`]: `[offer_id: u64][token: u64]`
/// - [`EventType::ClipboardTextOffer`]: `[id: u64][bytes: u64][sha256: 32]
///   [age_ms: u32]`
/// - [`EventType::ClipboardImageOffer`]: `[id: u64][bytes: u64][width: u32]
///   [height: u32][sha256: 32][age_ms: u32]`
///
/// All integers are big-endian. The total length is bounded by
/// [`MAX_CLIPBOARD_SIZE`]; offer names that don't fit are dropped.
pub fn encode_clipboard_event(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError> {
    let text_payload;
    let (from_fingerprint, content) = match event {
        ProtoEvent::Clipboard {
            from_fingerprint,
            content,
        } => (from_fingerprint.as_str(), content),
        ProtoEvent::Input(InputEvent::Clipboard(ClipboardEvent::Text(content))) => {
            // Convenience: capture-side callers carry only the text;
            // the originator fingerprint is empty until the service
            // layer stamps it in.
            text_payload = ClipboardPayload::Text(content.clone());
            ("", &text_payload)
        }
        _ => panic!("encode_clipboard_event called on non-clipboard event"),
    };
    let fp_bytes = from_fingerprint.as_bytes();
    let header = 1 + 4 + fp_bytes.len();
    let mut buf = Vec::with_capacity(header + 64);
    buf.push(content.event_type() as u8);
    buf.extend_from_slice(&(fp_bytes.len() as u32).to_be_bytes());
    buf.extend_from_slice(fp_bytes);
    match content {
        ClipboardPayload::Text(text) => {
            let text_bytes = text.as_bytes();
            if !clipboard_text_fits(from_fingerprint, text) {
                let total = text_frame_len(from_fingerprint, text);
                return Err(ProtocolError::ClipboardTooLarge(total));
            }
            buf.extend_from_slice(&(text_bytes.len() as u32).to_be_bytes());
            buf.extend_from_slice(text_bytes);
        }
        ClipboardPayload::TextOffer(offer) => {
            buf.extend_from_slice(&offer.id.to_be_bytes());
            buf.extend_from_slice(&offer.bytes.to_be_bytes());
            buf.extend_from_slice(&offer.sha256);
            buf.extend_from_slice(&offer.age_ms.to_be_bytes());
            if buf.len() > MAX_CLIPBOARD_SIZE {
                return Err(ProtocolError::ClipboardTooLarge(buf.len()));
            }
        }
        ClipboardPayload::ImageOffer(offer) => {
            if offer.width == 0
                || offer.height == 0
                || u64::from(offer.width)
                    .checked_mul(u64::from(offer.height))
                    .and_then(|pixels| pixels.checked_mul(4))
                    != Some(offer.bytes)
                || offer.bytes > MAX_IMAGE_BYTES as u64
            {
                return Err(ProtocolError::InvalidClipboardImage);
            }
            buf.extend_from_slice(&offer.id.to_be_bytes());
            buf.extend_from_slice(&offer.bytes.to_be_bytes());
            buf.extend_from_slice(&offer.width.to_be_bytes());
            buf.extend_from_slice(&offer.height.to_be_bytes());
            buf.extend_from_slice(&offer.sha256);
            buf.extend_from_slice(&offer.age_ms.to_be_bytes());
            if buf.len() > MAX_CLIPBOARD_SIZE {
                return Err(ProtocolError::ClipboardTooLarge(buf.len()));
            }
        }
        ClipboardPayload::FileOffer(offer) => {
            buf.extend_from_slice(&offer.id.to_be_bytes());
            buf.extend_from_slice(&offer.total_bytes.to_be_bytes());
            buf.extend_from_slice(&offer.file_count.to_be_bytes());
            let count_at = buf.len();
            buf.extend_from_slice(&0u16.to_be_bytes());
            if buf.len() > MAX_CLIPBOARD_SIZE {
                return Err(ProtocolError::ClipboardTooLarge(buf.len()));
            }
            let mut count: u16 = 0;
            for name in &offer.names {
                let bytes = name.as_bytes();
                if bytes.len() > u16::MAX as usize
                    || buf.len() + 2 + bytes.len() > MAX_CLIPBOARD_SIZE
                    || count == u16::MAX
                {
                    break;
                }
                buf.extend_from_slice(&(bytes.len() as u16).to_be_bytes());
                buf.extend_from_slice(bytes);
                count += 1;
            }
            buf[count_at..count_at + 2].copy_from_slice(&count.to_be_bytes());
        }
        ClipboardPayload::FilePull { offer_id, token } => {
            buf.extend_from_slice(&offer_id.to_be_bytes());
            buf.extend_from_slice(&token.to_be_bytes());
            if buf.len() > MAX_CLIPBOARD_SIZE {
                return Err(ProtocolError::ClipboardTooLarge(buf.len()));
            }
        }
    }
    Ok(buf)
}

fn take<'a>(data: &mut &'a [u8], n: usize) -> Result<&'a [u8], ProtocolError> {
    if data.len() < n {
        return Err(ProtocolError::BufferTooSmall);
    }
    let (head, rest) = data.split_at(n);
    *data = rest;
    Ok(head)
}

fn take_u16(data: &mut &[u8]) -> Result<u16, ProtocolError> {
    Ok(u16::from_be_bytes(take(data, 2)?.try_into().expect("2")))
}

fn take_u32(data: &mut &[u8]) -> Result<u32, ProtocolError> {
    Ok(u32::from_be_bytes(take(data, 4)?.try_into().expect("4")))
}

fn take_u64(data: &mut &[u8]) -> Result<u64, ProtocolError> {
    Ok(u64::from_be_bytes(take(data, 8)?.try_into().expect("8")))
}

/// Decode a clipboard frame produced by [`encode_clipboard_event`].
pub fn decode_clipboard_event(buf: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    if buf.len() > MAX_CLIPBOARD_SIZE {
        return Err(ProtocolError::ClipboardTooLarge(buf.len()));
    }
    let mut data = buf;
    let event_type = EventType::try_from(take(&mut data, 1)?[0])?;
    if !event_type.is_clipboard() {
        // Wrong-type tag in the clipboard channel — treat as a buffer
        // mismatch rather than silently producing some other variant.
        return Err(ProtocolError::BufferTooSmall);
    }
    let fp_len = take_u32(&mut data)? as usize;
    let from_fingerprint = String::from_utf8(take(&mut data, fp_len)?.to_vec())?;
    let content = match event_type {
        EventType::Clipboard => {
            let text_len = take_u32(&mut data)? as usize;
            ClipboardPayload::Text(String::from_utf8(take(&mut data, text_len)?.to_vec())?)
        }
        EventType::ClipboardFileOffer => {
            let id = take_u64(&mut data)?;
            let total_bytes = take_u64(&mut data)?;
            let file_count = take_u64(&mut data)?;
            let count = take_u16(&mut data)?;
            let mut names = Vec::with_capacity(count.min(256) as usize);
            for _ in 0..count {
                let len = take_u16(&mut data)? as usize;
                names.push(String::from_utf8(take(&mut data, len)?.to_vec())?);
            }
            ClipboardPayload::FileOffer(FileOffer {
                id,
                total_bytes,
                file_count,
                names,
            })
        }
        EventType::ClipboardFilePull => ClipboardPayload::FilePull {
            offer_id: take_u64(&mut data)?,
            token: take_u64(&mut data)?,
        },
        EventType::ClipboardTextOffer => ClipboardPayload::TextOffer(TextOffer {
            id: take_u64(&mut data)?,
            bytes: take_u64(&mut data)?,
            sha256: take(&mut data, 32)?.try_into().expect("32"),
            age_ms: take_u32(&mut data)?,
        }),
        EventType::ClipboardImageOffer => {
            let id = take_u64(&mut data)?;
            let bytes = take_u64(&mut data)?;
            let width = take_u32(&mut data)?;
            let height = take_u32(&mut data)?;
            let sha256 = take(&mut data, 32)?.try_into().expect("32");
            let age_ms = take_u32(&mut data)?;
            if width == 0
                || height == 0
                || u64::from(width)
                    .checked_mul(u64::from(height))
                    .and_then(|pixels| pixels.checked_mul(4))
                    != Some(bytes)
                || bytes > MAX_IMAGE_BYTES as u64
            {
                return Err(ProtocolError::InvalidClipboardImage);
            }
            ClipboardPayload::ImageOffer(ImageOffer {
                id,
                bytes,
                width,
                height,
                sha256,
                age_ms,
            })
        }
        _ => unreachable!("is_clipboard checked above"),
    };
    Ok(ProtoEvent::Clipboard {
        from_fingerprint,
        content,
    })
}

/// One part of the layout (event 35). The whole layout is assembled by `(epoch, seq)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupLayoutPart {
    pub epoch: u32,
    pub seq: u32,
    /// starts at 0, must be less than `parts`
    pub part: u16,
    /// at least 1
    pub parts: u16,
    /// the 32 raw bytes of the host certificate fingerprint
    pub host_fp: [u8; 32],
    /// 1..=[`GROUP_LAYOUT_MAX_ENTRIES`] entries
    pub entries: Vec<GroupLayoutEntry>,
}

/// One computer in the layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupLayoutEntry {
    pub fp: [u8; 32],
    pub x: i16,
    pub y: i16,
    pub os: GroupOs,
    /// at most [`GROUP_NAME_MAX`] bytes
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum GroupOs {
    Unknown = 0,
    Macos = 1,
    Windows = 2,
    Linux = 3,
}

/// Group notice (event 36). `id` is generated by the requester and echoed back by every acknowledgement;
/// `LayoutAck` is the exception: its wire `id` is always 0 (see [`encode_group_control`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupControl {
    pub id: u64,
    pub op: GroupOp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GroupOp {
    /// 1: host -> controlled, show the identify window for `secs` seconds (1-30)
    Identify { secs: u8 },
    /// 2: controlled -> host, acknowledges the layout `(epoch, seq)`
    LayoutAck { epoch: u32, seq: u32 },
    /// 3: controlled -> host
    TakeoverRequest,
    /// 4: host -> controlled
    TakeoverGrant { epoch: u32 },
    /// 5: controlled -> host
    TakeoverGrantAck,
    /// 6: host -> controlled
    TakeoverDeny { reason: TakeoverDenyReason },
    /// 7: host -> controlled, `name` is at most [`GROUP_NAME_MAX`] bytes
    OwnerTransfer { new_fp: [u8; 32], name: String },
    /// 8: controlled -> host
    OwnerTransferAck,
    /// 9: host -> controlled
    Dismiss { round: u32 },
    /// 10: controlled -> host
    DismissAck,
}

impl GroupOp {
    fn code(&self) -> u8 {
        match self {
            GroupOp::Identify { .. } => 1,
            GroupOp::LayoutAck { .. } => 2,
            GroupOp::TakeoverRequest => 3,
            GroupOp::TakeoverGrant { .. } => 4,
            GroupOp::TakeoverGrantAck => 5,
            GroupOp::TakeoverDeny { .. } => 6,
            GroupOp::OwnerTransfer { .. } => 7,
            GroupOp::OwnerTransferAck => 8,
            GroupOp::Dismiss { .. } => 9,
            GroupOp::DismissAck => 10,
        }
    }
}

impl Display for GroupOp {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            GroupOp::Identify { secs } => write!(f, "Identify(secs={secs})"),
            GroupOp::LayoutAck { epoch, seq } => write!(f, "LayoutAck(epoch={epoch}, seq={seq})"),
            GroupOp::TakeoverRequest => write!(f, "TakeoverRequest"),
            GroupOp::TakeoverGrant { epoch } => write!(f, "TakeoverGrant(epoch={epoch})"),
            GroupOp::TakeoverGrantAck => write!(f, "TakeoverGrantAck"),
            GroupOp::TakeoverDeny { reason } => write!(f, "TakeoverDeny({reason:?})"),
            GroupOp::OwnerTransfer { new_fp, name } => write!(
                f,
                "OwnerTransfer(new_fp={:02x}{:02x}{:02x}{:02x}…, {}b name)",
                new_fp[0],
                new_fp[1],
                new_fp[2],
                new_fp[3],
                name.len()
            ),
            GroupOp::OwnerTransferAck => write!(f, "OwnerTransferAck"),
            GroupOp::Dismiss { round } => write!(f, "Dismiss(round={round})"),
            GroupOp::DismissAck => write!(f, "DismissAck"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum TakeoverDenyReason {
    Other = 0,
    NotHost = 1,
    NotMember = 2,
    Busy = 3,
}

const GROUP_TRUNCATED: ProtocolError = ProtocolError::InvalidGroupFrame("truncated");

fn group_take<'a>(data: &mut &'a [u8], n: usize) -> Result<&'a [u8], ProtocolError> {
    take(data, n).map_err(|_| GROUP_TRUNCATED)
}

fn group_take_u8(data: &mut &[u8]) -> Result<u8, ProtocolError> {
    Ok(group_take(data, 1)?[0])
}

fn group_take_u16(data: &mut &[u8]) -> Result<u16, ProtocolError> {
    take_u16(data).map_err(|_| GROUP_TRUNCATED)
}

fn group_take_u32(data: &mut &[u8]) -> Result<u32, ProtocolError> {
    take_u32(data).map_err(|_| GROUP_TRUNCATED)
}

fn group_take_u64(data: &mut &[u8]) -> Result<u64, ProtocolError> {
    take_u64(data).map_err(|_| GROUP_TRUNCATED)
}

fn group_take_fp(data: &mut &[u8]) -> Result<[u8; 32], ProtocolError> {
    Ok(group_take(data, 32)?.try_into().expect("32 bytes"))
}

/// Read `name_len` and the name: exceeding [`GROUP_NAME_MAX`], truncation, or invalid UTF-8 all report `InvalidGroupFrame`.
fn group_take_name(data: &mut &[u8]) -> Result<String, ProtocolError> {
    let len = usize::from(group_take_u8(data)?);
    if len > GROUP_NAME_MAX {
        return Err(ProtocolError::InvalidGroupFrame(
            "name longer than 63 bytes",
        ));
    }
    String::from_utf8(group_take(data, len)?.to_vec())
        .map_err(|_| ProtocolError::InvalidGroupFrame("name is not valid UTF-8"))
}

fn group_push_name(buf: &mut Vec<u8>, name: &str) -> Result<(), ProtocolError> {
    if name.len() > GROUP_NAME_MAX {
        return Err(ProtocolError::InvalidGroupFrame(
            "name longer than 63 bytes",
        ));
    }
    buf.push(name.len() as u8);
    buf.extend_from_slice(name.as_bytes());
    Ok(())
}

/// Read the header tag and version. The version is checked first; a future version reports `InvalidGrid` even if the length differs.
fn group_frame_prefix(data: &mut &[u8], expected: EventType) -> Result<(), ProtocolError> {
    if group_take_u8(data)? != expected as u8 {
        return Err(ProtocolError::InvalidGroupFrame("unexpected event tag"));
    }
    match group_take_u8(data)? {
        GRID_VERSION => Ok(()),
        version => Err(ProtocolError::InvalidGrid(version)),
    }
}

/// Encode one layout part (event 35).
///
/// Wire format: `[tag=35][ver=1][epoch u32][seq u32][part u16][parts u16]
/// [host_fp 32B][count u8]`, followed by `count` entries `[fp 32B][x i16][y i16][os u8]
/// [name_len u8][name]`; integers are big-endian; one part is at most [`GROUP_LAYOUT_MAX_SIZE`] bytes.
/// Returns `InvalidGroupFrame` when a rule the decoder would reject is violated (part number, entry count, name length).
/// Panics if the input is not [`ProtoEvent::GroupLayout`].
pub fn encode_group_layout(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError> {
    let ProtoEvent::GroupLayout(layout) = event else {
        panic!("encode_group_layout called on non-group-layout event");
    };
    if layout.parts == 0 || layout.part >= layout.parts {
        return Err(ProtocolError::InvalidGroupFrame("part out of range"));
    }
    if layout.entries.is_empty() || layout.entries.len() > GROUP_LAYOUT_MAX_ENTRIES {
        return Err(ProtocolError::InvalidGroupFrame("entry count out of range"));
    }
    let mut buf = Vec::with_capacity(GROUP_LAYOUT_MAX_SIZE);
    buf.push(EventType::GroupLayout as u8);
    buf.push(GRID_VERSION);
    buf.extend_from_slice(&layout.epoch.to_be_bytes());
    buf.extend_from_slice(&layout.seq.to_be_bytes());
    buf.extend_from_slice(&layout.part.to_be_bytes());
    buf.extend_from_slice(&layout.parts.to_be_bytes());
    buf.extend_from_slice(&layout.host_fp);
    buf.push(layout.entries.len() as u8);
    for entry in &layout.entries {
        buf.extend_from_slice(&entry.fp);
        buf.extend_from_slice(&entry.x.to_be_bytes());
        buf.extend_from_slice(&entry.y.to_be_bytes());
        buf.push(entry.os.into());
        group_push_name(&mut buf, &entry.name)?;
    }
    debug_assert!(buf.len() <= GROUP_LAYOUT_MAX_SIZE);
    Ok(buf)
}

/// Decode one layout part produced by [`encode_group_layout`]. Only checks the structure of a single part;
/// whole-layout checks such as unique fingerprints and the host at `(0, 0)` are done by the assembler once all parts arrive.
pub fn decode_group_layout(buf: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    let mut data = buf;
    group_frame_prefix(&mut data, EventType::GroupLayout)?;
    if buf.len() > GROUP_LAYOUT_MAX_SIZE {
        return Err(ProtocolError::InvalidGroupFrame(
            "group layout frame too large",
        ));
    }
    let epoch = group_take_u32(&mut data)?;
    let seq = group_take_u32(&mut data)?;
    let part = group_take_u16(&mut data)?;
    let parts = group_take_u16(&mut data)?;
    if parts == 0 || part >= parts {
        return Err(ProtocolError::InvalidGroupFrame("part out of range"));
    }
    let host_fp = group_take_fp(&mut data)?;
    let count = usize::from(group_take_u8(&mut data)?);
    if count == 0 || count > GROUP_LAYOUT_MAX_ENTRIES {
        return Err(ProtocolError::InvalidGroupFrame("entry count out of range"));
    }
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let fp = group_take_fp(&mut data)?;
        let x = group_take_u16(&mut data)? as i16;
        let y = group_take_u16(&mut data)? as i16;
        let os = GroupOs::try_from(group_take_u8(&mut data)?)
            .map_err(|_| ProtocolError::InvalidGroupFrame("os out of range"))?;
        let name = group_take_name(&mut data)?;
        entries.push(GroupLayoutEntry { fp, x, y, os, name });
    }
    if !data.is_empty() {
        return Err(ProtocolError::InvalidGroupFrame("trailing data"));
    }
    Ok(ProtoEvent::GroupLayout(GroupLayoutPart {
        epoch,
        seq,
        part,
        parts,
        host_fp,
        entries,
    }))
}

/// Split the whole layout into parts of at most [`GROUP_LAYOUT_MAX_ENTRIES`] entries each, keeping the order.
/// `entries` should have at least 1 entry (including the host itself); when empty, returns an empty list (nothing to push).
///
/// # Panics
///
/// Panics if the part count exceeds `u16::MAX` (more than 655350 entries).
pub fn split_group_layout(
    epoch: u32,
    seq: u32,
    host_fp: [u8; 32],
    entries: Vec<GroupLayoutEntry>,
) -> Vec<ProtoEvent> {
    let parts = u16::try_from(entries.len().div_ceil(GROUP_LAYOUT_MAX_ENTRIES))
        .expect("group layout needs more than u16::MAX parts");
    let mut entries = entries.into_iter();
    (0..parts)
        .map(|part| {
            ProtoEvent::GroupLayout(GroupLayoutPart {
                epoch,
                seq,
                part,
                parts,
                host_fp,
                entries: entries.by_ref().take(GROUP_LAYOUT_MAX_ENTRIES).collect(),
            })
        })
        .collect()
}

/// Encode one group notice (event 36).
///
/// Wire format: `[tag=36][ver=1][op u8][id u64]` followed by the per-op content (see
/// contracts 5.4). `LayoutAck` acknowledges a `GroupLayout`, which has no `id`, so the wire `id`
/// is always written as 0, ignoring the struct value. Returns `InvalidGroupFrame`
/// when `Identify` `secs` is outside 1-30 or a name exceeds
/// [`GROUP_NAME_MAX`] bytes.
/// Panics if the input is not [`ProtoEvent::GroupControl`].
pub fn encode_group_control(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError> {
    let ProtoEvent::GroupControl(control) = event else {
        panic!("encode_group_control called on non-group-control event");
    };
    let id = match control.op {
        GroupOp::LayoutAck { .. } => 0,
        _ => control.id,
    };
    let mut buf = Vec::with_capacity(GROUP_CONTROL_HEADER_SIZE + 33 + GROUP_NAME_MAX);
    buf.push(EventType::GroupControl as u8);
    buf.push(GRID_VERSION);
    buf.push(control.op.code());
    buf.extend_from_slice(&id.to_be_bytes());
    match &control.op {
        GroupOp::Identify { secs } => {
            if !(1..=30).contains(secs) {
                return Err(ProtocolError::InvalidGroupFrame(
                    "identify secs out of range",
                ));
            }
            buf.push(*secs);
        }
        GroupOp::LayoutAck { epoch, seq } => {
            buf.extend_from_slice(&epoch.to_be_bytes());
            buf.extend_from_slice(&seq.to_be_bytes());
        }
        GroupOp::TakeoverGrant { epoch } => buf.extend_from_slice(&epoch.to_be_bytes()),
        GroupOp::TakeoverDeny { reason } => buf.push((*reason).into()),
        GroupOp::OwnerTransfer { new_fp, name } => {
            buf.extend_from_slice(new_fp);
            group_push_name(&mut buf, name)?;
        }
        GroupOp::Dismiss { round } => buf.extend_from_slice(&round.to_be_bytes()),
        GroupOp::TakeoverRequest
        | GroupOp::TakeoverGrantAck
        | GroupOp::OwnerTransferAck
        | GroupOp::DismissAck => {}
    }
    Ok(buf)
}

/// Decode a group notice produced by [`encode_group_control`]. A wrong version reports `InvalidGrid`;
/// an unknown op, a length that does not match the op (truncated or extra bytes), `secs` outside 1-30, an unknown
/// `reason`, an over-long name, or invalid UTF-8 reports `InvalidGroupFrame`. Any `id` value is valid.
pub fn decode_group_control(buf: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    let mut data = buf;
    group_frame_prefix(&mut data, EventType::GroupControl)?;
    let op = group_take_u8(&mut data)?;
    if !(1..=10).contains(&op) {
        return Err(ProtocolError::InvalidGroupFrame("unknown group control op"));
    }
    let id = group_take_u64(&mut data)?;
    let op = match op {
        1 => {
            let secs = group_take_u8(&mut data)?;
            if !(1..=30).contains(&secs) {
                return Err(ProtocolError::InvalidGroupFrame(
                    "identify secs out of range",
                ));
            }
            GroupOp::Identify { secs }
        }
        2 => GroupOp::LayoutAck {
            epoch: group_take_u32(&mut data)?,
            seq: group_take_u32(&mut data)?,
        },
        3 => GroupOp::TakeoverRequest,
        4 => GroupOp::TakeoverGrant {
            epoch: group_take_u32(&mut data)?,
        },
        5 => GroupOp::TakeoverGrantAck,
        6 => GroupOp::TakeoverDeny {
            reason: TakeoverDenyReason::try_from(group_take_u8(&mut data)?)
                .map_err(|_| ProtocolError::InvalidGroupFrame("unknown takeover deny reason"))?,
        },
        7 => GroupOp::OwnerTransfer {
            new_fp: group_take_fp(&mut data)?,
            name: group_take_name(&mut data)?,
        },
        8 => GroupOp::OwnerTransferAck,
        9 => GroupOp::Dismiss {
            round: group_take_u32(&mut data)?,
        },
        10 => GroupOp::DismissAck,
        _ => unreachable!("op range checked above"),
    };
    if !data.is_empty() {
        return Err(ProtocolError::InvalidGroupFrame("trailing data"));
    }
    Ok(ProtoEvent::GroupControl(GroupControl { id, op }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipboard_round_trip() {
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "abcd1234".into(),
            content: "hello, world".into(),
        };
        let bytes = encode_clipboard_event(&event).expect("encode");
        let decoded = decode_clipboard_event(&bytes).expect("decode");
        match decoded {
            ProtoEvent::Clipboard {
                from_fingerprint,
                content,
            } => {
                assert_eq!(from_fingerprint, "abcd1234");
                assert_eq!(content, ClipboardPayload::Text("hello, world".into()));
            }
            other => panic!("expected Clipboard, got {other}"),
        }
    }

    #[test]
    fn clipboard_too_large_rejected() {
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "fp".into(),
            content: "x".repeat(MAX_CLIPBOARD_SIZE).into(),
        };
        assert!(matches!(
            encode_clipboard_event(&event),
            Err(ProtocolError::ClipboardTooLarge(_))
        ));
    }

    #[test]
    fn clipboard_decode_truncated() {
        // Encode then truncate the trailing content bytes; decoder
        // must surface BufferTooSmall instead of returning a bogus
        // string with random capture from the underlying memory.
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "fp".into(),
            content: "some text".into(),
        };
        let bytes = encode_clipboard_event(&event).expect("encode");
        let truncated = &bytes[..bytes.len() - 1];
        assert!(matches!(
            decode_clipboard_event(truncated),
            Err(ProtocolError::BufferTooSmall)
        ));
    }

    #[test]
    fn clipboard_text_offer_round_trip() {
        let offer = TextOffer {
            id: 0x0123_4567_89ab_cdef,
            bytes: MAX_TEXT_BYTES as u64,
            sha256: std::array::from_fn(|i| i as u8),
            age_ms: 0x1234_5678,
        };
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "fp".into(),
            content: ClipboardPayload::TextOffer(offer),
        };
        let bytes = encode_clipboard_event(&event).expect("encode");
        let mut expected = vec![37, 0, 0, 0, 2, b'f', b'p'];
        expected.extend([0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]);
        expected.extend([0, 0, 0, 0, 0x06, 0x40, 0, 0]);
        expected.extend(0..32);
        expected.extend([0x12, 0x34, 0x56, 0x78]);
        assert_eq!(bytes, expected);
        assert!(matches!(
            decode_clipboard_event(&bytes).expect("decode"),
            ProtoEvent::Clipboard { from_fingerprint, content: ClipboardPayload::TextOffer(o) }
                if from_fingerprint == "fp" && o == offer
        ));
        for len in 1..bytes.len() {
            assert!(decode_clipboard_event(&bytes[..len]).is_err(), "{len}");
        }
    }

    #[test]
    fn clipboard_image_offer_round_trip_and_rejects_bad_dimensions() {
        let offer = ImageOffer {
            id: 9,
            bytes: 2 * 3 * 4,
            width: 2,
            height: 3,
            sha256: [7; 32],
            age_ms: 12,
        };
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "image-origin".into(),
            content: ClipboardPayload::ImageOffer(offer),
        };
        let bytes = encode_clipboard_event(&event).expect("encode");
        assert!(matches!(
            decode_clipboard_event(&bytes),
            Ok(ProtoEvent::Clipboard {
                from_fingerprint,
                content: ClipboardPayload::ImageOffer(decoded),
            }) if from_fingerprint == "image-origin" && decoded == offer
        ));
        let bad = ProtoEvent::Clipboard {
            from_fingerprint: "image-origin".into(),
            content: ClipboardPayload::ImageOffer(ImageOffer { bytes: 1, ..offer }),
        };
        assert!(matches!(
            encode_clipboard_event(&bad),
            Err(ProtocolError::InvalidClipboardImage)
        ));
    }

    #[test]
    fn short_text_keeps_its_frame_up_to_the_limit() {
        let fp = "ab:cd";
        let frame = |text: &str| {
            encode_clipboard_event(&ProtoEvent::Clipboard {
                from_fingerprint: fp.into(),
                content: text.into(),
            })
        };
        // The bytes earlier versions send and understand.
        assert_eq!(
            frame("hé").unwrap(),
            b"\x10\0\0\0\x05ab:cd\0\0\0\x03h\xc3\xa9"
        );
        let longest = "x".repeat(MAX_CLIPBOARD_SIZE - 1 - 4 - fp.len() - 4);
        assert!(clipboard_text_fits(fp, &longest));
        assert_eq!(frame(&longest).unwrap().len(), MAX_CLIPBOARD_SIZE);
        let longer = longest + "x";
        assert!(!clipboard_text_fits(fp, &longer));
        assert!(frame(&longer).is_err());
    }

    #[test]
    fn copied_text_is_never_displayed() {
        let content = ClipboardPayload::Text("secret".into());
        assert_eq!(format!("{content:?}"), "Text(6 bytes)");
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "ab:cd:ef:01".into(),
            content,
        };
        assert_eq!(event.to_string(), "Clipboard(from=ab:cd:ef…, 6 bytes)");
        let offer = TextOffer {
            id: 10,
            bytes: 5000,
            sha256: [7; 32],
            age_ms: 0,
        };
        assert_eq!(format!("{offer:?}"), "text 000000000000000a: 5000 bytes");
    }

    #[test]
    fn clipboard_file_offer_round_trip() {
        let offer = FileOffer {
            id: 0x0123_4567_89ab_cdef,
            total_bytes: 50 * 1024 * 1024 * 1024,
            file_count: 3,
            names: vec!["报告.pdf".into(), "photos".into()],
        };
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "fp".into(),
            content: ClipboardPayload::FileOffer(offer.clone()),
        };
        let bytes = encode_clipboard_event(&event).expect("encode");
        assert_eq!(bytes[0], EventType::ClipboardFileOffer as u8);
        assert!(matches!(
            decode_clipboard_event(&bytes).expect("decode"),
            ProtoEvent::Clipboard { from_fingerprint, content: ClipboardPayload::FileOffer(o) }
                if from_fingerprint == "fp" && o == offer
        ));
        assert!(decode_clipboard_event(&bytes[..bytes.len() - 1]).is_err());
    }

    #[test]
    fn clipboard_file_offer_drops_names_that_do_not_fit() {
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "fp".into(),
            content: ClipboardPayload::FileOffer(FileOffer {
                id: 1,
                total_bytes: 2,
                file_count: 1000,
                names: (0..1000).map(|i| format!("file-{i:04}.bin")).collect(),
            }),
        };
        let bytes = encode_clipboard_event(&event).expect("encode");
        assert!(bytes.len() <= MAX_CLIPBOARD_SIZE);
        let ProtoEvent::Clipboard {
            content: ClipboardPayload::FileOffer(decoded),
            ..
        } = decode_clipboard_event(&bytes).expect("decode")
        else {
            panic!("expected a file offer");
        };
        assert_eq!(decoded.file_count, 1000);
        assert!(!decoded.names.is_empty() && decoded.names.len() < 1000);
        assert_eq!(decoded.names[0], "file-0000.bin");
    }

    #[test]
    fn clipboard_file_pull_round_trip() {
        let event = ProtoEvent::Clipboard {
            from_fingerprint: "fp".into(),
            content: ClipboardPayload::FilePull {
                offer_id: 7,
                token: u64::MAX,
            },
        };
        let bytes = encode_clipboard_event(&event).expect("encode");
        assert_eq!(bytes[0], EventType::ClipboardFilePull as u8);
        assert!(matches!(
            decode_clipboard_event(&bytes).expect("decode"),
            ProtoEvent::Clipboard {
                content: ClipboardPayload::FilePull {
                    offer_id: 7,
                    token: u64::MAX
                },
                ..
            }
        ));
    }

    #[test]
    fn hello_round_trip_carries_magic_and_capabilities() {
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::hello(*b"abcd1234").into();
        assert_eq!(len, 21);
        match decode_fixed_event(&buf[..len]).expect("decode") {
            ProtoEvent::Hello {
                magic,
                commit,
                capabilities,
            } => {
                assert_eq!(magic, PROTOCOL_MAGIC);
                assert_eq!(&commit, b"abcd1234");
                assert_eq!(capabilities, PROTOCOL_CAPABILITIES);
            }
            other => panic!("expected Hello, got {other}"),
        }
    }

    #[test]
    fn hello_wire_prefix_remains_legacy_compatible() {
        let commit = *b"abcd1234";
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::hello(commit).into();

        // Legacy decoders consume only this unchanged 17-byte prefix and
        // ignore the newly appended capability bitmap.
        assert_eq!(len, 21);
        assert_eq!(buf[0], EventType::Hello as u8);
        assert_eq!(&buf[1..9], &PROTOCOL_MAGIC);
        assert_eq!(&buf[9..17], &commit);
    }

    #[test]
    fn legacy_hello_decodes_with_no_capabilities() {
        let (buf, _): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::hello(*b"abcd1234").into();
        match decode_fixed_event(&buf[..17]).expect("decode legacy Hello") {
            ProtoEvent::Hello {
                magic,
                commit,
                capabilities,
            } => {
                assert_eq!(magic, PROTOCOL_MAGIC);
                assert_eq!(&commit, b"abcd1234");
                assert_eq!(capabilities, 0);
            }
            other => panic!("expected Hello, got {other}"),
        }
    }

    #[test]
    fn foreign_hello_decodes_but_magic_mismatches() {
        // A Hello from a non-roamkey peer still decodes — the
        // connection layer is what rejects it, on the magic.
        let foreign = ProtoEvent::Hello {
            magic: *b"LAN-MOUS",
            commit: *b"00000000",
            capabilities: 0,
        };
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = foreign.into();
        let decoded = decode_fixed_event(&buf[..len]).expect("decode");
        assert!(!matches!(
            decoded,
            ProtoEvent::Hello { magic, .. } if magic == PROTOCOL_MAGIC
        ));
    }

    #[test]
    fn handover_enter_round_trips_with_and_without_cursor_landing() {
        assert_eq!(EventType::HandoverEnter as u8, 20);
        for cross_fraction in [Some(0.625), None] {
            let event = ProtoEvent::HandoverEnter {
                serial: 47,
                pos: Position::Left,
                cross_fraction,
            };
            let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = event.into();
            assert_eq!(len, 11);
            assert_eq!(buf[0], EventType::HandoverEnter as u8);
            assert!(matches!(
                decode_fixed_event(&buf[..len]).expect("decode"),
                ProtoEvent::HandoverEnter {
                    serial: 47,
                    pos: Position::Left,
                    cross_fraction: decoded,
                } if decoded == cross_fraction
            ));
        }
    }

    #[test]
    fn transactional_handover_frames_round_trip_without_moving_legacy_tags() {
        assert_eq!(EventType::HandoverEnter as u8, 20);
        assert_eq!(EventType::HandoverInput as u8, 21);
        assert_eq!(EventType::HandoverAck as u8, 22);
        assert_eq!(EventType::HandoverLeave as u8, 23);
        assert_eq!(EventType::HandoverLeaveAck as u8, 24);
        assert_eq!(EventType::OwnershipLost as u8, 25);
        assert_eq!(
            PROTOCOL_CAPABILITIES & CAP_TRANSACTIONAL_HANDOVER,
            CAP_TRANSACTIONAL_HANDOVER
        );

        let inputs = [
            InputEvent::Pointer(PointerEvent::Motion {
                time: 7,
                dx: -12.5,
                dy: 3.25,
            }),
            InputEvent::Keyboard(KeyboardEvent::Key {
                time: 8,
                key: 30,
                state: 1,
            }),
            InputEvent::Keyboard(KeyboardEvent::Modifiers {
                depressed: 1,
                latched: 2,
                locked: 4,
                group: 3,
            }),
        ];
        for expected in inputs {
            let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::HandoverInput {
                serial: 47,
                event: expected.clone(),
            }
            .into();
            assert!(matches!(
                decode_fixed_event(&buf[..len]).expect("decode transactional input"),
                ProtoEvent::HandoverInput { serial: 47, event } if event == expected
            ));
        }

        for warp in [
            HandoverWarpStatus::NotRequested,
            HandoverWarpStatus::Applied,
            HandoverWarpStatus::Unsupported,
        ] {
            let (buf, len): ([u8; MAX_EVENT_SIZE], usize) =
                ProtoEvent::HandoverAck { serial: 47, warp }.into();
            assert!(matches!(
                decode_fixed_event(&buf[..len]).expect("decode transactional Ack"),
                ProtoEvent::HandoverAck { serial: 47, warp: decoded } if decoded == warp
            ));
        }

        for event in [
            ProtoEvent::HandoverLeave {
                serial: 47,
                mode: LEAVE_RELEASE_ONLY,
            },
            ProtoEvent::HandoverLeaveAck { serial: 47 },
            ProtoEvent::OwnershipLost { serial: 47 },
        ] {
            let expected = format!("{event}");
            let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = event.into();
            assert_eq!(
                format!(
                    "{}",
                    decode_fixed_event(&buf[..len]).expect("decode transaction control")
                ),
                expected
            );
        }
    }

    #[test]
    fn transactional_frames_reject_zero_serial_and_invalid_warp_status() {
        let event = ProtoEvent::HandoverAck {
            serial: 47,
            warp: HandoverWarpStatus::Applied,
        };
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = event.into();

        let mut invalid = buf;
        invalid[1..5].copy_from_slice(&0u32.to_be_bytes());
        assert!(matches!(
            decode_fixed_event(&invalid[..len]),
            Err(ProtocolError::InvalidHandoverSerial)
        ));

        let mut invalid = buf;
        invalid[5] = 3;
        assert!(matches!(
            decode_fixed_event(&invalid[..len]),
            Err(ProtocolError::InvalidHandoverWarpStatus(_))
        ));
    }

    #[test]
    fn handover_enter_rejects_invalid_serial_flag_and_fraction() {
        let event = ProtoEvent::HandoverEnter {
            serial: 47,
            pos: Position::Bottom,
            cross_fraction: Some(0.25),
        };
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = event.into();

        let mut invalid = buf;
        invalid[1..5].copy_from_slice(&0u32.to_be_bytes());
        assert!(matches!(
            decode_fixed_event(&invalid[..len]),
            Err(ProtocolError::InvalidHandoverSerial)
        ));

        let mut invalid = buf;
        invalid[6] = 2;
        assert!(matches!(
            decode_fixed_event(&invalid[..len]),
            Err(ProtocolError::InvalidOptionalFlag(2))
        ));

        for fraction in [f32::NAN, -0.01, 1.01] {
            let mut invalid = buf;
            invalid[7..11].copy_from_slice(&fraction.to_be_bytes());
            assert!(matches!(
                decode_fixed_event(&invalid[..len]),
                Err(ProtocolError::InvalidCrossFraction(decoded))
                    if decoded.to_bits() == fraction.to_bits()
            ));
        }
    }

    #[test]
    fn fixed_decoder_rejects_truncated_and_overlong_frames() {
        let (ack, ack_len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::Ack(7).into();
        assert!(matches!(
            decode_fixed_event(&ack[..ack_len - 1]),
            Err(ProtocolError::InvalidEventLength {
                event_type: EventType::Ack,
                actual: 4,
                ..
            })
        ));
        assert!(matches!(
            decode_fixed_event(&ack[..ack_len + 1]),
            Err(ProtocolError::InvalidEventLength {
                event_type: EventType::Ack,
                actual: 6,
                ..
            })
        ));

        let (handover, handover_len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::HandoverEnter {
            serial: 8,
            pos: Position::Top,
            cross_fraction: None,
        }
        .into();
        assert!(matches!(
            decode_fixed_event(&handover[..handover_len - 1]),
            Err(ProtocolError::InvalidEventLength {
                event_type: EventType::HandoverEnter,
                actual: 10,
                ..
            })
        ));

        let (hello, hello_len): ([u8; MAX_EVENT_SIZE], usize) =
            ProtoEvent::hello(*b"abcd1234").into();
        for invalid_len in [18, 19, 20] {
            assert!(matches!(
                decode_fixed_event(&hello[..invalid_len]),
                Err(ProtocolError::InvalidEventLength {
                    event_type: EventType::Hello,
                    actual,
                    ..
                }) if actual == invalid_len
            ));
        }
        let mut overlong_hello = hello[..hello_len].to_vec();
        overlong_hello.push(0);
        assert!(matches!(
            decode_fixed_event(&overlong_hello),
            Err(ProtocolError::InvalidEventLength {
                event_type: EventType::Hello,
                actual: 22,
                ..
            })
        ));
    }

    #[test]
    fn leave_modes_round_trip() {
        for mode in [LEAVE_HANDOVER, LEAVE_RELEASE_ONLY] {
            let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::Leave(mode).into();
            assert_eq!(len, 1 + size_of::<u32>());
            assert!(matches!(
                buf.try_into().expect("decode"),
                ProtoEvent::Leave(decoded_mode) if decoded_mode == mode
            ));
        }
    }

    #[test]
    fn host_input_states_round_trip_without_shifting_existing_tags() {
        assert_eq!(EventType::Clipboard as u8, 16);
        assert_eq!(EventType::HostInputState as u8, 17);
        assert_eq!(EventType::HostInputStateAck as u8, 18);

        for state in [HostInputState::Unlocked, HostInputState::Locked] {
            let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::HostInputState {
                state,
                generation: 17,
            }
            .into();
            assert_eq!(len, 1 + size_of::<u8>() + size_of::<u32>());
            assert!(matches!(
                buf.try_into().expect("decode"),
                ProtoEvent::HostInputState { state: decoded, generation: 17 }
                    if decoded == state
            ));
        }
    }

    #[test]
    fn host_input_state_ack_round_trips() {
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::HostInputStateAck {
            state: HostInputState::Unlocked,
            generation: 23,
        }
        .into();
        assert_eq!(len, 1 + size_of::<u8>() + size_of::<u32>());
        assert!(matches!(
            buf.try_into().expect("decode"),
            ProtoEvent::HostInputStateAck {
                state: HostInputState::Unlocked,
                generation: 23,
            }
        ));
    }

    #[test]
    fn display_layout_round_trip_preserves_negative_origins() {
        assert_eq!(EventType::DisplayLayout as u8, 19);
        let layout = DisplayLayout::new([
            (-1728, 0, 1728, 1117),
            (0, 0, 3072, 1728),
            (836, 1728, 1280, 360),
        ]);
        let event = ProtoEvent::display_layout_generation(layout.clone(), 99, 42);
        let bytes = encode_display_layout_event(&event).expect("encode");
        assert_eq!(bytes.len(), 15 + 3 * 16);

        match decode_display_layout_event(&bytes).expect("decode") {
            ProtoEvent::DisplayLayout {
                version,
                epoch,
                generation,
                layout: decoded,
            } => {
                assert_eq!(version, DISPLAY_LAYOUT_VERSION);
                assert_eq!(epoch, 99);
                assert_eq!(generation, 42);
                assert_eq!(decoded, layout);
            }
            other => panic!("expected DisplayLayout, got {other}"),
        }
    }

    #[test]
    fn display_layout_encoder_rejects_partial_topology() {
        let layout =
            DisplayLayout::new((0..(MAX_DISPLAY_RECTS + 6)).map(|x| (x as i32 * 10, -20, 10, 20)));
        assert!(matches!(
            encode_display_layout_event(&ProtoEvent::display_layout(layout)),
            Err(ProtocolError::InvalidDisplayRectCount(count))
                if count == MAX_DISPLAY_RECTS + 6
        ));
    }

    #[test]
    fn display_layout_decoder_rejects_unknown_version_and_excessive_count() {
        let tag = EventType::DisplayLayout as u8;
        let header = |version, count| [tag, version, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 1, count];
        assert!(matches!(
            decode_display_layout_event(&header(DISPLAY_LAYOUT_VERSION + 1, 0)),
            Err(ProtocolError::UnsupportedDisplayLayoutVersion(_))
        ));
        assert!(matches!(
            decode_display_layout_event(&header(DISPLAY_LAYOUT_VERSION, 65)),
            Err(ProtocolError::InvalidDisplayRectCount(65))
        ));
    }

    #[test]
    fn display_layout_decoder_rejects_malformed_count_and_rectangle() {
        let tag = EventType::DisplayLayout as u8;
        assert!(matches!(
            decode_display_layout_event(&[
                tag,
                DISPLAY_LAYOUT_VERSION,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                9,
                0,
                0,
                0,
                1,
                1,
            ]),
            Err(ProtocolError::BufferTooSmall)
        ));

        let mut invalid_rect = vec![
            tag,
            DISPLAY_LAYOUT_VERSION,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            9,
            0,
            0,
            0,
            1,
            1,
        ];
        invalid_rect.extend_from_slice(&(-10i32).to_be_bytes());
        invalid_rect.extend_from_slice(&(-20i32).to_be_bytes());
        invalid_rect.extend_from_slice(&0u32.to_be_bytes());
        invalid_rect.extend_from_slice(&100u32.to_be_bytes());
        assert!(matches!(
            decode_display_layout_event(&invalid_rect),
            Err(ProtocolError::InvalidDisplayRectangle(0))
        ));
    }
}

#[cfg(test)]
mod file_drag_tests {
    use super::*;
    #[test]
    fn preview_round_trip_keeps_return_identity_and_rejects_invalid_names() {
        for return_offer in [None, std::num::NonZeroU64::new(42)] {
            let preview = input_event::DragPreview {
                name: "图纸 版本二".into(),
                folder: true,
                count: 3,
            };
            let frame = ProtoEvent::FilePreview {
                serial: 9,
                return_offer,
                preview: preview.clone(),
            };
            let bytes = encode_drag_preview(&frame).unwrap();
            assert_eq!(bytes[0], 31);
            assert!(decode_fixed_event(&bytes).is_err());
            let ProtoEvent::FilePreview {
                serial: 9,
                return_offer: id,
                preview: received,
            } = decode_drag_preview(&bytes).unwrap()
            else {
                panic!("drag preview round trip failed")
            };
            assert_eq!(id, return_offer);
            assert_eq!(received, preview);
            for len in 0..bytes.len() {
                assert!(decode_drag_preview(&bytes[..len]).is_err());
            }
            for (index, value) in [
                (1, 2),
                (5, 0),
                (17, 0),
                (18, 2),
                (21, b'/'),
                (21, 0),
                (21, 255),
            ] {
                let mut bad = bytes.clone();
                bad[index] = value;
                assert!(decode_drag_preview(&bad).is_err());
            }
            let mut extra = bytes;
            extra.push(0);
            assert!(decode_drag_preview(&extra).is_err());
        }
    }

    #[test]
    fn drag_frames_are_scoped_and_versioned() {
        assert_eq!(EventType::ClipboardFilePull as u8, 27);
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::FileHover { serial: 9 }.into();
        assert_eq!((buf[0], len), (30, 6));
        assert!(matches!(
            decode_fixed_event(&buf[..len]),
            Ok(ProtoEvent::FileHover { serial: 9 })
        ));
        assert!(decode_fixed_event(&buf[..len - 1]).is_err());
        for (tag, frame) in [
            (
                28,
                ProtoEvent::FileDrop {
                    serial: 3,
                    offer_id: u64::MAX,
                },
            ),
            (
                29,
                ProtoEvent::FileReturn {
                    serial: 3,
                    offer_id: u64::MAX,
                },
            ),
        ] {
            let (mut bytes, len): ([u8; MAX_EVENT_SIZE], usize) = frame.into();
            assert_eq!((bytes[0], len), (tag, 14));
            assert!(matches!(
                (tag, decode_fixed_event(&bytes[..len]).unwrap()),
                (
                    28,
                    ProtoEvent::FileDrop {
                        serial: 3,
                        offer_id: u64::MAX
                    }
                ) | (
                    29,
                    ProtoEvent::FileReturn {
                        serial: 3,
                        offer_id: u64::MAX
                    }
                )
            ));
            for n in [len - 1, len + 1] {
                assert!(decode_fixed_event(&bytes[..n]).is_err());
            }
            bytes[1] = 0;
            assert!(decode_fixed_event(&bytes[..len]).is_err());
            bytes[1] = FILE_DRAG_VERSION;
            bytes[6..14].fill(0);
            assert!(decode_fixed_event(&bytes[..len]).is_err());
            bytes[13] = 1;
            bytes[5] = 0;
            assert!(decode_fixed_event(&bytes[..len]).is_err());
        }
    }
}

#[cfg(test)]
mod grid_group_tests {
    use super::*;

    fn fixed(event: ProtoEvent) -> Vec<u8> {
        let (buf, len): ([u8; MAX_EVENT_SIZE], usize) = event.into();
        buf[..len].to_vec()
    }

    fn sample_exit_edges() -> Vec<u8> {
        fixed(ProtoEvent::ExitEdges {
            serial: 47,
            rev: 3,
            report_mask: 0b1010,
            host_side: Some(Position::Left),
        })
    }

    fn sample_edge_exit() -> Vec<u8> {
        fixed(ProtoEvent::EdgeExit {
            serial: 47,
            side: Position::Bottom,
            fraction: Some(0.25),
        })
    }

    fn sample_frames() -> [Vec<u8>; 3] {
        [
            sample_exit_edges(),
            fixed(ProtoEvent::ExitEdgesAck { serial: 47, rev: 3 }),
            sample_edge_exit(),
        ]
    }

    fn entry(seed: u8, x: i16, y: i16, os: GroupOs, name: &str) -> GroupLayoutEntry {
        GroupLayoutEntry {
            fp: [seed; 32],
            x,
            y,
            os,
            name: name.into(),
        }
    }

    fn sample_part(entries: Vec<GroupLayoutEntry>) -> ProtoEvent {
        ProtoEvent::GroupLayout(GroupLayoutPart {
            epoch: 7,
            seq: 9,
            part: 0,
            parts: 1,
            host_fp: [0xAB; 32],
            entries,
        })
    }

    fn control(id: u64, op: GroupOp) -> ProtoEvent {
        ProtoEvent::GroupControl(GroupControl { id, op })
    }

    fn all_ops() -> Vec<(GroupOp, usize)> {
        vec![
            (GroupOp::Identify { secs: 4 }, 12),
            (GroupOp::LayoutAck { epoch: 5, seq: 6 }, 19),
            (GroupOp::TakeoverRequest, 11),
            (GroupOp::TakeoverGrant { epoch: 8 }, 15),
            (GroupOp::TakeoverGrantAck, 11),
            (
                GroupOp::TakeoverDeny {
                    reason: TakeoverDenyReason::Busy,
                },
                12,
            ),
            (
                GroupOp::OwnerTransfer {
                    new_fp: [0x5A; 32],
                    name: "sample-host".into(),
                },
                44 + "sample-host".len(),
            ),
            (GroupOp::OwnerTransferAck, 11),
            (GroupOp::Dismiss { round: 12 }, 15),
            (GroupOp::DismissAck, 11),
        ]
    }

    fn is_group_frame_error<T: std::fmt::Debug>(result: Result<T, ProtocolError>) -> bool {
        matches!(result, Err(ProtocolError::InvalidGroupFrame(_)))
    }

    // ---- T003：标签、能力位与三个定长事件 ----

    #[test]
    fn grid_tags_append_after_file_preview_without_moving_legacy_tags() {
        assert_eq!(EventType::HandoverEnter as u8, 20);
        assert_eq!(EventType::FilePreview as u8, 31);
        assert_eq!(EventType::ExitEdges as u8, 32);
        assert_eq!(EventType::ExitEdgesAck as u8, 33);
        assert_eq!(EventType::EdgeExit as u8, 34);
        assert_eq!(EventType::GroupLayout as u8, 35);
        assert_eq!(EventType::GroupControl as u8, 36);
        assert_eq!(EventType::ClipboardTextOffer as u8, 37);
        assert_eq!(EventType::InputFrame as u8, 38);
        assert_eq!(EventType::InputAck as u8, 39);
        assert_eq!(EventType::InputLeave as u8, 40);
        assert_eq!(EventType::UpdateOrder as u8, 41);
        assert_eq!(EventType::UpdateReport as u8, 42);
        assert_eq!(EventType::ClipboardImageOffer as u8, 43);
    }

    #[test]
    fn file_drag_capabilities_follow_the_platform() {
        let drag = CAP_FILE_DRAG_V1 | CAP_DRAG_PREVIEW_V1;
        let base = capabilities_for(false);
        assert_eq!(base & drag, 0);
        assert_eq!(capabilities_for(true), base | drag);
        // macOS and Windows advertise file drag; Linux does not.
        for (target, expected) in [("macos", true), ("windows", true), ("linux", false)] {
            let supported = matches!(target, "macos" | "windows");
            assert_eq!(
                capabilities_for(supported) & drag == drag,
                expected,
                "{target}"
            );
        }
        assert_eq!(
            PROTOCOL_CAPABILITIES,
            capabilities_for(cfg!(any(target_os = "macos", windows)))
        );
    }

    #[test]
    fn hello_with_file_drag_bits_keeps_the_legacy_prefix() {
        let (mut buf, _): ([u8; MAX_EVENT_SIZE], usize) = ProtoEvent::hello(*b"abcd1234").into();
        buf[17..21].copy_from_slice(&capabilities_for(true).to_be_bytes());
        // A legacy decoder reads only the 17-byte prefix, which is unchanged.
        assert!(matches!(
            decode_fixed_event(&buf[..17]),
            Ok(ProtoEvent::Hello {
                capabilities: 0,
                ..
            })
        ));
        match decode_fixed_event(&buf[..21]).expect("decode") {
            ProtoEvent::Hello { capabilities, .. } => {
                assert_eq!(capabilities, capabilities_for(true));
            }
            other => panic!("expected Hello, got {other}"),
        }
    }

    #[test]
    fn newer_capabilities_do_not_overlap_existing_bits() {
        assert_eq!(CAP_GRID_V1, 1 << 4);
        assert_eq!(CAP_GROUP_V1, 1 << 5);
        assert_eq!(CAP_WALLPAPER_V1, 1 << 6);
        assert_eq!(CAP_LARGE_TEXT_V1, 1 << 7);
        assert_eq!(CAP_RELIABLE_INPUT_V1, 1 << 8);
        assert_eq!(CAP_UPDATE_V1, 1 << 9);
        let existing = [
            CAP_ATOMIC_HANDOVER,
            CAP_TRANSACTIONAL_HANDOVER,
            CAP_FILE_DRAG_V1,
            CAP_DRAG_PREVIEW_V1,
        ];
        for cap in [
            CAP_GRID_V1,
            CAP_GROUP_V1,
            CAP_WALLPAPER_V1,
            CAP_LARGE_TEXT_V1,
            CAP_RELIABLE_INPUT_V1,
            CAP_UPDATE_V1,
        ] {
            assert!(existing.iter().all(|old| old & cap == 0));
            // Advertised on every platform.
            assert_eq!(capabilities_for(false) & cap, cap);
            assert_eq!(PROTOCOL_CAPABILITIES & cap, cap);
        }
        assert_eq!(CAP_GRID_V1 & CAP_GROUP_V1, 0);
    }

    #[test]
    fn exit_edges_round_trips_with_and_without_host_side() {
        for (report_mask, host_side) in [
            (0b1010, Some(Position::Left)),
            (0b0000, Some(Position::Bottom)),
            (0b1111, None),
            (0b0000, None),
        ] {
            let bytes = fixed(ProtoEvent::ExitEdges {
                serial: u32::MAX,
                rev: 0,
                report_mask,
                host_side,
            });
            assert_eq!(bytes.len(), 12);
            assert_eq!(&bytes[..2], &[32, GRID_VERSION]);
            assert_eq!(bytes[11], host_side.map_or(0xFF, u8::from));
            let ProtoEvent::ExitEdges {
                serial,
                rev,
                report_mask: mask,
                host_side: side,
            } = decode_fixed_event(&bytes).expect("decode")
            else {
                panic!("expected ExitEdges");
            };
            assert_eq!((serial, rev, mask), (u32::MAX, 0, report_mask));
            assert_eq!(side.map(u8::from), host_side.map(u8::from));
        }
    }

    #[test]
    fn exit_edges_ack_round_trips() {
        let bytes = fixed(ProtoEvent::ExitEdgesAck {
            serial: 9,
            rev: 0xDEAD_BEEF,
        });
        assert_eq!(bytes.len(), 10);
        assert_eq!(&bytes[..2], &[33, GRID_VERSION]);
        assert!(matches!(
            decode_fixed_event(&bytes).expect("decode"),
            ProtoEvent::ExitEdgesAck {
                serial: 9,
                rev: 0xDEAD_BEEF
            }
        ));
    }

    #[test]
    fn edge_exit_round_trips_with_and_without_fraction() {
        for fraction in [Some(0.0), Some(0.625), Some(1.0), None] {
            let bytes = fixed(ProtoEvent::EdgeExit {
                serial: 5,
                side: Position::Top,
                fraction,
            });
            assert_eq!(bytes.len(), 12);
            assert_eq!(&bytes[..2], &[34, GRID_VERSION]);
            if fraction.is_none() {
                assert_eq!(&bytes[7..12], &[0; 5]);
            }
            assert!(matches!(
                decode_fixed_event(&bytes).expect("decode"),
                ProtoEvent::EdgeExit {
                    serial: 5,
                    side: Position::Top,
                    fraction: decoded,
                } if decoded == fraction
            ));
        }
    }

    #[test]
    fn grid_fixed_events_reject_wrong_length() {
        for bytes in sample_frames() {
            let mut overlong = bytes.clone();
            overlong.push(0);
            for frame in [&bytes[..bytes.len() - 1], &overlong[..], &bytes[..1]] {
                assert!(matches!(
                    decode_fixed_event(frame),
                    Err(ProtocolError::InvalidEventLength { actual, .. }) if actual == frame.len()
                ));
            }
        }
    }

    #[test]
    fn grid_fixed_events_reject_unknown_version() {
        for bytes in sample_frames() {
            for version in [0, 2, 0xFF] {
                let mut invalid = bytes.clone();
                invalid[1] = version;
                assert!(matches!(
                    decode_fixed_event(&invalid),
                    Err(ProtocolError::InvalidGrid(v)) if v == version
                ));
            }
        }
    }

    #[test]
    fn grid_fixed_events_reject_zero_serial() {
        for bytes in sample_frames() {
            let mut invalid = bytes.clone();
            invalid[2..6].copy_from_slice(&0u32.to_be_bytes());
            assert!(matches!(
                decode_fixed_event(&invalid),
                Err(ProtocolError::InvalidHandoverSerial)
            ));
        }
    }

    #[test]
    fn exit_edges_rejects_mask_high_bits() {
        for mask in [0x10, 0x80, 0xFF] {
            let mut invalid = sample_exit_edges();
            invalid[10] = mask;
            invalid[11] = 0xFF;
            assert!(is_group_frame_error(decode_fixed_event(&invalid)));
        }
    }

    #[test]
    fn exit_edges_rejects_host_side_in_mask_or_out_of_range() {
        for side in 0u8..4 {
            let mut invalid = sample_exit_edges();
            invalid[10] = 1 << side;
            invalid[11] = side;
            assert!(is_group_frame_error(decode_fixed_event(&invalid)));
        }
        for side in [4, 0x7F, 0xFE] {
            let mut invalid = sample_exit_edges();
            invalid[10] = 0;
            invalid[11] = side;
            assert!(is_group_frame_error(decode_fixed_event(&invalid)));
        }
    }

    #[test]
    fn edge_exit_rejects_side_and_present_out_of_range() {
        for side in [4, 0xFF] {
            let mut invalid = sample_edge_exit();
            invalid[6] = side;
            assert!(is_group_frame_error(decode_fixed_event(&invalid)));
        }
        for present in [2, 0xFF] {
            let mut invalid = sample_edge_exit();
            invalid[7] = present;
            assert!(is_group_frame_error(decode_fixed_event(&invalid)));
        }
    }

    #[test]
    fn edge_exit_rejects_invalid_fraction() {
        for fraction in [f32::NAN, f32::INFINITY, -0.01, 1.01] {
            let mut invalid = sample_edge_exit();
            invalid[8..12].copy_from_slice(&fraction.to_be_bytes());
            assert!(matches!(
                decode_fixed_event(&invalid),
                Err(ProtocolError::InvalidCrossFraction(decoded))
                    if decoded.to_bits() == fraction.to_bits()
            ));
        }
    }

    #[test]
    fn edge_exit_ignores_fraction_bytes_when_absent() {
        for garbage in [f32::NAN, -5.0, 0.5] {
            let mut frame = sample_edge_exit();
            frame[7] = 0;
            frame[8..12].copy_from_slice(&garbage.to_be_bytes());
            assert!(matches!(
                decode_fixed_event(&frame).expect("decode"),
                ProtoEvent::EdgeExit { fraction: None, .. }
            ));
        }
    }

    #[test]
    fn grid_and_group_frames_do_not_interfere_with_legacy_events() {
        // 旧事件的长度与解码不变
        let enter = fixed(ProtoEvent::HandoverEnter {
            serial: 47,
            pos: Position::Right,
            cross_fraction: Some(0.5),
        });
        assert_eq!(enter.len(), 11);
        assert!(matches!(
            decode_fixed_event(&enter),
            Ok(ProtoEvent::HandoverEnter { serial: 47, .. })
        ));
        // 定长路径不解变长帧，变长解码器不解别的事件
        let layout = encode_group_layout(&sample_part(vec![entry(
            1,
            0,
            0,
            GroupOs::Macos,
            "sample-a",
        )]))
        .expect("encode");
        let ctrl = encode_group_control(&control(1, GroupOp::DismissAck)).expect("encode");
        for frame in [&layout, &ctrl] {
            assert!(matches!(
                decode_fixed_event(frame),
                Err(ProtocolError::InvalidEventLength { .. })
            ));
            let mut padded = [0u8; MAX_EVENT_SIZE];
            padded[0] = frame[0];
            assert!(matches!(
                ProtoEvent::try_from(padded),
                Err(ProtocolError::BufferTooSmall)
            ));
        }
        for frame in [&enter, &sample_exit_edges(), &ctrl] {
            assert!(is_group_frame_error(decode_group_layout(frame)));
        }
        for frame in [&enter, &sample_exit_edges(), &layout] {
            assert!(is_group_frame_error(decode_group_control(frame)));
        }
        assert!(decode_display_layout_event(&layout).is_err());
        assert!(decode_clipboard_event(&ctrl).is_err());
    }

    #[test]
    #[should_panic(expected = "encode_group_layout")]
    fn fixed_encoder_panics_on_group_layout() {
        let _ = fixed(sample_part(vec![entry(1, 0, 0, GroupOs::Unknown, "")]));
    }

    #[test]
    #[should_panic(expected = "encode_group_control")]
    fn fixed_encoder_panics_on_group_control() {
        let _ = fixed(control(1, GroupOp::TakeoverRequest));
    }

    #[test]
    fn grid_events_display() {
        let text = format!(
            "{} {} {}",
            ProtoEvent::ExitEdges {
                serial: 1,
                rev: 2,
                report_mask: 2,
                host_side: None,
            },
            sample_part(vec![entry(1, 0, 0, GroupOs::Linux, "sample-a")]),
            control(3, GroupOp::Identify { secs: 4 })
        );
        assert!(text.contains("ExitEdges(1"));
        assert!(text.contains("GroupLayout(epoch=7"));
        assert!(text.contains("Identify(secs=4)"));
    }

    // ---- T004：排列分片（35） ----

    #[test]
    fn group_layout_round_trips() {
        let entries = vec![
            entry(1, 0, 0, GroupOs::Macos, "sample-host"),
            entry(2, -1, 0, GroupOs::Windows, "示例电脑"),
            entry(3, i16::MIN, i16::MAX, GroupOs::Linux, ""),
            entry(4, 5, -7, GroupOs::Unknown, &"n".repeat(GROUP_NAME_MAX)),
        ];
        let event = sample_part(entries.clone());
        let bytes = encode_group_layout(&event).expect("encode");
        assert_eq!(&bytes[..2], &[35, GRID_VERSION]);
        let expected_len = 47 + entries.iter().map(|e| 38 + e.name.len()).sum::<usize>();
        assert_eq!(bytes.len(), expected_len);
        let ProtoEvent::GroupLayout(decoded) = decode_group_layout(&bytes).expect("decode") else {
            panic!("expected GroupLayout");
        };
        let ProtoEvent::GroupLayout(original) = event else {
            unreachable!()
        };
        assert_eq!(decoded, original);
    }

    #[test]
    fn group_layout_max_frame_is_1057_bytes() {
        assert_eq!(GROUP_LAYOUT_MAX_SIZE, 1057);
        let entries = (0..GROUP_LAYOUT_MAX_ENTRIES as u8)
            .map(|i| {
                entry(
                    i,
                    i16::from(i),
                    0,
                    GroupOs::Macos,
                    &"x".repeat(GROUP_NAME_MAX),
                )
            })
            .collect();
        let bytes = encode_group_layout(&sample_part(entries)).expect("encode");
        assert_eq!(bytes.len(), GROUP_LAYOUT_MAX_SIZE);
        assert!(decode_group_layout(&bytes).is_ok());
        let mut overlong = bytes;
        overlong.push(0);
        assert!(is_group_frame_error(decode_group_layout(&overlong)));
    }

    #[test]
    fn split_group_layout_chunks_and_reassembles() {
        assert!(split_group_layout(1, 2, [0; 32], Vec::new()).is_empty());
        for (total, expected_parts) in [(1usize, 1u16), (10, 1), (11, 2), (20, 2), (25, 3)] {
            let entries: Vec<_> = (0..total)
                .map(|i| entry(i as u8, i as i16, 0, GroupOs::Windows, "sample-x"))
                .collect();
            let parts = split_group_layout(3, 4, [9; 32], entries.clone());
            assert_eq!(parts.len(), usize::from(expected_parts));
            let mut reassembled = Vec::new();
            for (index, event) in parts.iter().enumerate() {
                let bytes = encode_group_layout(event).expect("encode");
                assert!(bytes.len() <= GROUP_LAYOUT_MAX_SIZE);
                let ProtoEvent::GroupLayout(part) = decode_group_layout(&bytes).expect("decode")
                else {
                    panic!("expected GroupLayout");
                };
                assert_eq!((part.epoch, part.seq, part.host_fp), (3, 4, [9; 32]));
                assert_eq!(usize::from(part.part), index);
                assert_eq!(part.parts, expected_parts);
                assert!((1..=GROUP_LAYOUT_MAX_ENTRIES).contains(&part.entries.len()));
                reassembled.extend(part.entries);
            }
            assert_eq!(reassembled, entries);
        }
    }

    #[test]
    fn group_layout_rejects_truncation_and_trailing_bytes() {
        let bytes = encode_group_layout(&sample_part(vec![
            entry(1, 0, 0, GroupOs::Macos, "sample-a"),
            entry(2, 1, 0, GroupOs::Linux, "sample-b"),
        ]))
        .expect("encode");
        for len in 0..bytes.len() {
            assert!(
                is_group_frame_error(decode_group_layout(&bytes[..len])),
                "length {len}"
            );
        }
        let mut extra = bytes;
        extra.push(0);
        assert!(is_group_frame_error(decode_group_layout(&extra)));
    }

    #[test]
    fn group_layout_rejects_unknown_version() {
        let mut bytes =
            encode_group_layout(&sample_part(vec![entry(1, 0, 0, GroupOs::Macos, "a")]))
                .expect("encode");
        for version in [0, 2] {
            bytes[1] = version;
            assert!(matches!(
                decode_group_layout(&bytes),
                Err(ProtocolError::InvalidGrid(v)) if v == version
            ));
            // 未来版本即使长度不同也报版本错误
            assert!(matches!(
                decode_group_layout(&bytes[..2]),
                Err(ProtocolError::InvalidGrid(v)) if v == version
            ));
        }
    }

    #[test]
    fn group_layout_rejects_bad_part_numbers() {
        let bytes = encode_group_layout(&sample_part(vec![entry(1, 0, 0, GroupOs::Macos, "a")]))
            .expect("encode");
        for (part, parts) in [(0u16, 0u16), (1, 1), (5, 3), (u16::MAX, u16::MAX)] {
            let mut invalid = bytes.clone();
            invalid[10..12].copy_from_slice(&part.to_be_bytes());
            invalid[12..14].copy_from_slice(&parts.to_be_bytes());
            assert!(is_group_frame_error(decode_group_layout(&invalid)));
        }
    }

    #[test]
    fn group_layout_rejects_bad_entry_count() {
        let bytes = encode_group_layout(&sample_part(vec![entry(1, 0, 0, GroupOs::Macos, "a")]))
            .expect("encode");
        // count = 0：帧头后不再有条目
        let mut empty = bytes[..47].to_vec();
        empty[46] = 0;
        assert!(is_group_frame_error(decode_group_layout(&empty)));
        // count = 11：即使后面字节足够也拒绝
        let eleven: Vec<_> = (0..11)
            .map(|i| entry(i, i16::from(i), 0, GroupOs::Macos, "a"))
            .collect();
        let mut over = bytes[..47].to_vec();
        over[46] = 11;
        for e in &eleven {
            over.extend_from_slice(&e.fp);
            over.extend_from_slice(&e.x.to_be_bytes());
            over.extend_from_slice(&e.y.to_be_bytes());
            over.push(1);
            over.push(1);
            over.push(b'a');
        }
        assert!(over.len() <= GROUP_LAYOUT_MAX_SIZE);
        assert!(is_group_frame_error(decode_group_layout(&over)));
    }

    #[test]
    fn group_layout_rejects_bad_os_and_names() {
        let bytes = encode_group_layout(&sample_part(vec![entry(1, 0, 0, GroupOs::Macos, "abc")]))
            .expect("encode");
        // 条目从 47 起：fp 32、x 2、y 2，os 在 83，name_len 在 84，名称从 85 起
        for os in [4, 0xFF] {
            let mut invalid = bytes.clone();
            invalid[83] = os;
            assert!(is_group_frame_error(decode_group_layout(&invalid)));
        }
        let mut long_name = bytes[..84].to_vec();
        long_name.push(64);
        long_name.extend_from_slice(&[b'n'; 64]);
        assert!(is_group_frame_error(decode_group_layout(&long_name)));
        let mut bad_utf8 = bytes.clone();
        bad_utf8[85] = 0xFF;
        assert!(is_group_frame_error(decode_group_layout(&bad_utf8)));
    }

    #[test]
    fn group_layout_encoder_rejects_what_the_decoder_would_reject() {
        let ok = entry(1, 0, 0, GroupOs::Macos, "a");
        let mut cases = vec![
            sample_part(Vec::new()),
            sample_part(vec![ok.clone(); 11]),
            sample_part(vec![entry(1, 0, 0, GroupOs::Macos, &"n".repeat(64))]),
        ];
        for (part, parts) in [(0, 0), (2, 2)] {
            cases.push(ProtoEvent::GroupLayout(GroupLayoutPart {
                epoch: 1,
                seq: 1,
                part,
                parts,
                host_fp: [0; 32],
                entries: vec![ok.clone()],
            }));
        }
        for event in &cases {
            assert!(is_group_frame_error(encode_group_layout(event)));
        }
    }

    // ---- T004：编组通知（36） ----

    #[test]
    fn group_control_round_trips_every_op_with_expected_length() {
        for (index, (op, frame_len)) in all_ops().into_iter().enumerate() {
            let id = if matches!(op, GroupOp::LayoutAck { .. }) {
                0
            } else {
                u64::MAX - index as u64
            };
            let event = control(id, op.clone());
            let bytes = encode_group_control(&event).expect("encode");
            assert_eq!(bytes.len(), frame_len, "{op}");
            assert_eq!(&bytes[..3], &[36, GRID_VERSION, index as u8 + 1]);
            let ProtoEvent::GroupControl(decoded) = decode_group_control(&bytes).expect("decode")
            else {
                panic!("expected GroupControl");
            };
            assert_eq!(decoded, GroupControl { id, op });
        }
    }

    #[test]
    fn layout_ack_id_is_written_as_zero_and_any_id_is_accepted() {
        let bytes = encode_group_control(&control(0x1234, GroupOp::LayoutAck { epoch: 1, seq: 2 }))
            .expect("encode");
        assert_eq!(&bytes[3..11], &[0; 8]);
        for (op, _) in all_ops() {
            let mut bytes = encode_group_control(&control(0, op)).expect("encode");
            bytes[3..11].copy_from_slice(&u64::MAX.to_be_bytes());
            assert!(matches!(
                decode_group_control(&bytes),
                Ok(ProtoEvent::GroupControl(GroupControl { id: u64::MAX, .. }))
            ));
        }
    }

    #[test]
    fn owner_transfer_name_length_bounds() {
        for name in [String::new(), "n".repeat(GROUP_NAME_MAX)] {
            let op = GroupOp::OwnerTransfer {
                new_fp: [1; 32],
                name: name.clone(),
            };
            let bytes = encode_group_control(&control(5, op.clone())).expect("encode");
            assert_eq!(bytes.len(), 44 + name.len());
            assert!(matches!(
                decode_group_control(&bytes),
                Ok(ProtoEvent::GroupControl(GroupControl { id: 5, op: decoded })) if decoded == op
            ));
        }
        let mut long = encode_group_control(&control(
            5,
            GroupOp::OwnerTransfer {
                new_fp: [1; 32],
                name: String::new(),
            },
        ))
        .expect("encode");
        long[43] = 64;
        long.extend_from_slice(&[b'n'; 64]);
        assert!(is_group_frame_error(decode_group_control(&long)));
        let mut bad_utf8 = encode_group_control(&control(
            5,
            GroupOp::OwnerTransfer {
                new_fp: [1; 32],
                name: "ab".into(),
            },
        ))
        .expect("encode");
        bad_utf8[44] = 0xC3;
        bad_utf8[45] = 0x28;
        assert!(is_group_frame_error(decode_group_control(&bad_utf8)));
    }

    #[test]
    fn group_control_rejects_truncation_and_trailing_bytes_for_every_op() {
        for (op, _) in all_ops() {
            let bytes = encode_group_control(&control(1, op.clone())).expect("encode");
            for len in 0..bytes.len() {
                assert!(
                    is_group_frame_error(decode_group_control(&bytes[..len])),
                    "{op} length {len}"
                );
            }
            let mut extra = bytes;
            extra.push(0);
            assert!(is_group_frame_error(decode_group_control(&extra)), "{op}");
        }
    }

    #[test]
    fn group_control_rejects_unknown_version_and_op() {
        let bytes = encode_group_control(&control(1, GroupOp::DismissAck)).expect("encode");
        for version in [0, 2, 0xFF] {
            let mut invalid = bytes.clone();
            invalid[1] = version;
            assert!(matches!(
                decode_group_control(&invalid),
                Err(ProtocolError::InvalidGrid(v)) if v == version
            ));
        }
        for op in [0, 11, 0xFF] {
            let mut invalid = bytes.clone();
            invalid[2] = op;
            assert!(is_group_frame_error(decode_group_control(&invalid)));
        }
    }

    #[test]
    fn group_control_rejects_identify_secs_and_deny_reason_out_of_range() {
        let identify =
            encode_group_control(&control(1, GroupOp::Identify { secs: 4 })).expect("encode");
        for secs in [1u8, 30] {
            let mut ok = identify.clone();
            ok[11] = secs;
            assert!(decode_group_control(&ok).is_ok());
        }
        for secs in [0u8, 31, 0xFF] {
            let mut invalid = identify.clone();
            invalid[11] = secs;
            assert!(is_group_frame_error(decode_group_control(&invalid)));
            assert!(is_group_frame_error(encode_group_control(&control(
                1,
                GroupOp::Identify { secs }
            ))));
        }
        let deny = encode_group_control(&control(
            1,
            GroupOp::TakeoverDeny {
                reason: TakeoverDenyReason::Other,
            },
        ))
        .expect("encode");
        for reason in 0u8..=3 {
            let mut ok = deny.clone();
            ok[11] = reason;
            assert!(decode_group_control(&ok).is_ok());
        }
        for reason in [4u8, 0xFF] {
            let mut invalid = deny.clone();
            invalid[11] = reason;
            assert!(is_group_frame_error(decode_group_control(&invalid)));
        }
        assert!(is_group_frame_error(encode_group_control(&control(
            1,
            GroupOp::OwnerTransfer {
                new_fp: [0; 32],
                name: "n".repeat(64),
            }
        ))));
    }
}

#[cfg(test)]
mod input_frame_tests {
    use super::*;

    fn all_items() -> Vec<InputEvent> {
        vec![
            InputEvent::Pointer(PointerEvent::Motion {
                time: 1,
                dx: -1.5,
                dy: 2.25,
            }),
            InputEvent::Pointer(PointerEvent::Button {
                time: 2,
                button: input_event::BTN_LEFT,
                state: 1,
            }),
            InputEvent::Pointer(PointerEvent::Axis {
                time: 3,
                axis: 1,
                value: -9.5,
                momentum: true,
            }),
            InputEvent::Pointer(PointerEvent::AxisDiscrete120 {
                axis: 0,
                value: -120,
            }),
            InputEvent::Keyboard(KeyboardEvent::Key {
                time: 4,
                key: 0xE05B,
                state: 1,
            }),
            InputEvent::Keyboard(KeyboardEvent::Modifiers {
                depressed: 1,
                latched: 2,
                locked: 3,
                group: 4,
            }),
        ]
    }

    fn frame(held_keys: Vec<u32>, items: Vec<InputEvent>) -> InputFrame {
        InputFrame {
            serial: 0x0102_0304,
            first_seq: 0x1122_3344_5566_7788,
            held_keys,
            items,
        }
    }

    fn encode(frame: &InputFrame) -> Result<Vec<u8>, ProtocolError> {
        encode_input_frame(&ProtoEvent::InputFrame(frame.clone()))
    }

    fn decode(bytes: &[u8]) -> InputFrame {
        match decode_input_frame(bytes).expect("decode") {
            ProtoEvent::InputFrame(frame) => frame,
            other => panic!("expected InputFrame, got {other}"),
        }
    }

    #[test]
    fn input_frame_has_a_stable_layout() {
        let key = InputEvent::Keyboard(KeyboardEvent::Key {
            time: 5,
            key: 30,
            state: 1,
        });
        let bytes = encode(&frame(vec![30], vec![key])).expect("encode");
        let mut expected = vec![38, 1, 1, 2, 3, 4];
        expected.extend([0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88]);
        expected.extend([1, 0, 1, 0, 0, 0, 30]);
        expected.extend([4, 0, 0, 0, 5, 0, 0, 0, 30, 1]);
        assert_eq!(bytes, expected);
    }

    #[test]
    fn input_frame_round_trips_every_item_and_an_empty_frame() {
        for (held, items) in [
            (vec![], vec![]),
            (vec![30, 42], vec![]),
            (vec![], all_items()),
            ((1..=32).collect(), [all_items(), all_items()].concat()),
        ] {
            let frame = frame(held, items);
            let bytes = encode(&frame).expect("encode");
            let len = InputFrame::empty_len(frame.held_keys.len())
                + frame
                    .items
                    .iter()
                    .map(|item| InputFrame::item_len(item).unwrap())
                    .sum::<usize>();
            assert_eq!(bytes.len(), len);
            assert!(decode(&bytes) == frame);
        }
    }

    #[test]
    fn input_frame_rejects_truncated_and_extra_bytes() {
        let mut bytes = encode(&frame(vec![30, 42], all_items())).expect("encode");
        for len in 0..bytes.len() {
            assert!(decode_input_frame(&bytes[..len]).is_err(), "{len}");
        }
        bytes.push(0);
        assert!(matches!(
            decode_input_frame(&bytes),
            Err(ProtocolError::InvalidInputFrame(_))
        ));
        // The fixed-size path refuses it instead of panicking.
        assert!(decode_fixed_event(&bytes).is_err());
        assert!(decode_fixed_event(&bytes[..MAX_EVENT_SIZE]).is_err());
    }

    #[test]
    fn input_frame_rejects_malformed_headers_and_items() {
        let good = encode(&frame(vec![], all_items())).expect("encode");
        let with = |at: usize, value: &[u8]| {
            let mut bytes = good.clone();
            bytes[at..at + value.len()].copy_from_slice(value);
            decode_input_frame(&bytes)
        };
        assert!(with(0, &[36]).is_err());
        assert!(matches!(
            with(1, &[2]),
            Err(ProtocolError::UnsupportedInputFrameVersion(2))
        ));
        assert!(matches!(
            with(2, &[0; 4]),
            Err(ProtocolError::InvalidHandoverSerial)
        ));
        assert!(with(6, &[0; 8]).is_err());
        assert!(with(6, &[0xFF; 8]).is_err());
        assert!(with(14, &[33]).is_err());
        assert!(with(15, &[0xFF; 2]).is_err());
        assert!(matches!(
            with(17, &[EventType::Ping as u8]),
            Err(ProtocolError::InvalidTransactionalInput(EventType::Ping))
        ));
        assert!(with(17, &[EventType::InputFrame as u8]).is_err());
        assert!(with(17, &[0xEE]).is_err());
    }

    #[test]
    fn input_frame_encoder_enforces_the_limits() {
        let motion = all_items()[0].clone();
        let fits = (MAX_INPUT_FRAME_SIZE - InputFrame::empty_len(0))
            / InputFrame::item_len(&motion).unwrap();
        let largest = encode(&frame(vec![], vec![motion.clone(); fits])).expect("encode");
        assert!(largest.len() <= MAX_INPUT_FRAME_SIZE);
        assert_eq!(decode(&largest).items.len(), fits);
        assert!(encode(&frame(vec![], vec![motion; fits + 1])).is_err());
        assert!(encode(&frame(vec![1; MAX_HELD_KEYS], vec![])).is_ok());
        assert!(encode(&frame(vec![1; MAX_HELD_KEYS + 1], vec![])).is_err());

        let clipboard = InputEvent::Clipboard(ClipboardEvent::Text("x".into()));
        assert_eq!(InputFrame::item_len(&clipboard), None);
        assert!(encode(&frame(vec![], vec![clipboard])).is_err());
        for (serial, first_seq) in [(0, 1), (1, 0)] {
            let frame = InputFrame {
                serial,
                first_seq,
                held_keys: vec![],
                items: vec![],
            };
            assert!(encode(&frame).is_err());
        }
        assert!(encode_input_frame(&ProtoEvent::Ping).is_err());
    }

    #[test]
    fn input_ack_and_leave_round_trip_with_exact_lengths() {
        for (event, tag, len) in [
            (
                ProtoEvent::InputAck {
                    serial: 7,
                    applied_seq: u64::MAX,
                },
                39,
                13,
            ),
            (
                ProtoEvent::InputLeave {
                    serial: 7,
                    mode: LEAVE_RELEASE_ONLY,
                    last_seq: 0,
                },
                40,
                17,
            ),
        ] {
            let text = event.to_string();
            let (bytes, n): ([u8; MAX_EVENT_SIZE], usize) = event.into();
            assert_eq!((bytes[0], n), (tag, len));
            assert_eq!(decode_fixed_event(&bytes[..n]).unwrap().to_string(), text);
            for wrong in (1..=MAX_EVENT_SIZE).filter(|wrong| *wrong != len) {
                assert!(decode_fixed_event(&bytes[..wrong]).is_err(), "{wrong}");
            }
            let mut zero_serial = bytes;
            zero_serial[1..5].fill(0);
            assert!(matches!(
                decode_fixed_event(&zero_serial[..n]),
                Err(ProtocolError::InvalidHandoverSerial)
            ));
        }
    }

    #[test]
    fn input_is_never_displayed() {
        let frame = InputFrame {
            serial: 9,
            first_seq: 5,
            held_keys: vec![30],
            items: all_items(),
        };
        let expected = "InputFrame(9, first=5, 6 items, 1 held)";
        assert_eq!(frame.to_string(), expected);
        assert_eq!(format!("{frame:?}"), expected);
        let event = ProtoEvent::InputFrame(frame);
        assert_eq!(event.to_string(), expected);
        assert_eq!(format!("{event:?}"), format!("InputFrame({expected})"));
    }
}
