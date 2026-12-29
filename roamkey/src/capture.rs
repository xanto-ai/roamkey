use std::{
    cell::{Cell, RefCell},
    collections::{BTreeSet, HashMap, HashSet, VecDeque},
    future::Future,
    net::SocketAddr,
    rc::Rc,
    time::{Duration, Instant},
};

use futures::StreamExt;
use input_capture::{
    CaptureError, CaptureEvent, CaptureHandle, HostInputState, InputCapture, InputCaptureError,
    Position,
};
use input_event::{Event, KeyboardEvent, PointerEvent, scancode};
use local_channel::mpsc::{Receiver, Sender, channel};
use roamkey_ipc::CrossingModifier;
use roamkey_proto::{
    CAP_ATOMIC_HANDOVER, CAP_GRID_V1, CAP_RELIABLE_INPUT_V1, CAP_TRANSACTIONAL_HANDOVER,
    HandoverWarpStatus, HostInputState as ProtoHostInputState, LEAVE_HANDOVER, LEAVE_RELEASE_ONLY,
    ProtoEvent,
};
use tokio::sync::oneshot;
use tokio::task::{JoinHandle, spawn_local};
use tokio_util::sync::CancellationToken;

use crate::connect::{ConnectionSession, RoamKeyConnection, RoamKeyConnectionEvent};
use crate::reliable_input::{GIVE_UP_AFTER, Push, RECONNECT_GRACE, SendQueue};
use crate::route::{
    ExitContext, ExitDecision, ExitSpec, HOP_COOLDOWN, HeldButtons, HopCtx, HopTimeout, RouteTable,
    decide_exit, exit_spec, hop_timeout, stranded,
};

pub(crate) struct Capture {
    cancellation_token: CancellationToken,
    request_tx: Sender<CaptureRequest>,
    task: JoinHandle<()>,
    event_rx: Receiver<ICaptureEvent>,
}

#[cfg(any(target_os = "macos", windows))]
pub(crate) enum DropTarget {
    Local(f64, f64),
    Peer(CaptureHandle, ConnectionSession, u32),
}

pub(crate) enum ICaptureEvent {
    /// A capture barrier was entered. `handover` is true when a Default
    /// capture shares the edge, so the EnterOnly return will be followed by
    /// this device's own Enter + CursorPos rather than ending at a local
    /// release.
    CaptureBegin {
        handle: CaptureHandle,
        handover: bool,
        /// Where the barrier was hit, normalized over the whole local
        /// desktop (as in `CaptureEvent::Begin`). A controlled computer
        /// turns it into the fraction of its return `EdgeExit`.
        normalized_cursor: Option<(f32, f32)>,
        #[cfg(any(target_os = "macos", windows))]
        returning_files: Option<input_capture::file_drag::Selection>,
    },
    /// A report-only barrier (`CaptureType::ExitReport`) of this
    /// controlled computer was hit: the cursor reached `side`, behind which
    /// the host placed another controlled computer. With a backend that
    /// cannot report only, the barrier grabbed and was handed straight back.
    EdgeReport {
        handle: CaptureHandle,
        side: roamkey_ipc::Position,
        normalized_cursor: Option<(f32, f32)>,
    },
    /// A `GroupLayout` or `GroupControl` received on the outbound session of
    /// `handle`, forwarded as is whoever is being controlled; Service
    /// filters it (S07).
    Group {
        handle: CaptureHandle,
        msg: ProtoEvent,
    },
    #[cfg(any(target_os = "macos", windows))]
    FileDrop {
        files: input_capture::file_drag::Files,
        target: DropTarget,
    },
    /// Files were dropped on the client `handle`, whose peer does not
    /// support file transfer. Service tells the user (E04).
    #[cfg(any(target_os = "macos", windows))]
    FileDragUnsupported(CaptureHandle),
    /// capture disabled
    CaptureDisabled,
    /// capture disabled
    CaptureEnabled,
    /// A (new) client was entered.
    /// In contrast to [`ICaptureEvent::CaptureBegin`] this
    /// event is only triggered when the capture was
    /// explicitly released in the meantime by
    /// either the remote client leaving its device region,
    /// a new device entering the screen or the release bind.
    ClientEntered(u64),
    /// The connection to the computer being controlled broke, and the control
    /// goes on over a new one (L7-09).
    ControlResumed(CaptureHandle),
    /// A control is over and `count` key presses meant for `handle` were not
    /// confirmed (L7-08). At most once per control, never with 0.
    InputUndelivered { handle: CaptureHandle, count: u64 },
    /// The connect-side received the peer's `Hello` echo and
    /// updated `client_manager.peer_commit` for `handle`. Forwarded
    /// upward so Service can broadcast `FrontendEvent::State` and
    /// the GUI's per-row version-status indicator picks up the new
    /// value. The listen-side path independently emits
    /// [`crate::emulation::EmulationEvent::PeerHello`], but it
    /// races with `active_addr` population — when an incoming
    /// `Hello` arrives before our outbound dial completes, the
    /// listen path's `get_client(addr)` returns `None` and the
    /// commit silently goes unsurfaced. The connect-side path
    /// fires later but reliably, so it carries the broadcast as a
    /// belt-and-suspenders fallback.
    PeerCommitUpdated(CaptureHandle),
    /// Capability bits of the `Hello` received on the outbound session of
    /// `handle`; sent before the matching [`Self::PeerCommitUpdated`].
    PeerCaps {
        handle: CaptureHandle,
        capabilities: u32,
    },
    /// An outgoing client sent a clipboard frame back over our
    /// connection (the reverse direction of clipboard sync). Service
    /// applies it only when that client's `clipboard_receive` is set.
    ClientClipboard {
        handle: CaptureHandle,
        addr: SocketAddr,
        from_fingerprint: String,
        content: roamkey_proto::ClipboardPayload,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CaptureType {
    /// a normal input capture
    Default,
    /// A capture only interested in [`CaptureEvent::Begin`] events.
    /// The capture is released immediately, if there is no
    /// Default capture at the same position.
    EnterOnly,
    /// A controlled computer's edge towards another controlled computer:
    /// never takes ownership, only reports the hit
    /// ([`ICaptureEvent::EdgeReport`]). Backends without report-only
    /// support grab and are released at once after reporting.
    ExitReport,
}

/// Per-peer crossing settings. Kept by peer rather than by barrier: a
/// computer entered through another one has no barrier of its own on the
/// host (data-model 3.2, precondition 5).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PeerSettings {
    pub(crate) command_as_ctrl: bool,
    pub(crate) crossing_modifier: Option<CrossingModifier>,
}

/// Id the capture task gives a barrier in `InputCapture`. Distinct from the
/// peer's handle so a peer's old barrier (waiting for the current grab to
/// end) and its new one can coexist (contracts 9.2).
type BarrierId = CaptureHandle;

#[derive(Debug)]
enum CaptureRequest {
    /// release because the remote peer is taking over (they sent
    /// Enter+CursorPos). Skips the host-side warp so the peer's
    /// proportional CursorPos warp doesn't get clobbered by a
    /// racing local warp computed from stale virtual_cursor state.
    ReleaseForHandover(oneshot::Sender<bool>),
    /// add a capture client
    Create(
        CaptureHandle,
        Position,
        CaptureType,
        bool,
        Option<CrossingModifier>,
    ),
    /// Tear down the barriers of a capture client without releasing an
    /// ongoing capture; the barrier currently grabbing is torn down once the
    /// capture ends.
    Destroy(CaptureHandle),
    /// The user disabled or removed a peer: release if it is being
    /// controlled.
    PeerRemoved(CaptureHandle),
    /// A new route table (data-model E08); bumps the `ExitEdges` revision.
    SetRoutes(RouteTable),
    /// Command-to-Control alias and crossing modifier of one peer.
    SetPeerSettings(CaptureHandle, PeerSettings),
    /// reenable input capture
    Reenable,
    /// set release bind
    SetReleaseBind(Vec<scancode::Linux>),
    /// set the auto-release pixel threshold (macOS only). 0 disables.
    SetReleaseThreshold(u32),
    /// Update the Command-to-Control alias stored for an outgoing
    /// capture. A capture already in progress keeps its mapping until
    /// the next Begin so a configuration change cannot split a chord.
    SetCommandAsCtrl(CaptureHandle, bool),
    /// Update the optional modifier gate for a client's next crossing.
    SetCrossingModifier(CaptureHandle, Option<CrossingModifier>),
}

impl Capture {
    pub(crate) fn new(
        backend: Option<input_capture::Backend>,
        conn: RoamKeyConnection,
        release_bind: Vec<scancode::Linux>,
        release_threshold_px: u32,
    ) -> Self {
        let (request_tx, request_rx) = channel();
        let (event_tx, event_rx) = channel();
        let cancellation_token = CancellationToken::new();
        let capture_task = CaptureTask {
            active_client: None,
            active_session: None,
            backend,
            cancellation_token: cancellation_token.clone(),
            captures: Default::default(),
            conn,
            event_tx,
            host_input_state: HostInputState::Unlocked,
            host_input_generation: 0,
            lock_recovery_clients: Default::default(),
            request_rx,
            release_bind: Rc::new(RefCell::new(release_bind)),
            release_threshold_px: Rc::new(RefCell::new(release_threshold_px)),
            state: Default::default(),
            command_ctrl_mapper: Default::default(),
            pending_input: Default::default(),
            pending_handover: None,
            #[cfg(any(target_os = "macos", windows))]
            pending_drop: None,
            #[cfg(any(target_os = "macos", windows))]
            settled_returns: Default::default(),
            pending_cross: None,
            pending_leaves: Default::default(),
            active_handover_serial: None,
            modeling_disabled_for: None,
            next_handover_serial: 0,
            peer_capabilities: Default::default(),
            peer_pressed_keys: Default::default(),
            #[cfg(target_os = "macos")]
            user_activity: Default::default(),
            grid: Default::default(),
            reliable: Default::default(),
        };
        let task = spawn_local(capture_task.run());
        Self {
            cancellation_token,
            request_tx,
            task,
            event_rx,
        }
    }

    pub(crate) fn reenable(&self) {
        self.request_tx
            .send(CaptureRequest::Reenable)
            .expect("channel closed");
    }

    pub(crate) async fn terminate(&mut self) {
        self.cancellation_token.cancel();
        log::debug!("terminating capture");
        if let Err(e) = (&mut self.task).await {
            log::warn!("{e}");
        }
    }

    pub(crate) fn create(
        &self,
        handle: CaptureHandle,
        pos: roamkey_ipc::Position,
        capture_type: CaptureType,
        command_as_ctrl: bool,
        crossing_modifier: Option<CrossingModifier>,
    ) {
        let pos = to_capture_pos(pos);
        self.request_tx
            .send(CaptureRequest::Create(
                handle,
                pos,
                capture_type,
                command_as_ctrl,
                crossing_modifier,
            ))
            .expect("channel closed");
    }

    pub(crate) fn destroy(&self, handle: CaptureHandle) {
        self.request_tx
            .send(CaptureRequest::Destroy(handle))
            .expect("channel closed");
    }

    /// The user disabled or removed `handle`: release if it is the current
    /// target. Pair it with [`Self::destroy`], which no longer releases.
    pub(crate) fn peer_removed(&self, handle: CaptureHandle) {
        self.request_tx
            .send(CaptureRequest::PeerRemoved(handle))
            .expect("channel closed");
    }

    pub(crate) fn set_routes(&self, table: RouteTable) {
        self.request_tx
            .send(CaptureRequest::SetRoutes(table))
            .expect("channel closed");
    }

    pub(crate) fn set_peer_settings(&self, handle: CaptureHandle, settings: PeerSettings) {
        self.request_tx
            .send(CaptureRequest::SetPeerSettings(handle, settings))
            .expect("channel closed");
    }

    pub(crate) fn release_for_handover(&self, completion: oneshot::Sender<bool>) {
        self.request_tx
            .send(CaptureRequest::ReleaseForHandover(completion))
            .expect("channel closed");
    }

    pub(crate) async fn event(&mut self) -> ICaptureEvent {
        self.event_rx.recv().await.expect("channel closed")
    }

    pub(crate) fn set_release_bind(&mut self, bind: Vec<scancode::Linux>) {
        let _ = self.request_tx.send(CaptureRequest::SetReleaseBind(bind));
    }

    pub(crate) fn set_release_threshold(&mut self, threshold: u32) {
        let _ = self
            .request_tx
            .send(CaptureRequest::SetReleaseThreshold(threshold));
    }

    pub(crate) fn set_command_as_ctrl(&self, handle: CaptureHandle, enabled: bool) {
        let _ = self
            .request_tx
            .send(CaptureRequest::SetCommandAsCtrl(handle, enabled));
    }

    pub(crate) fn set_crossing_modifier(
        &self,
        handle: CaptureHandle,
        modifier: Option<CrossingModifier>,
    ) {
        let _ = self
            .request_tx
            .send(CaptureRequest::SetCrossingModifier(handle, modifier));
    }
}

/// debounce a statement `$st`, i.e. the statement is executed only if the
/// time since the previous execution is at least `$dur`.
/// `$prev` is used to keep track of this timestamp
macro_rules! debounce {
    ($prev:ident, $dur:expr, $st:stmt) => {
        let exec = match $prev.get() {
            None => true,
            Some(instant) if instant.elapsed() > $dur => true,
            _ => false,
        };
        if exec {
            $prev.replace(Some(Instant::now()));
            $st
        }
    };
}

// XKB/X11 modifier-mask bits used by every capture/emulation backend.
// Command is represented as Mod4 in the cross-platform event stream.
const CONTROL_MASK: u32 = 1 << 2;
const SHIFT_MASK: u32 = 1 << 0;
const ALT_MASK: u32 = 1 << 3;
const MOD4_MASK: u32 = 1 << 6;

fn crossing_modifier_keys(modifier: CrossingModifier) -> [scancode::Linux; 2] {
    use scancode::Linux::{
        KeyLeftAlt, KeyLeftCtrl, KeyLeftMeta, KeyLeftShift, KeyRightCtrl, KeyRightShift,
        KeyRightalt, KeyRightmeta,
    };
    match modifier {
        CrossingModifier::Control => [KeyLeftCtrl, KeyRightCtrl],
        CrossingModifier::Alt => [KeyLeftAlt, KeyRightalt],
        CrossingModifier::Shift => [KeyLeftShift, KeyRightShift],
        CrossingModifier::Super => [KeyLeftMeta, KeyRightmeta],
    }
}

fn crossing_modifier_mask(modifier: CrossingModifier) -> u32 {
    match modifier {
        CrossingModifier::Control => CONTROL_MASK,
        CrossingModifier::Alt => ALT_MASK,
        CrossingModifier::Shift => SHIFT_MASK,
        CrossingModifier::Super => MOD4_MASK,
    }
}

fn event_has_crossing_modifier(event: &CaptureEvent, modifier: CrossingModifier) -> bool {
    matches!(
        event,
        CaptureEvent::Input(Event::Keyboard(KeyboardEvent::Modifiers { depressed, .. }))
            if depressed & crossing_modifier_mask(modifier) != 0
    )
}

fn modifier_snapshot_complete(event: &CaptureEvent) -> bool {
    matches!(
        event,
        CaptureEvent::Input(Event::Keyboard(KeyboardEvent::Modifiers { .. }))
            | CaptureEvent::Input(Event::Pointer(_))
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CrossingGateDecision {
    Accept,
    WaitForSnapshot,
    Reject,
}

fn crossing_gate_decision(
    required: Option<CrossingModifier>,
    modifier_held: bool,
    event: &CaptureEvent,
) -> CrossingGateDecision {
    if required.is_none() || modifier_held {
        CrossingGateDecision::Accept
    } else if modifier_snapshot_complete(event) {
        CrossingGateDecision::Reject
    } else {
        CrossingGateDecision::WaitForSnapshot
    }
}

#[derive(Clone, Debug, Default)]
struct AliasSide {
    physical_ctrl_down: bool,
    physical_command_down: bool,
}

impl AliasSide {
    fn logical_ctrl_down(&self) -> bool {
        self.physical_ctrl_down || self.physical_command_down
    }

    /// Update one physical source and return the new logical Ctrl
    /// state only when it actually transitioned. This reference-like
    /// state prevents Ctrl-up from being emitted while the other
    /// physical source is still held.
    fn update(&mut self, command: bool, down: bool) -> Option<bool> {
        let before = self.logical_ctrl_down();
        let source = if command {
            &mut self.physical_command_down
        } else {
            &mut self.physical_ctrl_down
        };
        if *source == down {
            return None;
        }
        *source = down;
        let after = self.logical_ctrl_down();
        (before != after).then_some(after)
    }
}

/// Per-capture sender-side Command-to-Control alias. The peer sees
/// ordinary evdev Control events, so no network protocol support is
/// required on the receiver.
#[derive(Clone, Debug, Default)]
struct CommandCtrlMapper {
    enabled: bool,
    left: AliasSide,
    right: AliasSide,
}

impl CommandCtrlMapper {
    fn reset(&mut self, enabled: bool) {
        *self = Self {
            enabled,
            ..Default::default()
        };
    }

    fn transform(&mut self, event: Event) -> Option<Event> {
        if !self.enabled {
            return Some(event);
        }

        match event {
            Event::Keyboard(KeyboardEvent::Key { time, key, state }) => {
                self.transform_key(time, key, state)
            }
            Event::Keyboard(KeyboardEvent::Modifiers {
                depressed,
                latched,
                locked,
                group,
            }) => Some(Event::Keyboard(KeyboardEvent::Modifiers {
                depressed: command_mask_as_ctrl(depressed),
                latched: command_mask_as_ctrl(latched),
                locked: command_mask_as_ctrl(locked),
                group,
            })),
            other => Some(other),
        }
    }

    fn transform_key(&mut self, time: u32, key: u32, state: u8) -> Option<Event> {
        use scancode::Linux::{KeyLeftCtrl, KeyLeftMeta, KeyRightCtrl, KeyRightmeta};

        let Ok(source) = scancode::Linux::try_from(key) else {
            return Some(Event::Keyboard(KeyboardEvent::Key { time, key, state }));
        };
        let down = state != 0;
        let (side, command, target) = match source {
            KeyLeftCtrl => (&mut self.left, false, KeyLeftCtrl),
            KeyLeftMeta => (&mut self.left, true, KeyLeftCtrl),
            KeyRightCtrl => (&mut self.right, false, KeyRightCtrl),
            KeyRightmeta => (&mut self.right, true, KeyRightCtrl),
            _ => return Some(Event::Keyboard(KeyboardEvent::Key { time, key, state })),
        };

        side.update(command, down).map(|logical_down| {
            Event::Keyboard(KeyboardEvent::Key {
                time,
                key: target as u32,
                state: u8::from(logical_down),
            })
        })
    }

    /// Clear alias state and return the logical Ctrl keys that still
    /// need an up event. Raw Meta/Ctrl keys must not also be flushed:
    /// that would either leak Meta-up or release a colliding Ctrl too
    /// early on the receiver.
    #[cfg(test)]
    fn take_releases(&mut self) -> Vec<scancode::Linux> {
        if !self.enabled {
            return Vec::new();
        }
        let mut releases = Vec::with_capacity(2);
        if self.left.logical_ctrl_down() {
            releases.push(scancode::Linux::KeyLeftCtrl);
        }
        if self.right.logical_ctrl_down() {
            releases.push(scancode::Linux::KeyRightCtrl);
        }
        self.left = AliasSide::default();
        self.right = AliasSide::default();
        releases
    }

    #[cfg(test)]
    fn take_release_keys(
        &mut self,
        raw_pressed: impl IntoIterator<Item = scancode::Linux>,
    ) -> Vec<scancode::Linux> {
        if !self.enabled {
            return raw_pressed.into_iter().collect();
        }
        let mut releases: Vec<_> = raw_pressed
            .into_iter()
            .filter(|key| !is_ctrl_or_command(*key))
            .collect();
        releases.extend(self.take_releases());
        releases
    }
}

fn command_mask_as_ctrl(mask: u32) -> u32 {
    let had_command = mask & MOD4_MASK != 0;
    let mut mapped = mask & !MOD4_MASK;
    if had_command {
        mapped |= CONTROL_MASK;
    }
    mapped
}

#[cfg(test)]
fn is_ctrl_or_command(key: scancode::Linux) -> bool {
    matches!(
        key,
        scancode::Linux::KeyLeftCtrl
            | scancode::Linux::KeyRightCtrl
            | scancode::Linux::KeyLeftMeta
            | scancode::Linux::KeyRightmeta
    )
}

fn update_peer_pressed_keys(pressed: &mut HashSet<scancode::Linux>, event: &Event) {
    let Event::Keyboard(KeyboardEvent::Key { key, state, .. }) = event else {
        return;
    };
    let Ok(key) = scancode::Linux::try_from(*key) else {
        return;
    };
    if *state == 0 {
        pressed.remove(&key);
    } else {
        pressed.insert(key);
    }
}

/// Enter/Ack normally completes in a few milliseconds, but input generated in
/// that window is still semantically lossless. Keep a bounded raw-event queue
/// until the peer acknowledges Enter. Consecutive pointer motion is the only
/// coalesced event type: summing relative deltas preserves its meaning while
/// preventing a fast mouse from crowding out key and button transitions.
const MAX_PENDING_INPUT_EVENTS: usize = 256;

#[derive(Debug, Default)]
struct PendingInput {
    events: VecDeque<Event>,
}

impl PendingInput {
    /// Returns `false` rather than dropping a non-coalescible event when the
    /// bound is reached. The caller then releases capture, preserving the
    /// invariant that an active peer never observes a partial key sequence.
    fn push(&mut self, event: Event) -> bool {
        match event {
            Event::Pointer(PointerEvent::Motion { time, dx, dy }) => {
                if let Some(Event::Pointer(PointerEvent::Motion {
                    time: pending_time,
                    dx: pending_dx,
                    dy: pending_dy,
                })) = self.events.back_mut()
                {
                    *pending_time = time;
                    *pending_dx += dx;
                    *pending_dy += dy;
                    return true;
                }

                if self.events.len() == MAX_PENDING_INPUT_EVENTS {
                    return false;
                }
                self.events
                    .push_back(Event::Pointer(PointerEvent::Motion { time, dx, dy }));
                true
            }
            _event if self.events.len() == MAX_PENDING_INPUT_EVENTS => false,
            event => {
                self.events.push_back(event);
                true
            }
        }
    }

    fn clear(&mut self) {
        self.events.clear();
    }

    /// Apply sender-side aliases only as events leave the Ack gate. The mapper
    /// snapshot lets the caller roll back a wire-visible transition if its
    /// send fails, so release cleanup reflects what the peer actually saw.
    /// Alias collision events that produce no wire event remain committed.
    fn pop_mapped(&mut self, mapper: &mut CommandCtrlMapper) -> Option<(Event, CommandCtrlMapper)> {
        while let Some(event) = self.events.pop_front() {
            let mapper_before = mapper.clone();
            if let Some(mapped) = mapper.transform(event) {
                return Some((mapped, mapper_before));
            }
        }
        None
    }

    #[cfg(test)]
    fn drain_mapped(&mut self, mapper: &mut CommandCtrlMapper) -> Vec<Event> {
        let mut mapped = Vec::new();
        while let Some((event, _)) = self.pop_mapped(mapper) {
            mapped.push(event);
        }
        mapped
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CaptureRegistration {
    /// Id of this barrier in `InputCapture`.
    barrier: BarrierId,
    handle: CaptureHandle,
    pos: Position,
    capture_type: CaptureType,
    /// Copy of the peer's crossing modifier for the backend's preflight at
    /// this edge (`crossing_modifier_at`); the gate itself reads
    /// `GridState::peer_settings`.
    crossing_modifier: Option<CrossingModifier>,
}

/// Mouse buttons that reached the peer and were not released yet.
fn update_peer_pressed_buttons(pressed: &mut HashSet<u32>, event: &Event) {
    let Event::Pointer(PointerEvent::Button { button, state, .. }) = event else {
        return;
    };
    if *state == 0 {
        pressed.remove(button);
    } else {
        pressed.insert(*button);
    }
}

/// Hello capabilities that make a peer an exit for other computers
/// (data-model E08).
const ROUTABLE_CAPABILITIES: u32 = CAP_ATOMIC_HANDOVER | CAP_TRANSACTIONAL_HANDOVER | CAP_GRID_V1;

/// Routable: a current session whose Hello was consumed and carried all of
/// [`ROUTABLE_CAPABILITIES`] (data-model E08).
fn routable_peer(
    handle: CaptureHandle,
    current_session: Option<ConnectionSession>,
    peer_capabilities: &HashMap<(CaptureHandle, ConnectionSession), u32>,
) -> bool {
    negotiated_capture_session(handle, current_session, peer_capabilities)
        .and_then(|session| peer_capabilities.get(&(handle, session)))
        .is_some_and(|caps| caps & ROUTABLE_CAPABILITIES == ROUTABLE_CAPABILITIES)
}

/// Events accepted from a peer that is not the current target (H15, H16).
/// Connection and recovery control-plane events can arrive from a retained
/// recovery peer; group frames must reach the service whoever is being
/// controlled. `EdgeExit` and `ExitEdgesAck` of a former target are not in
/// the list and are dropped.
fn passes_inactive_peer_filter(event: &ProtoEvent) -> bool {
    matches!(
        event,
        ProtoEvent::Hello { .. }
            | ProtoEvent::HostInputStateAck { .. }
            | ProtoEvent::FileReturn { .. }
            | ProtoEvent::FilePreview {
                return_offer: Some(_),
                ..
            }
            | ProtoEvent::HandoverLeave { .. }
            | ProtoEvent::HandoverLeaveAck { .. }
            | ProtoEvent::GroupLayout(_)
            | ProtoEvent::GroupControl(_)
            | ProtoEvent::UpdateOrder(_)
            | ProtoEvent::UpdateReport(_)
    )
}

/// Whether an event from `from` is processed while `active` is controlled.
fn accepts_peer_event(
    active: Option<CaptureHandle>,
    from: CaptureHandle,
    event: &ProtoEvent,
) -> bool {
    active.is_none_or(|active| from == active || passes_inactive_peer_filter(event))
}

/// Precondition 4 of a retarget: a file drag started on the host counts
/// before buttons held on the peer (the drag's button went down locally).
fn held_buttons(host_file_drag: bool, peer_pressed_buttons: &HashSet<u32>) -> HeldButtons {
    if host_file_drag {
        HeldButtons::HostFileDrag
    } else if peer_pressed_buttons.is_empty() {
        HeldButtons::None
    } else {
        HeldButtons::Plain
    }
}

/// How an `EdgeExit` relates to the current crossing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeExitGate {
    /// Not the current target, session or serial (H16 and the serial
    /// dedupe of a retried return `EdgeExit`).
    Stale,
    /// The current crossing is still waiting for its Ack (H10): only a
    /// return to the host counts, see [`counts_before_ack`].
    AwaitingAck,
    /// Decide where the cursor goes (H7–H9).
    Current,
}

fn edge_exit_gate(
    state: State,
    current: (
        Option<CaptureHandle>,
        Option<ConnectionSession>,
        Option<u32>,
    ),
    from: (CaptureHandle, ConnectionSession, u32),
) -> EdgeExitGate {
    let (handle, session, serial) = from;
    if current != (Some(handle), Some(session), Some(serial)) {
        EdgeExitGate::Stale
    } else if state == State::WaitingForAck {
        EdgeExitGate::AwaitingAck
    } else {
        EdgeExitGate::Current
    }
}

/// H10: whether an `EdgeExit` that overtook the crossing's Ack is acted on.
/// A return through the host's side is: it carries the serial, so the Enter
/// arrived and only the Ack got lost, and the computer has given up
/// ownership since, after which it never acknowledges that serial.
fn counts_before_ack(decision: &ExitDecision) -> bool {
    matches!(decision, ExitDecision::ReturnHost { .. })
}

/// Where an `EdgeExit` of the current target leads. Before any route table
/// arrived every exit returns to the host (002 behavior, contracts 9.2); a
/// target missing from the table (e.g. a legacy manual connection) was
/// only given its host side as exit, so it returns too.
fn exit_decision(
    routes: Option<&RouteTable>,
    from: CaptureHandle,
    side: roamkey_ipc::Position,
    fraction: Option<f32>,
    ctx: &ExitContext<'_>,
) -> ExitDecision {
    match routes {
        Some(table) if table.cell_of(from).is_some() => {
            decide_exit(table, from, side, fraction, ctx)
        }
        _ => ExitDecision::ReturnHost {
            host_edge: side.opposite(),
            fraction,
        },
    }
}

/// Input queued for the next target of a retarget (H8): every key still
/// held as a press, then the latest modifier state. Starting from a peer
/// with nothing held this sequence is self-consistent.
fn retarget_queue(pressed_keys: &[scancode::Linux], last_modifiers: Option<&Event>) -> Vec<Event> {
    pressed_keys
        .iter()
        .map(|key| {
            Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key: *key as u32,
                state: 1,
            })
        })
        .chain(last_modifiers.cloned())
        .collect()
}

/// How long a computer without a working way back (its exits are not
/// confirmed and the wall-press model does not cover it) is controlled
/// before the cursor is taken back.
const EXIT_ACK_TIMEOUT: Duration = Duration::from_secs(2);

/// An `ExitEdges` resent on the 100 ms tick until the exact
/// `(serial, rev)` is acknowledged (contracts 5.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PendingExitEdges {
    handle: CaptureHandle,
    session: ConnectionSession,
    serial: u32,
    rev: u32,
    spec: ExitSpec,
    acked: bool,
    /// When this `(serial, rev)` was first sent.
    since: Instant,
}

impl PendingExitEdges {
    fn event(&self) -> ProtoEvent {
        let (report_mask, host_side) = self.spec.to_wire();
        ProtoEvent::ExitEdges {
            serial: self.serial,
            rev: self.rev,
            report_mask,
            host_side,
        }
    }
}

/// State added for multi-hop crossing (feature 003, data-model 3.2). Until
/// the first `SetRoutes` only the barrier bookkeeping and the per-peer
/// settings are used, which keeps the 002 behavior.
#[derive(Debug, Default)]
struct GridState {
    /// Client whose local barrier produced the current grab; `active_client`
    /// is the computer being controlled, which differs after a retarget.
    grab_handle: Option<CaptureHandle>,
    /// That barrier itself.
    grab_barrier: Option<BarrierId>,
    next_barrier_id: BarrierId,
    /// Barriers whose `Destroy` arrived while they were grabbing; torn down
    /// once the grab ends.
    deferred_destroy: Vec<CaptureRegistration>,
    /// Edges currently switched to report-only in the backend.
    report_only: HashSet<Position>,
    peer_settings: HashMap<CaptureHandle, PeerSettings>,
    /// `None` until the first `SetRoutes`: 002 behavior.
    routes: Option<RouteTable>,
    /// Counts `SetRoutes` (data-model E08), sent as `ExitEdges.rev`.
    rev: u32,
    pending_exit_edges: Option<PendingExitEdges>,
    /// Wall-press modeling is off for the rest of this grab (threshold 0):
    /// the target reports its exits, and its geometry is not the grab
    /// edge's peer anyway.
    wall_model_suspended: bool,
    /// Retarget waiting for the new target's Ack (H5, H6).
    hop: Option<HopCtx>,
    /// Peers skipped as retarget destinations until the instant.
    cooldown: HashMap<CaptureHandle, Instant>,
    /// Peers that did not answer an entry from this computer, and until when
    /// they are left alone, see [`ENTRY_COOLDOWN`].
    unanswered: HashMap<CaptureHandle, Instant>,
    /// Mouse buttons sent down to the current target and not released.
    peer_pressed_buttons: HashSet<u32>,
    /// Latest raw modifier state captured during this grab.
    last_modifiers: Option<Event>,
}

/// How long a computer that did not answer an entry is left alone. The user,
/// whose cursor is still at that edge, would otherwise lose the mouse again
/// with the next movement.
const ENTRY_COOLDOWN: Duration = Duration::from_secs(2);

/// How long to wait after a release for the backend to report that it stopped
/// (L7-06). Usually takes a few milliseconds.
const STOP_TIMEOUT: Duration = Duration::from_millis(500);

/// Time the last input gets to arrive when the application quits.
const EXIT_TIMEOUT: Duration = Duration::from_millis(500);

/// Interval and total time in which a peer is told that its control ended
/// although input is missing. It forgets a silent control after that time.
const FAREWELL_INTERVAL: Duration = Duration::from_millis(100);
const FAREWELL_TIME: Duration = Duration::from_secs(10);

/// Control of a peer with [`CAP_RELIABLE_INPUT_V1`], from the enter request
/// until everything was confirmed or given up. Its input takes the way through
/// the queue only; [`PendingInput`] and [`PendingLeave`] are for older peers.
struct ReliableControl {
    handle: CaptureHandle,
    /// Session it runs on, or ran on until the connection broke.
    session: ConnectionSession,
    connected: bool,
    /// While disconnected: the new session, until its `Hello` arrives.
    next_session: Option<ConnectionSession>,
    /// Certificate of the peer. Only the same computer may get the rest of the
    /// input after a reconnect.
    fingerprint: Option<String>,
    queue: SendQueue,
    /// Sender-side key aliases, applied from the confirmation of the enter
    /// request on; until then the queue holds what was captured.
    mapper: CommandCtrlMapper,
    /// Highest number sent, and the one confirmed.
    sent: u64,
    applied: u64,
    /// [`InputCapture::recovered_key_releases`] at the start, and since.
    recovered_before: Option<u64>,
    recovered: u64,
}

impl ReliableControl {
    fn new(
        handle: CaptureHandle,
        session: ConnectionSession,
        serial: u32,
        fingerprint: Option<String>,
        command_as_ctrl: bool,
        now: Instant,
    ) -> Self {
        Self {
            handle,
            session,
            connected: true,
            next_session: None,
            fingerprint,
            queue: SendQueue::new(serial, now),
            mapper: CommandCtrlMapper {
                enabled: command_as_ctrl,
                ..Default::default()
            },
            sent: 0,
            applied: 0,
            recovered_before: None,
            recovered: 0,
        }
    }

    fn is(&self, handle: CaptureHandle, serial: u32) -> bool {
        self.handle == handle && self.queue.serial() == serial
    }

    /// Queue captured input. Returns it as the peer will see it, if it changes
    /// anything there.
    fn push(&mut self, event: &Event, now: Instant) -> Option<Event> {
        let mut event = event.clone();
        if self.queue.is_entered() {
            event = self.mapper.transform(event)?;
        }
        match self.queue.push(event.clone(), now) {
            Push::Queued => Some(event),
            // `Full` makes `gave_up` true, which ends the control.
            Push::Full | Push::Ignored | Push::Sealed => None,
        }
    }

    /// The peer confirmed the enter request. `sent` sees every queued event as
    /// the peer will.
    fn entered(&mut self, now: Instant, mut sent: impl FnMut(&Event)) {
        let mapper = &mut self.mapper;
        self.queue.on_entered(now, |event| {
            let event = mapper.transform(event)?;
            sent(&event);
            Some(event)
        });
    }

    /// `InputAck` for this control.
    fn acknowledged(&mut self, applied: u64, now: Instant) {
        if self.queue.on_ack(applied, now) {
            self.applied = self.applied.max(applied);
        } else {
            log::debug!(
                "client {} confirmed input {applied} of handover {}, which was never sent",
                self.handle,
                self.queue.serial()
            );
        }
    }

    fn disconnected(&mut self, last_heard: Option<Instant>, now: Instant) {
        if self.connected {
            self.connected = false;
            self.queue.on_disconnected(last_heard, now);
            log::info!(
                "client {} disconnected during handover {}; keeping the input for {:.1} s more, \
                 {} s after the last answer",
                self.handle,
                self.queue.serial(),
                self.queue.patience(now).as_secs_f32(),
                GIVE_UP_AFTER.as_secs()
            );
        }
    }

    /// There is a new session with `handle`. Returns `false` if this control
    /// can't go on there.
    fn resume(
        &mut self,
        session: ConnectionSession,
        reliable: bool,
        fingerprint: Option<String>,
        now: Instant,
    ) -> bool {
        if !reliable || !self.queue.is_entered() || self.fingerprint != fingerprint {
            return false;
        }
        self.disconnected(None, now);
        log::info!(
            "handover {} to client {} continues on session {session}",
            self.queue.serial(),
            self.handle
        );
        self.session = session;
        self.connected = true;
        self.next_session = None;
        self.queue.on_reconnected(now);
        true
    }

    /// Notice a broken connection (its event may have been superseded by a new
    /// dial), and whether the peer is coming back. Call before
    /// [`SendQueue::gave_up`]. An enter request that was not confirmed yet does
    /// not outlive its connection, see [`CaptureTask::outlives_connection`].
    fn check_connection(&mut self, conn: &RoamKeyConnection, now: Instant) {
        let current = conn.current_session(self.handle);
        if !self.queue.is_entered() || (self.connected && current == Some(self.session)) {
            return;
        }
        let broke = if self.connected {
            self.disconnected(conn.last_heard(self.handle, self.session), now);
            true
        } else {
            // The new one did not even last until its `Hello`.
            self.next_session.is_some() && current.is_none()
        };
        self.next_session = current;
        if broke {
            let window = self.queue.patience(now) + RECONNECT_GRACE;
            conn.redial_urgently(self.handle, window);
        }
        let coming_back = current.is_some() || conn.answers_urgent_dial(self.handle);
        self.queue.set_coming_back(coming_back);
    }

    /// Send what is due. Input that can't be sent stays queued.
    async fn drive(&mut self, conn: &RoamKeyConnection, now: Instant) {
        for frame in self.queue.poll_frames(now) {
            self.sent = self
                .sent
                .max(frame.first_seq + frame.items.len() as u64 - 1);
            self.send(conn, ProtoEvent::InputFrame(frame)).await;
        }
        if let Some(last_seq) = self.queue.poll_leave(now) {
            let leave = ProtoEvent::InputLeave {
                serial: self.queue.serial(),
                mode: LEAVE_HANDOVER,
                last_seq,
            };
            self.send(conn, leave).await;
        }
    }

    async fn send(&self, conn: &RoamKeyConnection, event: ProtoEvent) {
        if let Err(e) = conn.send_on_session(event, self.handle, self.session).await {
            log::debug!(
                "input for client {} not sent yet, will be repeated: {e}",
                self.handle
            );
        }
    }

    /// Whether everything captured so far was executed. Only right after
    /// [`Self::drive`]: with nothing in flight, that sends whatever is left.
    #[cfg(any(target_os = "macos", windows))]
    fn all_applied(&self) -> bool {
        self.connected && self.queue.is_entered() && self.applied == self.sent
    }
}

/// What to do with a control that is over for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ending {
    /// Deliver the rest, then let the peer go.
    Deliver,
    /// Deliver nothing more. The peer is told, as the user was.
    GiveUp,
    /// Nothing more to say to the peer: it gave up the control itself, or the
    /// connection was removed.
    Silent,
}

/// Input the backend took before it noticed the release still belongs to the
/// control that just ended, up to [`CaptureEvent::Stopped`] (L7-06).
struct Stopping {
    barrier: BarrierId,
    until: Instant,
    /// Set if the release-bind chord ended the control: the key that completed
    /// it. That key was not forwarded, so neither are its repeats, nor the
    /// modifier state that includes it.
    chord_key: Option<u32>,
}

/// A control the user has left, or that was given up.
struct Departing {
    control: ReliableControl,
    ending: Ending,
    stopping: Option<Stopping>,
}

impl Departing {
    /// No more input belongs to this control.
    fn stopped(&mut self, now: Instant) {
        self.stopping = None;
        if self.ending == Ending::Deliver {
            self.control.queue.seal(now);
        }
    }
}

/// `InputLeave` for a control that ended without all of its input. `last_seq`
/// is what the peer had confirmed, so that it doesn't wait for the rest.
struct Farewell {
    handle: CaptureHandle,
    serial: u32,
    last_seq: u64,
    next: Instant,
    until: Instant,
}

#[derive(Default)]
struct ReliableInput {
    /// Present while `CaptureTask::active_client` has the capability.
    active: Option<ReliableControl>,
    departing: Vec<Departing>,
    farewells: Vec<Farewell>,
    /// Input for a computer that never confirmed being entered, on its way to
    /// the next one.
    carried: Vec<Event>,
}

impl ReliableInput {
    /// Nothing left to deliver or to say after the end of a capture.
    fn is_idle(&self) -> bool {
        self.departing.is_empty() && self.farewells.is_empty()
    }

    fn next_wakeup(&self) -> Option<Instant> {
        let active = self.active.as_ref().and_then(|c| c.queue.next_wakeup());
        let departing = self.departing.iter().filter_map(|departing| {
            let until = departing.stopping.as_ref().map(|stopping| stopping.until);
            let queue = match departing.ending {
                Ending::Deliver => departing.control.queue.next_wakeup(),
                Ending::GiveUp | Ending::Silent => None,
            };
            until.into_iter().chain(queue).min()
        });
        let farewells = self.farewells.iter().map(|farewell| farewell.next);
        active.into_iter().chain(departing).chain(farewells).min()
    }

    /// Consume what the backend had already taken when it was released.
    fn take_trailing(&mut self, barrier: BarrierId, event: &CaptureEvent, now: Instant) -> bool {
        let Some(departing) = self
            .departing
            .iter_mut()
            .find(|d| d.stopping.as_ref().is_some_and(|s| s.barrier == barrier))
        else {
            return false;
        };
        match event {
            CaptureEvent::Input(input) => {
                let chord_key = departing.stopping.as_ref().and_then(|s| s.chord_key);
                let of_chord = chord_key.is_some_and(|chord_key| match input {
                    Event::Keyboard(KeyboardEvent::Key { key, .. }) => *key == chord_key,
                    Event::Keyboard(KeyboardEvent::Modifiers { .. }) => true,
                    _ => false,
                });
                if !of_chord {
                    departing.control.push(input, now);
                }
                true
            }
            CaptureEvent::Stopped => {
                departing.stopped(now);
                true
            }
            CaptureEvent::Begin { .. } => {
                departing.stopped(now);
                false
            }
            _ => false,
        }
    }

    fn end_stopping(&mut self, now: Instant) {
        for departing in &mut self.departing {
            if departing.stopping.is_some() {
                departing.stopped(now);
            }
        }
    }

    /// Answers for a control that may be over already, whoever is being
    /// controlled. Returns whether `event` was one.
    fn on_event(&mut self, handle: CaptureHandle, event: &ProtoEvent, now: Instant) -> bool {
        let departing = |list: &mut Vec<Departing>, serial| {
            list.iter()
                .position(|d| d.control.is(handle, serial) && d.ending == Ending::Deliver)
        };
        match event {
            ProtoEvent::InputAck {
                serial,
                applied_seq,
            } => {
                let controls = self
                    .active
                    .iter_mut()
                    .chain(self.departing.iter_mut().map(|d| &mut d.control));
                if let Some(control) = { controls }.find(|c| c.is(handle, *serial)) {
                    control.acknowledged(*applied_seq, now);
                }
                true
            }
            ProtoEvent::HandoverLeaveAck { serial } => {
                let farewells = self.farewells.len();
                self.farewells
                    .retain(|f| f.handle != handle || f.serial != *serial);
                match departing(&mut self.departing, *serial) {
                    Some(at) => {
                        self.departing[at].control.queue.on_leave_acked(now);
                        true
                    }
                    None => self.farewells.len() != farewells,
                }
            }
            ProtoEvent::OwnershipLost { serial } => {
                let farewells = self.farewells.len();
                self.farewells
                    .retain(|f| f.handle != handle || f.serial != *serial);
                match departing(&mut self.departing, *serial) {
                    Some(at) => {
                        self.departing[at].ending = Ending::Silent;
                        true
                    }
                    None => self.farewells.len() != farewells,
                }
            }
            _ => false,
        }
    }

    /// `session` ended. If it was to replace a broken one but did not get that
    /// far, [`ReliableControl::check_connection`] has to know that it existed.
    fn session_ended(&mut self, handle: CaptureHandle, session: ConnectionSession) {
        let controls = self
            .active
            .iter_mut()
            .chain(self.departing.iter_mut().map(|d| &mut d.control));
        for control in controls {
            if control.handle == handle && !control.connected && control.session != session {
                control.next_session = Some(session);
            }
        }
    }

    /// `handle` was disabled or removed: don't wait for it any longer.
    fn forget(&mut self, handle: CaptureHandle) {
        self.farewells.retain(|f| f.handle != handle);
        for departing in &mut self.departing {
            if departing.control.handle == handle {
                departing.ending = Ending::Silent;
            }
        }
    }
}

/// Waits forever without a time.
async fn wait_until(at: Option<Instant>) {
    match at {
        Some(at) => tokio::time::sleep_until(at.into()).await,
        None => std::future::pending().await,
    }
}

struct CaptureTask {
    active_client: Option<CaptureHandle>,
    /// DTLS generation that owns `active_client`. Every event after Begin is
    /// pinned to it so a replacement connection cannot inherit the crossing.
    active_session: Option<ConnectionSession>,
    backend: Option<input_capture::Backend>,
    cancellation_token: CancellationToken,
    captures: Vec<CaptureRegistration>,
    conn: RoamKeyConnection,
    event_tx: Sender<ICaptureEvent>,
    /// Last authoritative host lock state seen from the capture backend.
    /// Input is never forwarded while this is `Locked`.
    host_input_state: HostInputState,
    /// Monotonic transition number paired with host-input state on the wire.
    /// Lets the receiver reject an old Locked datagram that arrives after a
    /// newer Unlocked transition.
    host_input_generation: u32,
    /// Peers that were being controlled when the host locked. Retained after
    /// capture is released so a sleeping peer can receive the state when it
    /// reconnects, and so a later confirmed unlock can dismiss its dialog.
    /// Each one stays until it confirmed the unlock: it refuses every entry
    /// before that.
    lock_recovery_clients: BTreeSet<CaptureHandle>,
    release_bind: Rc<RefCell<Vec<scancode::Linux>>>,
    release_threshold_px: Rc<RefCell<u32>>,
    request_rx: Receiver<CaptureRequest>,
    state: State,
    command_ctrl_mapper: CommandCtrlMapper,
    pending_input: PendingInput,
    /// Exact Enter transaction being retried until the matching Ack arrives.
    pending_handover: Option<PendingHandover>,
    #[cfg(any(target_os = "macos", windows))]
    pending_drop: Option<input_capture::file_drag::Files>,
    /// Last crossing of each session whose returned files were dealt with;
    /// peers repeat the frame until it is acknowledged.
    #[cfg(any(target_os = "macos", windows))]
    settled_returns: HashMap<(CaptureHandle, ConnectionSession), u32>,
    /// A backend has grabbed an edge, but its authoritative held-modifier
    /// snapshot has not arrived yet. No peer Enter is sent until the selected
    /// modifier is confirmed.
    pending_cross: Option<PendingCross>,
    /// Transactional cleanup retried until the exact peer serial confirms it.
    pending_leaves: HashMap<(CaptureHandle, ConnectionSession, u32), PendingLeave>,
    /// Nonzero handover serial owning live input for a transactional peer.
    active_handover_serial: Option<u32>,
    /// Exact interval whose receiver reported that cursor warp is unsupported.
    /// Geometry datagrams are ignored for it so a reordered/periodic snapshot
    /// cannot reactivate wall-pressure or return-cursor modeling mid-crossing.
    modeling_disabled_for: Option<(CaptureHandle, ConnectionSession, u32)>,
    /// Nonzero serial source for capability-negotiated atomic handovers.
    next_handover_serial: u32,
    /// Capabilities learned from each exact outbound Hello/session.
    peer_capabilities: HashMap<(CaptureHandle, ConnectionSession), u32>,
    /// Logical keys that were successfully sent down to the active peer.
    /// Local capture state can run ahead of the wire during the Ack gate or a
    /// failed send, so release cleanup must use this wire-visible set.
    peer_pressed_keys: HashSet<scancode::Linux>,
    #[cfg(target_os = "macos")]
    user_activity: crate::macos_power::UserActivity,
    grid: GridState,
    reliable: ReliableInput,
}

#[derive(Clone, Debug)]
struct PendingHandover {
    handle: CaptureHandle,
    session: ConnectionSession,
    serial: u32,
    enter: ProtoEvent,
    /// Legacy peers require a separate proportional cursor frame. Atomic
    /// peers carry it inside `enter`, so this is `None` for them.
    legacy_cursor: Option<ProtoEvent>,
    transactional: bool,
    /// When the peer was first asked.
    since: Instant,
}

#[derive(Clone, Debug)]
struct PendingCross {
    barrier: BarrierId,
    handle: CaptureHandle,
    begin: CaptureEvent,
}

impl PendingHandover {
    fn accepts_ack(&self, handle: CaptureHandle, session: ConnectionSession, serial: u32) -> bool {
        self.handle == handle && self.session == session && self.serial == serial
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct PendingLeave {
    handle: CaptureHandle,
    session: ConnectionSession,
    serial: u32,
    mode: u32,
}

/// What became of files a peer handed back to this computer.
#[cfg(any(target_os = "macos", windows))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileReturnOutcome {
    /// Releasing the button on this computer drops them here.
    Armed,
    /// Nobody will fetch them, and the peer already withdrew its own drag.
    Lost(&'static str),
    /// A repeated frame, or one of an older crossing arriving late.
    Repeated,
}

fn negotiated_capture_session(
    handle: CaptureHandle,
    current_session: Option<ConnectionSession>,
    peer_capabilities: &HashMap<(CaptureHandle, ConnectionSession), u32>,
) -> Option<ConnectionSession> {
    current_session.filter(|session| peer_capabilities.contains_key(&(handle, *session)))
}

impl PendingLeave {
    fn key(&self) -> (CaptureHandle, ConnectionSession, u32) {
        (self.handle, self.session, self.serial)
    }
}

impl CaptureTask {
    fn allocate_barrier_id(&mut self) -> BarrierId {
        self.grid.next_barrier_id = self.grid.next_barrier_id.wrapping_add(1);
        self.grid.next_barrier_id
    }

    /// Register a barrier for `handle` and return its backend id. A Default
    /// barrier also (re)sets the peer's crossing settings, as before 003.
    fn add_capture(
        &mut self,
        handle: CaptureHandle,
        pos: Position,
        capture_type: CaptureType,
        command_as_ctrl: bool,
        crossing_modifier: Option<CrossingModifier>,
    ) -> BarrierId {
        let barrier = self.allocate_barrier_id();
        self.captures.push(CaptureRegistration {
            barrier,
            handle,
            pos,
            capture_type,
            crossing_modifier,
        });
        if capture_type == CaptureType::Default {
            self.grid.peer_settings.insert(
                handle,
                PeerSettings {
                    command_as_ctrl,
                    crossing_modifier,
                },
            );
        }
        barrier
    }

    /// Unregister every barrier of `handle`. The one currently grabbing is
    /// parked in `deferred_destroy` (it must keep routing backend events
    /// until the grab ends); the others are returned for teardown now.
    fn remove_capture(&mut self, handle: CaptureHandle) -> Vec<CaptureRegistration> {
        let (removed, kept): (Vec<_>, Vec<_>) = self
            .captures
            .iter()
            .copied()
            .partition(|capture| capture.handle == handle);
        self.captures = kept;
        if self
            .pending_cross
            .as_ref()
            .is_some_and(|cross| removed.iter().any(|r| r.barrier == cross.barrier))
        {
            self.pending_cross = None;
        }
        let (deferred, now): (Vec<_>, Vec<_>) = removed
            .into_iter()
            .partition(|r| Some(r.barrier) == self.grid.grab_barrier);
        for registration in deferred {
            log::debug!(
                "deferring teardown of barrier {} ({}) of client {handle} until the current grab ends",
                registration.barrier,
                registration.pos
            );
            self.grid.deferred_destroy.push(registration);
        }
        now
    }

    /// Deferred barriers that can be torn down: only once no grab is left.
    fn take_deferred_destroys(&mut self) -> Vec<CaptureRegistration> {
        if self.grid.grab_barrier.is_some() {
            return Vec::new();
        }
        std::mem::take(&mut self.grid.deferred_destroy)
    }

    /// Registration of a backend barrier, including one whose teardown is
    /// deferred.
    fn registration(&self, barrier: BarrierId) -> Option<CaptureRegistration> {
        self.captures
            .iter()
            .chain(self.grid.deferred_destroy.iter())
            .find(|capture| capture.barrier == barrier)
            .copied()
    }

    fn is_default_capture_at(&self, pos: Position) -> bool {
        self.captures
            .iter()
            .any(|capture| capture.pos == pos && capture.capture_type == CaptureType::Default)
    }

    fn has_capture_at(&self, pos: Position) -> bool {
        self.captures.iter().any(|capture| capture.pos == pos)
    }

    /// Position-keyed peer geometry belongs to the outgoing Default peer,
    /// never to a same-edge EnterOnly registration. After removal, preserve
    /// it only when another Default capture at that edge is the one grabbing.
    fn should_clear_peer_metadata_after_removal(
        &self,
        pos: Position,
        removed_type: CaptureType,
    ) -> bool {
        if !self.has_capture_at(pos) {
            return true;
        }
        if removed_type != CaptureType::Default {
            return false;
        }
        !self.grid.grab_handle.is_some_and(|handle| {
            self.captures.iter().any(|capture| {
                capture.handle == handle
                    && capture.pos == pos
                    && capture.capture_type == CaptureType::Default
            })
        })
    }

    #[cfg(test)]
    fn try_get_pos(&self, handle: CaptureHandle) -> Option<Position> {
        self.captures
            .iter()
            .find(|capture| capture.handle == handle)
            .map(|capture| capture.pos)
    }

    #[cfg(test)]
    fn get_type(&self, handle: CaptureHandle) -> CaptureType {
        self.captures
            .iter()
            .find(|capture| capture.handle == handle)
            .expect("no such capture")
            .capture_type
    }

    /// Edge of the barrier that produced the current grab.
    fn grab_pos(&self) -> Option<Position> {
        self.grid
            .grab_barrier
            .and_then(|barrier| self.registration(barrier))
            .map(|registration| registration.pos)
    }

    fn peer_settings(&self, handle: CaptureHandle) -> PeerSettings {
        self.grid
            .peer_settings
            .get(&handle)
            .copied()
            .unwrap_or_default()
    }

    fn command_as_ctrl(&self, handle: CaptureHandle) -> bool {
        self.peer_settings(handle).command_as_ctrl
    }

    fn set_command_as_ctrl(&mut self, handle: CaptureHandle, enabled: bool) {
        self.grid
            .peer_settings
            .entry(handle)
            .or_default()
            .command_as_ctrl = enabled;
    }

    fn crossing_modifier(&self, handle: CaptureHandle) -> Option<CrossingModifier> {
        self.peer_settings(handle).crossing_modifier
    }

    fn crossing_modifier_at(&self, pos: Position) -> Option<CrossingModifier> {
        self.captures
            .iter()
            .find(|capture| capture.pos == pos && capture.capture_type == CaptureType::Default)
            .and_then(|capture| capture.crossing_modifier)
    }

    fn set_crossing_modifier(&mut self, handle: CaptureHandle, modifier: Option<CrossingModifier>) {
        self.grid
            .peer_settings
            .entry(handle)
            .or_default()
            .crossing_modifier = modifier;
        for capture in self
            .captures
            .iter_mut()
            .filter(|capture| capture.handle == handle)
        {
            capture.crossing_modifier = modifier;
        }
    }

    fn set_peer_settings(&mut self, handle: CaptureHandle, settings: PeerSettings) {
        self.set_command_as_ctrl(handle, settings.command_as_ctrl);
        self.set_crossing_modifier(handle, settings.crossing_modifier);
    }

    /// Edges whose barrier a crossing-modifier preflight may have changed.
    fn positions_of(&self, handle: CaptureHandle) -> Vec<Position> {
        let mut positions: Vec<_> = self
            .captures
            .iter()
            .filter(|capture| capture.handle == handle)
            .map(|capture| capture.pos)
            .collect();
        positions.dedup();
        positions
    }

    /// Whether `pos` should be report-only: an `ExitReport` barrier with no
    /// outgoing Default barrier sharing the edge (that one has to grab).
    fn wants_report_only(&self, pos: Position) -> bool {
        self.captures
            .iter()
            .any(|capture| capture.pos == pos && capture.capture_type == CaptureType::ExitReport)
            && !self.is_default_capture_at(pos)
    }

    /// Bring the backend's report-only mode of `pos` in line with the
    /// registrations. Edges never involved with `ExitReport` are not
    /// touched, so without such barriers the backend sees no call at all.
    async fn sync_report_only(&mut self, capture: &mut InputCapture, pos: Position) {
        let wanted = self.wants_report_only(pos);
        if wanted == self.grid.report_only.contains(&pos) {
            return;
        }
        if !self.has_capture_at(pos) {
            self.grid.report_only.remove(&pos);
            return;
        }
        let supported = capture.set_report_only(pos, wanted).await;
        if wanted && supported {
            self.grid.report_only.insert(pos);
        } else {
            if wanted {
                log::info!(
                    "report-only edge {pos} unsupported by the capture backend; grabbing and handing back instead"
                );
            }
            self.grid.report_only.remove(&pos);
        }
    }

    /// Backend teardown of one barrier (formerly the tail of `Destroy`).
    async fn destroy_barrier(
        &mut self,
        capture: &mut InputCapture,
        registration: CaptureRegistration,
    ) -> Result<(), CaptureError> {
        let pos = registration.pos;
        capture.destroy(registration.barrier).await?;
        capture
            .set_crossing_modifier(pos, self.crossing_modifier_at(pos))
            .await?;
        self.sync_report_only(capture, pos).await;
        if self.should_clear_peer_metadata_after_removal(pos, registration.capture_type) {
            // An EnterOnly registration can remain on the same
            // edge after its outgoing Default peer is replaced;
            // it must not keep the old peer's epoch/layout alive.
            // Conversely, removing an unrelated inactive
            // registration must not erase an active Default's
            // return-warp and wall-pressure model.
            capture.clear_peer_bounds(pos);
            capture.clear_peer_sensitivity(pos);
        }
        Ok(())
    }

    /// Housekeeping once a grab is over: tear down deferred barriers and
    /// give the wall-press model its configured threshold back.
    async fn after_grab_ended(&mut self, capture: &mut InputCapture) -> Result<(), CaptureError> {
        if self.grid.grab_barrier.is_some() {
            return Ok(());
        }
        self.restore_wall_model(capture);
        for registration in self.take_deferred_destroys() {
            log::debug!(
                "tearing down deferred barrier {} of client {}",
                registration.barrier,
                registration.handle
            );
            self.destroy_barrier(capture, registration).await?;
        }
        Ok(())
    }

    /// Whether the wall-press model must be off for the current target: it
    /// confirmed that it reports its exits, or it is not the computer behind
    /// the grab edge, which is all the model knows. A target that cannot
    /// report (its capture backend is not running) never confirms and stays
    /// modeled.
    fn wall_model_obsolete(&self) -> bool {
        self.active_client.is_some_and(|target| {
            self.grid.grab_handle != Some(target)
                || self
                    .grid
                    .pending_exit_edges
                    .is_some_and(|p| p.handle == target && p.acked)
        })
    }

    /// The current target can return the cursor neither by reporting (exits
    /// unconfirmed for [`EXIT_ACK_TIMEOUT`]) nor through the wall model.
    fn no_way_back(&self, now: Instant) -> bool {
        self.state == State::Sending
            && self.grid.wall_model_suspended
            // It can't confirm anything while the connection is being restored.
            && self.reliable.active.as_ref().is_none_or(|c| c.connected)
            && self.grid.pending_exit_edges.is_some_and(|p| {
                !p.acked
                    && self.active_client == Some(p.handle)
                    && now.saturating_duration_since(p.since) >= EXIT_ACK_TIMEOUT
            })
    }

    /// The current target can no longer be left towards the host: the
    /// computers that led there are gone (H13).
    fn target_stranded(&self, routable: &dyn Fn(CaptureHandle) -> bool) -> bool {
        match (self.active_client, self.grid.routes.as_ref()) {
            (Some(target), Some(table)) => stranded(table, target, routable),
            _ => false,
        }
    }

    fn suspend_wall_model(&mut self, capture: &mut InputCapture) {
        if self.grid.wall_model_suspended {
            return;
        }
        if let Some(pos) = self.grab_pos() {
            capture.clear_peer_bounds(pos);
            capture.clear_peer_sensitivity(pos);
        }
        log::debug!("wall-press modeling off: the target reports its own exits");
        capture.set_release_threshold(0);
        self.grid.wall_model_suspended = true;
    }

    fn restore_wall_model(&mut self, capture: &mut InputCapture) {
        if std::mem::take(&mut self.grid.wall_model_suspended) {
            capture.set_release_threshold(*self.release_threshold_px.borrow());
        }
    }

    /// Whether `handle` can be routed through right now (data-model E08).
    fn routable(&self, handle: CaptureHandle) -> bool {
        routable_peer(
            handle,
            self.conn.current_session(handle),
            &self.peer_capabilities,
        )
    }

    /// Snapshot of the routable peers, for the synchronous decisions below
    /// (only peers with a consumed Hello can qualify).
    fn routable_set(&self) -> HashSet<CaptureHandle> {
        self.peer_capabilities
            .keys()
            .map(|(handle, _)| *handle)
            .filter(|handle| self.routable(*handle))
            .collect()
    }

    /// Exits to announce to `target` (data-model E09). A target missing
    /// from the table (a legacy manual connection) only gets the side it
    /// was entered from when it is the grab target, and nothing otherwise.
    fn exits_for(
        &self,
        table: &RouteTable,
        target: CaptureHandle,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> ExitSpec {
        exit_spec(table, target, routable).unwrap_or_else(|| ExitSpec {
            report_mask: 0,
            host_side: if self.grid.grab_handle == Some(target) {
                self.grab_pos().map(|pos| from_capture_pos(pos.opposite()))
            } else {
                None
            },
        })
    }

    /// H1, H5, H8: arm the `ExitEdges` of a crossing into `target` under
    /// `serial`, if a route table was received and the target is routable.
    /// Returns the event to send right away; the 100 ms tick resends it.
    fn arm_exit_edges(
        &mut self,
        target: CaptureHandle,
        session: ConnectionSession,
        serial: u32,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> Option<ProtoEvent> {
        self.grid.pending_exit_edges = None;
        let table = self.grid.routes.as_ref()?;
        if !routable(target) {
            return None;
        }
        let pending = PendingExitEdges {
            handle: target,
            session,
            serial,
            rev: self.grid.rev,
            spec: self.exits_for(table, target, routable),
            acked: false,
            since: Instant::now(),
        };
        self.grid.pending_exit_edges = Some(pending);
        Some(pending.event())
    }

    /// H13: a new route table. Bumps `rev`; while a routable target is
    /// being entered or controlled, returns the `ExitEdges` to send when its
    /// exits changed (or when this is the first table of this grab).
    fn apply_routes(
        &mut self,
        table: RouteTable,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> Option<ProtoEvent> {
        self.grid.rev = self.grid.rev.wrapping_add(1);
        self.grid.routes = Some(table);
        let (Some(target), Some(session), Some(serial)) = (
            self.active_client,
            self.active_session,
            self.active_handover_serial,
        ) else {
            return None;
        };
        let current = self
            .grid
            .pending_exit_edges
            .filter(|p| p.handle == target && p.session == session && p.serial == serial);
        let Some(mut pending) = current else {
            return self.arm_exit_edges(target, session, serial, routable);
        };
        let table = self.grid.routes.as_ref()?;
        let spec = self.exits_for(table, target, routable);
        if spec == pending.spec {
            return None;
        }
        pending.rev = self.grid.rev;
        pending.spec = spec;
        pending.acked = false;
        pending.since = Instant::now();
        self.grid.pending_exit_edges = Some(pending);
        Some(pending.event())
    }

    /// `ExitEdgesAck` of the current target for the exact pending pair.
    fn exit_edges_acked(
        &mut self,
        handle: CaptureHandle,
        session: ConnectionSession,
        serial: u32,
        rev: u32,
    ) -> bool {
        match self.grid.pending_exit_edges.as_mut() {
            Some(pending)
                if !pending.acked
                    && pending.handle == handle
                    && pending.session == session
                    && pending.serial == serial
                    && pending.rev == rev =>
            {
                pending.acked = true;
                true
            }
            _ => false,
        }
    }

    /// The unacknowledged `ExitEdges` of the current target, for the tick.
    fn exit_edges_retry(&self) -> Option<(ProtoEvent, CaptureHandle, ConnectionSession)> {
        let pending = self.grid.pending_exit_edges?;
        (!pending.acked
            && self.active_client == Some(pending.handle)
            && self.active_session == Some(pending.session))
        .then(|| (pending.event(), pending.handle, pending.session))
    }

    /// H4 without I/O: the exact pending Enter was acknowledged, so input
    /// may flow and a retarget in progress is complete.
    fn accept_handover_ack(
        &mut self,
        handle: CaptureHandle,
        session: ConnectionSession,
        serial: u32,
        transactional: bool,
    ) -> bool {
        let Some(pending) = self.pending_handover.as_ref() else {
            return false;
        };
        if !pending.accepts_ack(handle, session, serial) || pending.transactional != transactional {
            return false;
        }
        self.pending_handover = None;
        self.state = State::Sending;
        self.grid.hop = None;
        true
    }

    /// Enter `to` under a fresh serial while keeping the local grab: the
    /// shared part of H8 (retarget) and H5 (fall back to the previous
    /// computer). Returns the `HandoverEnter` and, for a routable target,
    /// its `ExitEdges`; both still have to be sent.
    fn enter_next(
        &mut self,
        to: CaptureHandle,
        session: ConnectionSession,
        entry: roamkey_ipc::Position,
        fraction: f32,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> (ProtoEvent, Option<ProtoEvent>) {
        self.active_client = Some(to);
        self.active_session = Some(session);
        let serial = self.allocate_handover_serial();
        self.active_handover_serial = Some(serial);
        self.modeling_disabled_for = None;
        let command_as_ctrl = cfg!(target_os = "macos") && self.command_as_ctrl(to);
        self.command_ctrl_mapper.reset(command_as_ctrl);
        self.queue_for_next(to, session, serial, command_as_ctrl);
        let enter = ProtoEvent::HandoverEnter {
            serial,
            pos: ipc_to_proto_pos(entry),
            cross_fraction: Some(fraction),
        };
        self.pending_handover = Some(PendingHandover {
            handle: to,
            session,
            serial,
            enter: enter.clone(),
            legacy_cursor: None,
            transactional: true,
            since: Instant::now(),
        });
        self.state = State::WaitingForAck;
        let exits = self.arm_exit_edges(to, session, serial, routable);
        // Service marks the computer as entered (002 data gate, T13) and
        // tracks the capture target from this.
        self.event_tx
            .send(ICaptureEvent::ClientEntered(to))
            .expect("channel closed");
        (enter, exits)
    }

    /// Whether input for `handle` is numbered and confirmed (L7-01).
    fn is_reliable(&self, handle: CaptureHandle, session: ConnectionSession) -> bool {
        const NEEDED: u32 =
            CAP_ATOMIC_HANDOVER | CAP_TRANSACTIONAL_HANDOVER | CAP_RELIABLE_INPUT_V1;
        self.peer_capabilities
            .get(&(handle, session))
            .is_some_and(|capabilities| capabilities & NEEDED == NEEDED)
    }

    fn reliable_control(
        &self,
        handle: CaptureHandle,
        session: ConnectionSession,
        serial: u32,
        command_as_ctrl: bool,
    ) -> Option<ReliableControl> {
        self.is_reliable(handle, session).then(|| {
            ReliableControl::new(
                handle,
                session,
                serial,
                self.conn.peer_fingerprint(handle),
                command_as_ctrl,
                Instant::now(),
            )
        })
    }

    /// Give the input waiting for the computer being entered to the queue its
    /// version needs.
    fn queue_for_next(
        &mut self,
        to: CaptureHandle,
        session: ConnectionSession,
        serial: u32,
        command_as_ctrl: bool,
    ) {
        let mut waiting = std::mem::take(&mut self.reliable.carried);
        waiting.extend(self.pending_input.events.drain(..));
        self.reliable.active = self.reliable_control(to, session, serial, command_as_ctrl);
        for event in waiting {
            match self.reliable.active.as_mut() {
                Some(control) => {
                    control.push(&event, Instant::now());
                }
                None => {
                    if !self.pending_input.push(event) {
                        log::warn!("too much input waiting for client {to}; dropping the rest");
                        break;
                    }
                }
            }
        }
    }

    /// H8 without I/O, after the previous target was left: switch to `to`,
    /// queue the held keys and modifiers for it and start the hop.
    #[allow(clippy::too_many_arguments)]
    fn enter_retarget(
        &mut self,
        prev: (CaptureHandle, ConnectionSession),
        to: (CaptureHandle, ConnectionSession),
        side: roamkey_ipc::Position,
        entry: roamkey_ipc::Position,
        fraction: f32,
        pressed_keys: &[scancode::Linux],
        now: Instant,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> (ProtoEvent, Option<ProtoEvent>) {
        self.pending_input.clear();
        for event in retarget_queue(pressed_keys, self.grid.last_modifiers.as_ref()) {
            // At most every key plus one snapshot: far below the bound.
            let _ = self.pending_input.push(event);
        }
        let entered = self.enter_next(to.0, to.1, entry, fraction, routable);
        self.grid.hop = Some(HopCtx::new(prev.0, prev.1, to.0, side, fraction, now));
        entered
    }

    /// H5 without I/O, after the failed target was left: cool it down and
    /// re-enter the previous computer where the cursor left it, keeping the
    /// queued input.
    #[allow(clippy::too_many_arguments)]
    fn enter_fallback(
        &mut self,
        cool: (CaptureHandle, Instant),
        prev: (CaptureHandle, ConnectionSession),
        entry: roamkey_ipc::Position,
        fraction: f32,
        next: HopCtx,
        routable: &dyn Fn(CaptureHandle) -> bool,
    ) -> (ProtoEvent, Option<ProtoEvent>) {
        self.grid.cooldown.insert(cool.0, cool.1);
        let entered = self.enter_next(prev.0, prev.1, entry, fraction, routable);
        self.grid.hop = Some(next);
        entered
    }

    /// Drop all per-grab multi-hop state once the local grab is over.
    fn end_grab(&mut self) {
        self.grid.grab_handle = None;
        self.grid.grab_barrier = None;
        self.grid.hop = None;
        self.grid.pending_exit_edges = None;
        self.grid.peer_pressed_buttons.clear();
        self.grid.last_modifiers = None;
    }

    /// A send to, or the session of, the computer being entered during a
    /// retarget failed (H5, H6).
    fn hop_in_flight_for(&self, handle: CaptureHandle, session: ConnectionSession) -> bool {
        self.grid.hop.is_some()
            && self.state == State::WaitingForAck
            && self.active_client == Some(handle)
            && self.active_session == Some(session)
    }

    /// Whether a peer is inside its retarget cooldown at `now`.
    fn cooling(&self, handle: CaptureHandle, now: Instant) -> bool {
        self.grid
            .cooldown
            .get(&handle)
            .is_some_and(|until| now < *until)
    }

    fn crossing_modifier_held(
        &self,
        capture: &InputCapture,
        modifier: CrossingModifier,
        event: &CaptureEvent,
    ) -> bool {
        crossing_modifier_keys(modifier)
            .iter()
            .any(|key| capture.keys_pressed(&[*key]))
            || event_has_crossing_modifier(event, modifier)
    }

    fn scoped_input(&self, event: Event) -> ProtoEvent {
        match self.active_handover_serial {
            Some(serial) => ProtoEvent::HandoverInput { serial, event },
            None => ProtoEvent::Input(event),
        }
    }

    fn modeling_is_enabled(&self, handle: CaptureHandle, session: ConnectionSession) -> bool {
        !self
            .modeling_disabled_for
            .is_some_and(|(peer, generation, _)| peer == handle && generation == session)
    }

    async fn flush_pending_input(
        &mut self,
        handle: CaptureHandle,
        session: ConnectionSession,
    ) -> bool {
        while let Some((event, mapper_before)) =
            self.pending_input.pop_mapped(&mut self.command_ctrl_mapper)
        {
            let wire_event = self.scoped_input(event.clone());
            match self.conn.send_on_session(wire_event, handle, session).await {
                Ok(()) => {
                    update_peer_pressed_keys(&mut self.peer_pressed_keys, &event);
                    update_peer_pressed_buttons(&mut self.grid.peer_pressed_buttons, &event);
                }
                Err(e) => {
                    self.command_ctrl_mapper = mapper_before;
                    log::warn!("failed to flush input queued before Ack for client {handle}: {e}");
                    return false;
                }
            }
        }
        true
    }

    async fn retry_pending_leaves(&mut self) {
        let retries: Vec<_> = self.pending_leaves.values().copied().collect();
        for pending in retries {
            if let Err(e) = self
                .conn
                .send_on_session(
                    ProtoEvent::HandoverLeave {
                        serial: pending.serial,
                        mode: pending.mode,
                    },
                    pending.handle,
                    pending.session,
                )
                .await
            {
                log::warn!(
                    "leave {} retry for client {} session {} failed: {e}",
                    pending.serial,
                    pending.handle,
                    pending.session
                );
                self.pending_leaves.remove(&pending.key());
            }
        }
    }

    /// Retransmit the exact transaction selected at Begin. The event is never
    /// rebuilt from mutable cursor/topology state: a lost first datagram or
    /// Ack therefore repeats the same serial and landing point, which the
    /// receiver can safely deduplicate.
    async fn retry_pending_handover(&self) -> bool {
        let Some(pending) = self.pending_handover.clone() else {
            return true;
        };
        if let Err(e) = self
            .conn
            .send_on_session(pending.enter, pending.handle, pending.session)
            .await
        {
            log::warn!(
                "handover {} retry for client {} session {} failed: {e}",
                pending.serial,
                pending.handle,
                pending.session
            );
            return false;
        }
        if let Some(cursor) = pending.legacy_cursor {
            if let Err(e) = self
                .conn
                .send_on_session(cursor, pending.handle, pending.session)
                .await
            {
                log::warn!(
                    "legacy CursorPos retry for client {} session {} failed: {e}",
                    pending.handle,
                    pending.session
                );
                return false;
            }
        }
        true
    }

    async fn complete_handover_ack(
        &mut self,
        capture: &mut InputCapture,
        handle: CaptureHandle,
        session: ConnectionSession,
        serial: u32,
        warp: Option<HandoverWarpStatus>,
    ) -> Result<bool, CaptureError> {
        if !self.accept_handover_ack(handle, session, serial, warp.is_some()) {
            return Ok(false);
        }

        if warp == Some(HandoverWarpStatus::Unsupported) {
            // Geometry is kept per grab edge, which only describes the
            // computer entered through it.
            if self.grid.grab_handle == Some(handle) {
                if let Some(pos) = self.grab_pos() {
                    capture.clear_peer_bounds(pos);
                    capture.clear_peer_sensitivity(pos);
                }
            }
            self.modeling_disabled_for = Some((handle, session, serial));
            log::info!(
                "client {handle} session {session} cannot warp; disabling synchronized cursor modeling for handover {serial}"
            );
        }

        log::info!("client {handle} session {session} acknowledged handover {serial}");
        if let Some(control) = self.reliable.active.as_mut() {
            let buttons = &mut self.grid.peer_pressed_buttons;
            control.entered(Instant::now(), |event| {
                update_peer_pressed_buttons(buttons, event);
            });
        }
        // Flush before returning to select so no live input can overtake the
        // snapshot/keystrokes captured in the Enter/Ack window.
        else if !self.flush_pending_input(handle, session).await {
            self.clear_failed_session(handle, session);
            capture.release().await?;
        }
        #[cfg(any(target_os = "macos", windows))]
        if let Some(files) = self.pending_drop.take() {
            self.deliver_drop(handle, files);
        }
        Ok(true)
    }

    fn allocate_handover_serial(&mut self) -> u32 {
        self.next_handover_serial = self.next_handover_serial.wrapping_add(1);
        if self.next_handover_serial == 0 {
            self.next_handover_serial = 1;
        }
        self.next_handover_serial
    }

    async fn run(mut self) {
        loop {
            if let Err(e) = self.do_capture().await {
                log::warn!("input capture exited: {e}");
            }
            loop {
                self.drive_departing(None, Instant::now()).await;
                let wakeup = self.reliable.next_wakeup();
                tokio::select! {
                    r = self.request_rx.recv() => match r.expect("channel closed") {
                        CaptureRequest::Reenable => break,
                        CaptureRequest::Create(h, p, t, command_as_ctrl, crossing_modifier) => {
                            self.add_capture(h, p, t, command_as_ctrl, crossing_modifier);
                        }
                        CaptureRequest::Destroy(h) => {
                            // No backend, so no grab: nothing can be deferred.
                            self.remove_capture(h);
                        }
                        CaptureRequest::PeerRemoved(h) => self.forget_peer(h),
                        CaptureRequest::SetRoutes(table) => {
                            self.apply_routes(table, &|_| false);
                        }
                        CaptureRequest::SetPeerSettings(handle, settings) => {
                            self.set_peer_settings(handle, settings);
                        }
                        CaptureRequest::ReleaseForHandover(completion) => {
                            // No live capture backend means there is no local
                            // grab to order before the receiver's warp.
                            let _ = completion.send(true);
                        }
                        CaptureRequest::SetReleaseBind(bind) => {
                            self.release_bind.borrow_mut().clone_from(&bind);
                        }
                        CaptureRequest::SetReleaseThreshold(threshold) => {
                            *self.release_threshold_px.borrow_mut() = threshold;
                        }
                        CaptureRequest::SetCommandAsCtrl(handle, enabled) => {
                            self.set_command_as_ctrl(handle, enabled);
                        }
                        CaptureRequest::SetCrossingModifier(handle, modifier) => {
                            self.set_crossing_modifier(handle, modifier);
                        }
                    },
                    event = self.conn.recv() => self.forward_without_backend(event),
                    _ = wait_until(wakeup) => {}
                    _ = self.cancellation_token.cancelled() => {
                        self.finish_departing().await;
                        return;
                    }
                }
            }
        }
    }

    /// Tell Service about an outbound peer's `Hello`.
    fn announce_peer_hello(&self, handle: CaptureHandle, capabilities: u32) {
        for event in [
            ICaptureEvent::PeerCaps {
                handle,
                capabilities,
            },
            ICaptureEvent::PeerCommitUpdated(handle),
        ] {
            self.event_tx.send(event).expect("channel closed");
        }
    }

    /// Connection events while no capture backend runs (e.g. no permission
    /// yet): capabilities, group frames and clipboard do not depend on
    /// capturing input. Everything else belongs to a crossing, and there is
    /// none.
    fn forward_without_backend(&mut self, event: RoamKeyConnectionEvent) {
        if let RoamKeyConnectionEvent::Received { handle, event, .. } = &event {
            if self.reliable.on_event(*handle, event, Instant::now()) {
                return;
            }
        }
        let up = match event {
            RoamKeyConnectionEvent::Disconnected { handle, session } => {
                self.reliable.session_ended(handle, session);
                self.peer_capabilities.remove(&(handle, session));
                self.pending_leaves
                    .retain(|(peer, generation, _), _| *peer != handle || *generation != session);
                ICaptureEvent::PeerCommitUpdated(handle)
            }
            RoamKeyConnectionEvent::Received {
                handle,
                addr,
                session,
                event,
            } => match event {
                ProtoEvent::Hello { capabilities, .. } => {
                    self.peer_capabilities
                        .retain(|(peer, generation), _| *peer != handle || *generation == session);
                    self.peer_capabilities
                        .insert((handle, session), capabilities);
                    self.resume_departing(handle, session);
                    return self.announce_peer_hello(handle, capabilities);
                }
                msg @ (ProtoEvent::GroupLayout(_)
                | ProtoEvent::GroupControl(_)
                | ProtoEvent::UpdateOrder(_)
                | ProtoEvent::UpdateReport(_)) => ICaptureEvent::Group { handle, msg },
                ProtoEvent::Clipboard {
                    from_fingerprint,
                    content,
                } => ICaptureEvent::ClientClipboard {
                    handle,
                    addr,
                    from_fingerprint,
                    content,
                },
                _ => return,
            },
        };
        self.event_tx.send(up).expect("channel closed");
    }

    async fn do_capture(&mut self) -> Result<(), InputCaptureError> {
        /* allow cancelling capture request */
        let created = InputCapture::new(self.backend);
        let cancelled = self.cancellation_token.clone();
        let created = self.deliver_during(async {
            tokio::select! {
                r = created => Some(r),
                _ = cancelled.cancelled() => None,
            }
        });
        let Some(capture) = created.await else {
            return Ok(());
        };
        let mut capture = capture?;

        let _capture_guard = DropGuard::new(
            self.event_tx.clone(),
            ICaptureEvent::CaptureEnabled,
            ICaptureEvent::CaptureDisabled,
        );

        /* create barriers for active clients */
        let r = self.create_captures(&mut capture).await;
        if let Err(e) = r {
            capture.terminate().await?;
            return Err(e.into());
        }

        // Push the configured auto-release threshold to the freshly
        // created InputCapture. The wall-press detection is
        // cross-platform — every backend benefits.
        capture.set_release_threshold(*self.release_threshold_px.borrow());

        let r = self.do_capture_session(&mut capture).await;

        // Any backend/session exit ends the remote-control interval,
        // including cancellation and capture errors that bypass the
        // ordinary release paths below. Complete peer cleanup while the
        // transport and backend are still alive: otherwise keepalive traffic
        // can leave the receiver holding wire-visible keys indefinitely even
        // though this capture stream has already ended.
        self.stop_user_activity();
        let cleanup_result = if self.active_client.is_some() {
            log::warn!("capture session exited while forwarding; releasing peer and local grab");
            self.release_capture(&mut capture).await
        } else {
            Ok(())
        };
        self.collect_trailing(&mut capture).await;

        // FIXME replace with async drop when stabilized
        let terminate_result = self.deliver_during(capture.terminate()).await;
        // The backend and every barrier in it are gone; a restart creates
        // the registered barriers afresh.
        self.end_grab();
        self.grid.deferred_destroy.clear();
        self.grid.report_only.clear();
        self.grid.wall_model_suspended = false;

        // Preserve the original stream/session error as the primary failure,
        // but never skip cleanup or backend termination while doing so.
        if let Err(error) = r {
            if let Err(cleanup_error) = cleanup_result {
                log::warn!("capture cleanup after session error also failed: {cleanup_error}");
            }
            if let Err(terminate_error) = terminate_result {
                log::warn!(
                    "capture termination after session error also failed: {terminate_error}"
                );
            }
            return Err(error);
        }
        cleanup_result?;
        terminate_result?;
        Ok(())
    }

    async fn create_captures(&mut self, capture: &mut InputCapture) -> Result<(), CaptureError> {
        let captures = self.captures.clone();
        for registration in &captures {
            tokio::select! {
                r = capture.create(registration.barrier, registration.pos) => r?,
                _ = self.cancellation_token.cancelled() => return Ok(()),
            }
        }
        let positions = captures
            .iter()
            .map(|registration| registration.pos)
            .collect::<HashSet<_>>();
        for pos in positions {
            capture
                .set_crossing_modifier(pos, self.crossing_modifier_at(pos))
                .await?;
            self.sync_report_only(capture, pos).await;
        }
        Ok(())
    }

    async fn do_capture_session(
        &mut self,
        capture: &mut InputCapture,
    ) -> Result<(), InputCaptureError> {
        // A screen saver can have a shorter idle delay than display
        // sleep. Refresh the macOS user-activity assertion often
        // enough to cover either while capture remains on a peer.
        let mut user_activity_tick = tokio::time::interval(Duration::from_secs(30));
        user_activity_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut lock_recovery_tick = tokio::time::interval(Duration::from_secs(2));
        lock_recovery_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        #[cfg(any(target_os = "macos", windows))]
        let mut preview = crate::file_transfer::drag::Preview::default();
        let mut handover_retry_tick = tokio::time::interval(Duration::from_millis(100));
        handover_retry_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        #[cfg(target_os = "macos")]
        let mut diagnostics =
            log::log_enabled!(target: input_capture::macos_diagnostics::TARGET, log::Level::Debug)
                .then(input_capture::macos_diagnostics::Sampler::default);

        loop {
            let now = Instant::now();
            #[cfg(target_os = "macos")]
            if let Some(sample) = diagnostics
                .as_mut()
                .and_then(|d| d.sample(now, self.active_handover_serial))
            {
                let progress = self
                    .reliable
                    .active
                    .as_ref()
                    .map(|c| c.queue.key_progress());
                log::debug!(target: input_capture::macos_diagnostics::TARGET,
                    "{sample} client={:?} session={:?} state={:?} key_progress={progress:?}",
                    self.active_client, self.active_session, self.state);
            }
            self.drive_active(capture, now).await?;
            self.drive_departing(Some(capture), now).await;
            let wakeup = self.reliable.next_wakeup();
            // Every release path ends the grab; tear down what waited for it.
            self.after_grab_ended(capture).await?;
            if self.wall_model_obsolete() {
                self.suspend_wall_model(capture);
            }
            tokio::select! {
                _ = user_activity_tick.tick() => self.pulse_user_activity(),
                _ = wait_until(wakeup) => {}
                _ = lock_recovery_tick.tick() => {
                    self.retry_lock_recovery().await;
                },
                _ = handover_retry_tick.tick() => {
                    #[cfg(any(target_os = "macos", windows))]
                    if let Some(image) = input_capture::file_drag::preview() {
                        match (self.active_client, self.active_session, self.active_handover_serial) {
                            (None, _, _) => preview.show(&image),
                            (Some(handle), Some(session), Some(serial)) if self.state == State::Sending
                                && self.conn.may_send_drag(handle) => {
                                preview.hide();
                                let caps = self.peer_capabilities.get(&(handle, session)).copied().unwrap_or(0);
                                if let Some(event) = crate::file_transfer::drag::hover_event(serial, caps, image) {
                                    let _ = self.conn.send_on_session(event, handle, session).await;
                                }
                            }
                            _ => preview.hide(),
                        }
                    } else {
                        preview.hide();
                    }
                    if self.state == State::WaitingForAck && self.grid.hop.is_some() {
                        // H5/H6: the retarget's acknowledgement deadline.
                        self.advance_hop(capture, false).await?;
                    }
                    if self.entry_unanswered(Instant::now()) {
                        self.give_up_entry(capture).await?;
                    }
                    if self.state == State::WaitingForAck
                        && self.pending_handover.is_some()
                        && !self.retry_pending_handover().await
                    {
                        let failed = self.pending_handover.as_ref().map(|pending| {
                            (pending.handle, pending.session)
                        });
                        if failed.is_some_and(|(handle, session)| self.hop_in_flight_for(handle, session)) {
                            self.advance_hop(capture, true).await?;
                        } else {
                            if let Some((handle, session)) = failed {
                                self.clear_failed_session(handle, session);
                            }
                            capture.release().await?;
                        }
                    }
                    if self.no_way_back(Instant::now()) {
                        if let Some(target) = self.active_client {
                            log::warn!(
                                "releasing capture: client {target} does not confirm its exits"
                            );
                            self.grid
                                .cooldown
                                .insert(target, Instant::now() + HOP_COOLDOWN);
                        }
                        self.release_capture(capture).await?;
                    }
                    self.retry_pending_exit_edges().await;
                    self.retry_pending_leaves().await;
                },
                event = capture.next() => match event {
                    Some(event) => {
                        let event = event?;
                        #[cfg(any(target_os = "macos", windows))]
                        if matches!(event.1, CaptureEvent::FileDrop { .. } | CaptureEvent::Begin { .. }
                            | CaptureEvent::AutoRelease | CaptureEvent::HostInputState(_)) {
                            preview.hide();
                        }
                        self.handle_capture_event(capture, event).await?;
                    },
                    None => return Ok(()),
                },
                connection_event = self.conn.recv() => {
                    let (handle, session, event) = match connection_event {
                        RoamKeyConnectionEvent::Received {
                            handle,
                            addr,
                            event: ProtoEvent::Clipboard { from_fingerprint, content },
                            ..
                        } => {
                            // Clipboard is independent of who owns input, so
                            // hand it up before the active-client filter.
                            self.event_tx
                                .send(ICaptureEvent::ClientClipboard {
                                    handle,
                                    addr,
                                    from_fingerprint,
                                    content,
                                })
                                .expect("channel closed");
                            continue;
                        }
                        RoamKeyConnectionEvent::Received { handle, session, event, .. } => {
                            (handle, session, event)
                        }
                        RoamKeyConnectionEvent::Disconnected { handle, session } => {
                            self.reliable.session_ended(handle, session);
                            self.peer_capabilities.remove(&(handle, session));
                            #[cfg(any(target_os = "macos", windows))]
                            self.settled_returns.remove(&(handle, session));
                            // The connect side cleared the peer's commit and
                            // file-transfer support; let Service push the
                            // updated client state to the GUI.
                            let _ = self.event_tx.send(ICaptureEvent::PeerCommitUpdated(handle));
                            self.pending_leaves.retain(|_, pending| {
                                pending.handle != handle || pending.session != session
                            });
                            if self.outlives_connection(handle, session) {
                                // L7-09: keep the grab and the queue. The next
                                // round notices the loss and dials again.
                                continue;
                            }
                            if self
                                .modeling_disabled_for
                                .is_some_and(|(peer, generation, _)| {
                                    peer == handle && generation == session
                                })
                            {
                                self.modeling_disabled_for = None;
                            }
                            if self.hop_in_flight_for(handle, session) {
                                // H5/H6: nothing left to clean up on it.
                                log::info!("client {handle} disconnected while being entered");
                                self.active_session = None;
                                self.advance_hop(capture, true).await?;
                            } else if self.clear_failed_session(handle, session) {
                                log::info!(
                                    "releasing capture: active client {handle} disconnected"
                                );
                                capture.release().await?;
                            }
                            continue;
                        }
                    };
                    let now = Instant::now();
                    if self.reliable.on_event(handle, &event, now) {
                        continue;
                    }
                    if let ProtoEvent::OwnershipLost { serial } = event {
                        if self.reliable.active.as_ref().is_some_and(|c| c.is(handle, serial)) {
                            log::warn!(
                                "client {handle} lost ownership of handover {serial}; releasing capture"
                            );
                            self.abandon_active(capture, Ending::Silent).await?;
                            continue;
                        }
                    }
                    if !accepts_peer_event(self.active_client, handle, &event) {
                        // Capture events belong to the active client, but
                        // connection and recovery control-plane events can
                        // arrive from the retained recovery peer.
                        continue
                    }

                    match event {
                        ProtoEvent::Ack(serial) => {
                            let completed = self.state == State::WaitingForAck
                                && self.active_client == Some(handle)
                                && self.active_session == Some(session)
                                && self
                                    .complete_handover_ack(
                                        capture,
                                        handle,
                                        session,
                                        serial,
                                        None,
                                    )
                                    .await?;
                            if !completed {
                                log::debug!(
                                    "ignoring stale/mismatched Ack({serial}) from client {handle} session {session}"
                                );
                            }
                        }
                        ProtoEvent::HandoverAck { serial, warp } => {
                            let completed = self.state == State::WaitingForAck
                                && self.active_client == Some(handle)
                                && self.active_session == Some(session)
                                && self
                                    .complete_handover_ack(
                                        capture,
                                        handle,
                                        session,
                                        serial,
                                        Some(warp),
                                    )
                                    .await?;
                            if !completed {
                                log::debug!(
                                    "ignoring stale/mismatched HandoverAck({serial}) from client {handle} session {session}"
                                );
                            }
                        }
                        ProtoEvent::HandoverLeaveAck { serial } => {
                            let was_pending = self
                                .pending_leaves
                                .remove(&(handle, session, serial))
                                .is_some();
                            if was_pending {
                                log::debug!(
                                    "client {handle} session {session} acknowledged leave {serial}"
                                );
                            }
                        }
                        ProtoEvent::OwnershipLost { serial }
                            if self.active_client == Some(handle)
                                && self.active_session == Some(session)
                                && self.active_handover_serial == Some(serial) =>
                        {
                            log::warn!(
                                "client {handle} session {session} lost ownership of handover {serial}; releasing capture"
                            );
                            self.release_capture(capture).await?;
                        }
                        ProtoEvent::OwnershipLost { serial } => {
                            log::debug!(
                                "ignoring ownership loss for stale handover {serial} from client {handle} session {session}"
                            );
                        }
                        ProtoEvent::HostInputStateAck { state, generation }
                            if completes_lock_recovery(
                                self.host_input_state,
                                self.host_input_generation,
                                self.lock_recovery_clients.contains(&handle),
                                state,
                                generation,
                            ) =>
                        {
                            // Keep the recovery target through Locked so it
                            // can receive a later Unlocked. Clear it only after
                            // the receiver explicitly confirms that it removed
                            // its locked-input gate.
                            log::info!(
                                "client {handle} acknowledged host-input recovery completion"
                            );
                            self.lock_recovery_clients.remove(&handle);
                        }
                        ProtoEvent::HostInputStateAck { .. } => {}
                        // A legacy Leave(0), or any future mode this
                        // receiver doesn't understand, retains the
                        // handover behavior: skip the host warp because
                        // the peer's Enter+CursorPos may be racing it on
                        // the shared cursor. A new peer can explicitly
                        // report a one-way EnterOnly return with
                        // LEAVE_RELEASE_ONLY; no CursorPos will follow, so
                        // the modeled host warp must be applied.
                        ProtoEvent::Leave(mode) if self.active_handover_serial.is_none() => {
                            if mode == LEAVE_RELEASE_ONLY {
                                log::info!(
                                    "releasing capture: peer returned through a release-only edge"
                                );
                                self.release_capture(capture).await?;
                            } else {
                                if mode != LEAVE_HANDOVER {
                                    log::debug!(
                                        "unknown Leave mode {mode}; treating it as a legacy handover"
                                    );
                                }
                                log::info!("releasing capture: peer is taking over");
                                self.release_capture_handover(capture).await?;
                            }
                        },
                        ProtoEvent::Leave(mode) => {
                            log::debug!(
                                "ignoring unscoped Leave({mode}) during transactional handover"
                            );
                        }
                        ProtoEvent::FileReturn { serial, .. } | ProtoEvent::FilePreview { serial, return_offer: Some(_), .. } => {
                            #[cfg(any(target_os = "macos", windows))]
                            if let Some(caps) = self
                                .peer_capabilities
                                .get(&(handle, session))
                                .copied()
                                .filter(|c| c & roamkey_proto::CAP_FILE_DRAG_V1 != 0)
                            {
                                let returned = match event {
                                    ProtoEvent::FileReturn { offer_id, .. } => Some((offer_id, None)),
                                    ProtoEvent::FilePreview { return_offer: Some(id), preview, .. }
                                        if caps & roamkey_proto::CAP_DRAG_PREVIEW_V1 != 0 => {
                                            Some((id.get(), Some(preview)))
                                        }
                                    _ => None,
                                };
                                let owns_capture = self.active_client == Some(handle)
                                    && self.active_session == Some(session)
                                    && self.active_handover_serial == Some(serial);
                                let outcome = self.settle_file_return(
                                    (handle, session, serial),
                                    self.conn.may_receive_drag(handle),
                                    |pos| {
                                        returned.is_some_and(|(offer_id, image)| {
                                            input_capture::file_drag::arm_return(
                                                pos, handle, session, offer_id, image,
                                            )
                                        })
                                    },
                                );
                                if let FileReturnOutcome::Lost(reason) = outcome {
                                    log::warn!("files returned by client {handle} are lost: {reason}");
                                    crate::file_transfer::notify_return_lost();
                                }
                                if owns_capture {
                                    self.release_capture(capture).await?;
                                }
                            }
                            let _ = self.conn.send_on_session(
                                ProtoEvent::HandoverLeaveAck { serial }, handle, session,
                            ).await;
                        }
                        ProtoEvent::HandoverLeave { serial, mode } => {
                            let owns_capture = self.active_client == Some(handle)
                                && self.active_session == Some(session)
                                && self.active_handover_serial == Some(serial);
                            if owns_capture {
                                if mode == LEAVE_RELEASE_ONLY {
                                    log::info!(
                                        "releasing capture: peer returned through a transactional release-only edge"
                                    );
                                    self.release_capture(capture).await?;
                                } else {
                                    if mode != LEAVE_HANDOVER {
                                        log::debug!(
                                            "unknown transactional Leave mode {mode}; treating it as a handover"
                                        );
                                    }
                                    log::info!(
                                        "releasing capture: peer is taking over handover {serial}"
                                    );
                                    self.release_capture_handover(capture).await?;
                                }
                            } else {
                                log::debug!(
                                    "acknowledging stale transactional Leave({serial}) without releasing current capture"
                                );
                            }
                            if let Err(e) = self
                                .conn
                                .send_on_session(
                                    ProtoEvent::HandoverLeaveAck { serial },
                                    handle,
                                    session,
                                )
                                .await
                            {
                                log::debug!(
                                    "failed to acknowledge transactional Leave({serial}): {e}"
                                );
                            }
                        }
                        // Peer reported its display geometry — cache it
                        // so the wall-press model has a real upper
                        // clamp on virtual_pos for this position.
                        ProtoEvent::Bounds { width, height }
                            if self.geometry_applies(handle, session) =>
                        {
                            if let Some(pos) = self.grab_pos() {
                                capture.set_peer_bounds(pos, width, height);
                            }
                        }
                        // Current peers also report every real display
                        // rectangle. Bounds remains the fallback for older
                        // versions; topology keeps the modeled cursor out of
                        // empty space in stepped multi-monitor layouts.
                        ProtoEvent::DisplayLayout {
                            epoch,
                            generation,
                            layout,
                            ..
                        } if self.geometry_applies(handle, session) => {
                            if let Some(pos) = self.grab_pos() {
                                capture.set_peer_layout(pos, epoch, generation, layout);
                            }
                        }
                        // Peer reported its per-pair receive-side
                        // sensitivity multiplier — feed it into the
                        // wall-press model so its delta accumulator
                        // tracks the receiver's actual cursor advance.
                        // Without this, a sub-1.0 multiplier on the
                        // receiver makes the host's auto-release model
                        // fire before the cursor reaches the wall.
                        ProtoEvent::ReceiverSensitivity { mouse_sensitivity }
                            if self.geometry_applies(handle, session) =>
                        {
                            if let Some(pos) = self.grab_pos() {
                                capture.set_peer_sensitivity(pos, mouse_sensitivity);
                            }
                        }
                        // Peer's commit hash arrived on the outgoing
                        // DTLS connection. The connect-side
                        // receive_loop already wrote it to
                        // `client_manager`; bubble up to Service so
                        // the GUI's version-status row refreshes.
                        ProtoEvent::Hello { capabilities, .. } => {
                            self.peer_capabilities.retain(|(peer, generation), _| {
                                *peer != handle || *generation == session
                            });
                            self.peer_capabilities
                                .insert((handle, session), capabilities);
                            self.resume_departing(handle, session);
                            self.resume_active(handle, session);
                            // Same-handle reconnects supersede the old DTLS
                            // generation. Their stale Disconnect is filtered
                            // at the transport, so the new Hello is also the
                            // authoritative signal to release any old grab.
                            if self.active_client == Some(handle)
                                && self.active_session.is_some_and(|active| active != session)
                            {
                                log::info!(
                                    "releasing capture: client {handle} replaced session {:?} with {session}",
                                    self.active_session
                                );
                                let old_session = self.active_session.expect("checked above");
                                if self.hop_in_flight_for(handle, old_session) {
                                    self.active_session = None;
                                    self.advance_hop(capture, true).await?;
                                } else {
                                    self.clear_failed_session(handle, old_session);
                                    capture.release().await?;
                                }
                            }
                            self.announce_peer_hello(handle, capabilities);
                            let _ = self.retry_lock_recovery_for(handle).await;
                        }
                        ProtoEvent::EdgeExit { serial, side, fraction } => {
                            self.handle_edge_exit(capture, (handle, session, serial), side, fraction)
                                .await?;
                        }
                        ProtoEvent::ExitEdgesAck { serial, rev }
                            if self.exit_edges_acked(handle, session, serial, rev) =>
                        {
                            log::debug!(
                                "client {handle} session {session} acknowledged exits {serial} rev {rev}"
                            );
                        }
                        // H15: group frames go up whoever is being controlled.
                        msg @ (ProtoEvent::GroupLayout(_)
                        | ProtoEvent::GroupControl(_)
                        | ProtoEvent::UpdateOrder(_)
                        | ProtoEvent::UpdateReport(_)) => {
                            self.event_tx
                                .send(ICaptureEvent::Group { handle, msg })
                                .expect("channel closed");
                        }
                        _ => {}
                    }
                },
                e = self.request_rx.recv() => match e.expect("channel closed") {
                    CaptureRequest::Reenable => {
                        // Capture is already running, so there is
                        // nothing to restart — but "re-enable" is also
                        // the action reached for when a peer came back
                        // from sleep and input still isn't flowing.
                        // A session that outlived its peer still holds
                        // the compositor's pointer lock, which pins the
                        // local cursor and stops focus following the
                        // mouse. Tear it down here so the one action
                        // that brings the keyboard back hands the mouse
                        // back with it.
                        log::info!("releasing capture: re-enable requested while active");
                        self.release_capture(capture).await?;
                    },
                    CaptureRequest::ReleaseForHandover(completion) => {
                        let result = self.release_capture_handover(capture).await;
                        let _ = completion.send(result.is_ok());
                        result?;
                    },
                    CaptureRequest::Create(h, p, t, command_as_ctrl, crossing_modifier) => {
                        let barrier = self.add_capture(h, p, t, command_as_ctrl, crossing_modifier);
                        capture.create(barrier, p).await?;
                        capture
                            .set_crossing_modifier(p, self.crossing_modifier_at(p))
                            .await?;
                        self.sync_report_only(capture, p).await;
                    }
                    CaptureRequest::Destroy(h) => {
                        // Only the barriers go; an ongoing capture continues
                        // (PeerRemoved releases). The grabbing barrier is torn
                        // down once the grab ends.
                        for registration in self.remove_capture(h) {
                            self.destroy_barrier(capture, registration).await?;
                        }
                    }
                    CaptureRequest::PeerRemoved(h) => {
                        self.forget_peer(h);
                        if self.active_client == Some(h) {
                            // Finish the complete sender-side session; the
                            // grabbing barrier, if already destroyed, still
                            // routes the backend's events until then.
                            log::info!(
                                "releasing capture: active client {h} is being removed"
                            );
                            self.release_capture(capture).await?;
                            self.reliable.forget(h);
                        }
                    }
                    CaptureRequest::SetRoutes(table) => {
                        let routable = self.routable_set();
                        let exits = self.apply_routes(table, &|h| routable.contains(&h));
                        if self.target_stranded(&|h| routable.contains(&h)) {
                            log::info!(
                                "releasing capture: no way back from the controlled computer any more"
                            );
                            self.release_capture(capture).await?;
                        } else if let Some(event) = exits {
                            self.send_exit_edges(event).await;
                        }
                    }
                    CaptureRequest::SetPeerSettings(handle, settings) => {
                        self.set_peer_settings(handle, settings);
                        for pos in self.positions_of(handle) {
                            capture
                                .set_crossing_modifier(pos, self.crossing_modifier_at(pos))
                                .await?;
                        }
                    }
                    CaptureRequest::SetReleaseBind(bind) => {
                        self.release_bind.borrow_mut().clone_from(&bind);
                    }
                    CaptureRequest::SetReleaseThreshold(threshold) => {
                        *self.release_threshold_px.borrow_mut() = threshold;
                        // A suspended model picks the new value up when the
                        // grab ends.
                        if !self.grid.wall_model_suspended {
                            capture.set_release_threshold(threshold);
                        }
                    }
                    CaptureRequest::SetCommandAsCtrl(handle, enabled) => {
                        self.set_command_as_ctrl(handle, enabled);
                    }
                    CaptureRequest::SetCrossingModifier(handle, modifier) => {
                        self.set_crossing_modifier(handle, modifier);
                        for pos in self.positions_of(handle) {
                            capture
                                .set_crossing_modifier(pos, self.crossing_modifier_at(pos))
                                .await?;
                        }
                    }
                },
                _ = self.cancellation_token.cancelled() => break,
            }
        }
        Ok(())
    }

    /// Decide what happens to files the peer of `crossing` handed back. To be
    /// called before the capture is released. `arm` attaches them to the
    /// button held at the given edge; `false` when it is no longer held.
    #[cfg(any(target_os = "macos", windows))]
    fn settle_file_return(
        &mut self,
        crossing: (CaptureHandle, ConnectionSession, u32),
        allowed: bool,
        arm: impl FnOnce(Position) -> bool,
    ) -> FileReturnOutcome {
        let (handle, session, serial) = crossing;
        let last = self.settled_returns.get(&(handle, session));
        // Not after `last`, allowing for serials that wrapped around.
        if last.is_some_and(|last| last.wrapping_sub(serial) <= u32::MAX / 2) {
            return FileReturnOutcome::Repeated;
        }
        self.settled_returns.insert((handle, session), serial);
        if self.active_client != Some(handle)
            || self.active_session != Some(session)
            || self.active_handover_serial != Some(serial)
        {
            return FileReturnOutcome::Lost("it is no longer being controlled");
        }
        if !allowed {
            return FileReturnOutcome::Lost("receiving files from it is turned off");
        }
        // The return drop lands on the grab edge, so only the computer
        // entered through it can carry files back.
        let Some(pos) = self
            .grab_pos()
            .filter(|_| self.grid.grab_handle == Some(handle))
        else {
            return FileReturnOutcome::Lost("it was not entered from this computer");
        };
        if arm(pos) {
            FileReturnOutcome::Armed
        } else {
            FileReturnOutcome::Lost("the button is not held any more")
        }
    }

    #[cfg(any(target_os = "macos", windows))]
    fn deliver_drop(&mut self, handle: CaptureHandle, files: input_capture::file_drag::Files) {
        if self.active_client != Some(handle) {
            return;
        }
        let (Some(session), Some(serial)) = (self.active_session, self.active_handover_serial)
        else {
            return;
        };
        // Its capabilities are not known until it is back.
        if self.reliable.active.as_ref().is_some_and(|c| !c.connected) {
            self.pending_drop = Some(files);
            return;
        }
        if self
            .peer_capabilities
            .get(&(handle, session))
            .is_none_or(|c| c & roamkey_proto::CAP_FILE_DRAG_V1 == 0)
        {
            log::warn!("peer does not support file drag");
            let _ = self
                .event_tx
                .send(ICaptureEvent::FileDragUnsupported(handle));
            return;
        }
        // The files go where the pointer is when they arrive, so the motion
        // before has to be there first: `drive_active` sends them then.
        if self.state == State::WaitingForAck || self.reliable.active.is_some() {
            self.pending_drop = Some(files);
            return;
        }
        let _ = self.event_tx.send(ICaptureEvent::FileDrop {
            files,
            target: DropTarget::Peer(handle, session, serial),
        });
    }

    async fn handle_capture_event(
        &mut self,
        capture: &mut InputCapture,
        event: (BarrierId, CaptureEvent),
    ) -> Result<(), CaptureError> {
        let (barrier, capture_event) = &event;

        if self
            .reliable
            .take_trailing(*barrier, capture_event, Instant::now())
            || matches!(capture_event, CaptureEvent::Stopped)
        {
            return Ok(());
        }

        // Lifecycle events must never wait behind the crossing gate. In
        // particular, a lock or backend release has to relinquish the local
        // grab even if the compositor never delivered a modifier snapshot.
        if matches!(
            capture_event,
            CaptureEvent::HostInputState(_) | CaptureEvent::AutoRelease
        ) {
            self.pending_cross = None;
            return self.handle_accepted_capture_event(capture, event).await;
        }

        let Some(registration) = self.registration(*barrier) else {
            log::debug!("ignoring {capture_event} from removed barrier {barrier}");
            return Ok(());
        };
        let handle = &registration.handle;

        // A controlled computer's report-only edge is handled before the
        // crossing gate: whether a modifier is required is decided by the
        // host for the next computer (data-model 3.2, precondition 5).
        if registration.capture_type == CaptureType::ExitReport {
            match capture_event {
                CaptureEvent::EdgeReport { normalized_cursor } => {
                    self.report_edge(registration, *normalized_cursor);
                    return Ok(());
                }
                CaptureEvent::Begin { .. } if self.is_default_capture_at(registration.pos) => {
                    // The outgoing Default barrier on this edge takes the grab.
                    return Ok(());
                }
                CaptureEvent::Begin {
                    normalized_cursor, ..
                } => {
                    // The backend cannot report only: it grabbed. Report and
                    // hand the cursor straight back where it is.
                    self.pending_cross = None;
                    self.report_edge(registration, *normalized_cursor);
                    return capture.release_no_host_warp().await;
                }
                _ => {}
            }
        }
        if matches!(capture_event, CaptureEvent::EdgeReport { .. }) {
            log::debug!("ignoring edge report on non-report barrier of client {handle}");
            return Ok(());
        }

        // replayed mouse dragging back from the controlled machine to the controller. Even if an outbound
        // connection is also registered on the same screen edge, it must return along the original inbound handover and must not start a reverse handover.
        #[cfg(any(target_os = "macos", windows))]
        if let CaptureEvent::Begin {
            returning_files: Some(paths),
            normalized_cursor,
            ..
        } = capture_event
        {
            self.pending_cross = None;
            if registration.capture_type == CaptureType::EnterOnly
                && self.host_input_state == HostInputState::Unlocked
            {
                let _ = self.event_tx.send(ICaptureEvent::CaptureBegin {
                    handle: *handle,
                    handover: false,
                    normalized_cursor: *normalized_cursor,
                    returning_files: Some(paths.clone()),
                });
            }
            return capture.release().await;
        }

        if let Some(pending) = self.pending_cross.take() {
            // InputCapture broadcasts a same-edge event to both the outgoing
            // Default registration and any incoming EnterOnly registration.
            // Only the gated Default handle consumes its pending decision.
            if pending.barrier != *barrier {
                self.pending_cross = Some(pending);
                return self.handle_accepted_capture_event(capture, event).await;
            }

            let required = self.crossing_modifier(pending.handle);
            let modifier_held = required.is_some_and(|modifier| {
                self.crossing_modifier_held(capture, modifier, capture_event)
            });
            match crossing_gate_decision(required, modifier_held, capture_event) {
                CrossingGateDecision::Accept => {
                    log::debug!("crossing modifier accepted for client {}", pending.handle);
                    self.handle_accepted_capture_event(capture, (pending.barrier, pending.begin))
                        .await?;
                    return self.handle_accepted_capture_event(capture, event).await;
                }
                CrossingGateDecision::Reject => {
                    log::info!(
                        "crossing blocked for client {}: {:?} is not held",
                        pending.handle,
                        required.expect("required modifier checked above")
                    );
                    capture.release().await?;
                    return Ok(());
                }
                CrossingGateDecision::WaitForSnapshot => {}
            }

            // Held-key snapshots are a short sequence of Key events followed
            // by one aggregate Modifiers event. Keep waiting so a non-required
            // modifier sent first cannot incorrectly reject a later match.
            self.pending_cross = Some(pending);
            return Ok(());
        }

        if matches!(capture_event, CaptureEvent::Begin { .. }) {
            if let Some(modifier) = self.crossing_modifier(*handle) {
                if !self.crossing_modifier_held(capture, modifier, capture_event) {
                    log::debug!(
                        "deferring crossing into client {handle} until {modifier:?} state is known"
                    );
                    self.pending_cross = Some(PendingCross {
                        barrier: *barrier,
                        handle: *handle,
                        begin: capture_event.clone(),
                    });
                    return Ok(());
                }
            }
        }

        self.handle_accepted_capture_event(capture, event).await
    }

    async fn handle_accepted_capture_event(
        &mut self,
        capture: &mut InputCapture,
        event: (BarrierId, CaptureEvent),
    ) -> Result<(), CaptureError> {
        let (barrier, event) = event;
        log::trace!("(barrier {barrier}): {event}");

        if let CaptureEvent::HostInputState(state) = &event {
            return self.handle_host_input_state(capture, *state).await;
        }

        // A backend event already queued when the lock transition arrived can
        // race behind the lifecycle notification. Once lock is confirmed,
        // discard every non-lifecycle event until a confirmed unlock; never
        // allow a stale Begin or key event to recreate forwarding.
        if self.host_input_state == HostInputState::Locked {
            log::debug!("discarding capture event while host input is locked");
            capture.release().await?;
            return Ok(());
        }

        let registration = self.registration(barrier);
        #[cfg(any(target_os = "macos", windows))]
        if let CaptureEvent::FileDrop { files, local_point } = event {
            // Every barrier at the edge gets the event; act on it once.
            let returned_here = registration.is_some_and(|r| matches!(&files, input_capture::file_drag::Files::Peer { handle: source, .. } if *source == r.handle));
            if let Some(point) = local_point {
                if returned_here {
                    let _ = self.event_tx.send(ICaptureEvent::FileDrop {
                        files,
                        target: DropTarget::Local(point.0, point.1),
                    });
                }
            } else if Some(barrier) == self.grid.grab_barrier {
                // The drop is seen on the grab edge but belongs to the
                // computer controlled now, possibly entered later (R09).
                if let Some(target) = self.active_client {
                    self.deliver_drop(target, files);
                }
            } else if returned_here && self.active_client.is_none() {
                // Released in the instant between arming the return and the
                // end of the grab: there is no point to drop at.
                log::warn!("returned files are lost: the button went up during the release");
                crate::file_transfer::notify_return_lost();
            }
            return Ok(());
        }
        if capture.keys_pressed(&self.release_bind.borrow()) {
            #[cfg(any(target_os = "macos", windows))]
            input_capture::file_drag::cancel();
            log::info!("releasing capture: release-bind pressed");
            self.release_capture(capture).await?;
            let chord_key = match &event {
                CaptureEvent::Input(Event::Keyboard(KeyboardEvent::Key { key, .. })) => *key,
                _ => 0,
            };
            for departing in &mut self.reliable.departing {
                if let Some(stopping) = departing.stopping.as_mut() {
                    stopping.chord_key = Some(chord_key);
                }
            }
            return Ok(());
        }

        // Backend self-released (currently only macOS, when sustained
        // back-toward-host motion crosses the configured threshold).
        // Drive the same teardown path as the release-bind chord so
        // the peer gets a Leave + key-up flush.
        if matches!(event, CaptureEvent::AutoRelease) {
            #[cfg(any(target_os = "macos", windows))]
            input_capture::file_drag::cancel();
            log::info!("releasing capture: backend auto-release");
            return self.release_capture(capture).await;
        }

        let Some(registration) = registration else {
            // Not the event itself: it may be a key press.
            log::debug!("ignoring an event from removed barrier {barrier}");
            return Ok(());
        };
        let handle = registration.handle;

        if matches!(event, CaptureEvent::Begin { .. })
            && registration.capture_type == CaptureType::Default
        {
            if let Some(until) = self.grid.unanswered.get(&handle) {
                if Instant::now() < *until {
                    log::debug!("releasing capture: client {handle} did not answer just now");
                    capture.release().await?;
                    return Ok(());
                }
                self.grid.unanswered.remove(&handle);
            }
        }

        if let CaptureEvent::Begin {
            normalized_cursor, ..
        } = &event
        {
            let handover = self.is_default_capture_at(registration.pos);
            self.event_tx
                .send(ICaptureEvent::CaptureBegin {
                    handle,
                    handover,
                    normalized_cursor: *normalized_cursor,
                    #[cfg(any(target_os = "macos", windows))]
                    returning_files: None,
                })
                .expect("channel closed");
        }

        // enter only capture (for incoming connections); report-only
        // barriers never get here with a grab of their own
        if registration.capture_type != CaptureType::Default {
            // if there is no active outgoing connection at the current capture,
            // we release the capture
            if !self.is_default_capture_at(registration.pos) {
                log::info!("releasing capture: no active client at this position");
                capture.release().await?;
            }
            // we dont care about events from incoming handles except for releasing the capture
            return Ok(());
        }

        if let CaptureEvent::Input(input) = &event {
            // A second barrier at this edge gets the same input once more.
            if self.grid.grab_barrier.is_some_and(|grab| grab != barrier) {
                return Ok(());
            }
            if let Some(control) = self.reliable.active.as_mut() {
                if matches!(input, Event::Keyboard(KeyboardEvent::Modifiers { .. })) {
                    self.grid.last_modifiers = Some(input.clone());
                }
                let entered = control.queue.is_entered();
                if let Some(sent) = control.push(input, Instant::now()).filter(|_| entered) {
                    update_peer_pressed_buttons(&mut self.grid.peer_pressed_buttons, &sent);
                }
                return Ok(());
            }
        }

        let opposite_pos = to_proto_pos(registration.pos.opposite());

        // The backend computed this from the same topology snapshot that
        // produced Begin. Do not re-query here: the event may have crossed a
        // thread/channel while a monitor hotplug committed a newer layout.
        let cursor_pos = if let CaptureEvent::Begin {
            normalized_cursor: Some((nx, ny)),
            ..
        } = event
        {
            let proto_pos = to_proto_pos(registration.pos.opposite());
            Some((proto_pos, nx, ny))
        } else {
            None
        };

        // A crossing cannot be transactionally pinned until the outbound
        // transport exists and Capture has consumed that exact session's
        // Hello. Pong can make the transport sendable before the queued Hello
        // reaches this select loop; treating missing capabilities as legacy in
        // that window makes a current peer reject the resulting unscoped
        // input. Preserve the first-crossing dial trigger only when there is
        // no transport at all. If a transport exists but Hello is still
        // queued, release without sending and let the next crossing use the
        // negotiated framing.
        let begin_session = if matches!(event, CaptureEvent::Begin { .. }) {
            let current_session = self.conn.current_session(handle);
            match negotiated_capture_session(handle, current_session, &self.peer_capabilities) {
                Some(session) => Some(session),
                None if current_session.is_none() => {
                    let _ = self
                        .conn
                        .send(ProtoEvent::Enter(opposite_pos), handle)
                        .await;
                    log::info!(
                        "releasing capture: client {handle} has no established DTLS session yet"
                    );
                    capture.release().await?;
                    return Ok(());
                }
                None => {
                    log::info!(
                        "releasing capture: waiting for client {handle} session {:?} Hello capabilities",
                        current_session.expect("checked above")
                    );
                    capture.release().await?;
                    return Ok(());
                }
            }
        } else {
            None
        };

        // Every fresh Begin starts a new acknowledgement and mapping
        // session, including same-handle re-entry after a backend-side
        // release or send failure. `active_client` can outlive those
        // release paths, so gating this reset on a handle change would
        // retain stale held-source state and incorrectly stay Sending.
        if matches!(event, CaptureEvent::Begin { .. }) {
            // Send Unlocked directly before a new Enter as well as on the
            // recovery timer. DTLS rides UDP, so send success is not proof the
            // receiver removed its locked-input gate; only the dedicated
            // HostInputStateAck completes recovery.
            if self.host_input_state == HostInputState::Unlocked {
                self.retry_lock_recovery().await;
            }
            self.start_user_activity();
            self.state = State::WaitingForAck;
            #[cfg(any(target_os = "macos", windows))]
            {
                self.pending_drop = None;
            }
            self.pending_input.clear();
            self.pending_handover = None;
            if let Some(control) = self.reliable.active.take() {
                // Begin without an end of the previous capture.
                self.depart(control, Ending::Deliver, false);
            }
            if !self.peer_pressed_keys.is_empty() {
                if let (Some(previous_handle), Some(previous_session)) =
                    (self.active_client, self.active_session)
                {
                    log::warn!(
                        "new capture began while client {previous_handle} still had wire-visible keys held; releasing them before re-entry"
                    );
                    self.release_peer_keys(
                        previous_handle,
                        previous_session,
                        self.active_handover_serial,
                    )
                    .await;
                } else {
                    self.peer_pressed_keys.clear();
                }
            }
            // Snapshot the mapping for this capture session. A config
            // change mid-chord is deliberately deferred until the next
            // Begin, and hand-edited settings are ignored off macOS so
            // Linux Super never changes meaning unexpectedly.
            let command_as_ctrl = cfg!(target_os = "macos") && self.command_as_ctrl(handle);
            self.command_ctrl_mapper.reset(command_as_ctrl);
            let changed_client = self.active_client.replace(handle) != Some(handle);
            // Use the exact session whose Hello readiness was checked above.
            // If it is replaced during one of the preceding async cleanup
            // operations, send_on_session rejects it rather than falling
            // through to the unnegotiated replacement.
            self.active_session = begin_session;
            // H1: this barrier owns the grab; the target may change later.
            self.end_grab();
            self.restore_wall_model(capture);
            self.grid.grab_handle = Some(handle);
            self.grid.grab_barrier = Some(barrier);
            if changed_client {
                self.event_tx
                    .send(ICaptureEvent::ClientEntered(handle))
                    .expect("channel closed");
            }
        }

        let mut begin_exit_edges = None;
        if let CaptureEvent::Input(input @ Event::Keyboard(KeyboardEvent::Modifiers { .. })) =
            &event
        {
            self.grid.last_modifiers = Some(input.clone());
        }
        let (proto_event, mapper_before_send) = match &event {
            CaptureEvent::Begin { .. } => {
                let session = self
                    .active_session
                    .expect("Begin session was checked before capture activation");
                let supports_atomic = self
                    .peer_capabilities
                    .get(&(handle, session))
                    .is_some_and(|capabilities| capabilities & CAP_ATOMIC_HANDOVER != 0);
                let supports_transactional = self
                    .peer_capabilities
                    .get(&(handle, session))
                    .is_some_and(|capabilities| capabilities & CAP_TRANSACTIONAL_HANDOVER != 0);
                let (serial, enter, legacy_cursor) = if supports_atomic {
                    let serial = self.allocate_handover_serial();
                    let cross_fraction = cursor_pos.map(|(pos, nx, ny)| match pos {
                        roamkey_proto::Position::Left | roamkey_proto::Position::Right => ny,
                        roamkey_proto::Position::Top | roamkey_proto::Position::Bottom => nx,
                    });
                    (
                        serial,
                        ProtoEvent::HandoverEnter {
                            serial,
                            pos: opposite_pos,
                            cross_fraction,
                        },
                        None,
                    )
                } else {
                    (
                        0,
                        ProtoEvent::Enter(opposite_pos),
                        cursor_pos.map(|(pos, nx, ny)| ProtoEvent::CursorPos { pos, nx, ny }),
                    )
                };
                self.active_handover_serial = supports_transactional.then_some(serial);
                self.reliable.active = self.reliable_control(
                    handle,
                    session,
                    serial,
                    self.command_ctrl_mapper.enabled,
                );
                self.modeling_disabled_for = None;
                self.pending_handover = Some(PendingHandover {
                    handle,
                    session,
                    serial,
                    enter: enter.clone(),
                    legacy_cursor,
                    transactional: supports_transactional,
                    since: Instant::now(),
                });
                // H1: with a route table, a routable target learns its exits
                // and reports them; the wall-press model goes off once it
                // confirmed them.
                if supports_transactional && self.grid.routes.is_some() {
                    let routable = self.routable_set();
                    begin_exit_edges =
                        self.arm_exit_edges(handle, session, serial, &|h| routable.contains(&h));
                }
                (enter, None)
            }
            CaptureEvent::Input(e) => match self.state {
                // Preserve raw input until acknowledgement, while retaining
                // the old Enter retransmission behavior on each event. Raw
                // queueing is important: Command-as-Control must update its
                // collision state only when the event can be sent.
                State::WaitingForAck => {
                    if !self.pending_input.push(e.clone()) {
                        log::warn!(
                            "pending input reached {MAX_PENDING_INPUT_EVENTS} events before Ack; \
                             releasing capture rather than dropping input"
                        );
                        self.release_capture(capture).await?;
                        return Ok(());
                    }
                    let Some(pending) = self.pending_handover.as_ref() else {
                        log::warn!("Ack-gated input has no pending handover; releasing capture");
                        self.release_capture(capture).await?;
                        return Ok(());
                    };
                    (pending.enter.clone(), None)
                }
                State::Sending => {
                    let mapper_before = self.command_ctrl_mapper.clone();
                    let Some(mapped) = self.command_ctrl_mapper.transform(e.clone()) else {
                        // A second physical source (e.g. Command while
                        // Ctrl is already held) did not change the
                        // logical key state, so there is nothing to send.
                        return Ok(());
                    };
                    (self.scoped_input(mapped), Some(mapper_before))
                }
            },
            #[cfg(any(target_os = "macos", windows))]
            CaptureEvent::FileDrop { .. } => unreachable!(),
            CaptureEvent::AutoRelease => unreachable!("handled in early return above"),
            CaptureEvent::Stopped => unreachable!("handled before the crossing gate"),
            CaptureEvent::HostInputState(_) => {
                unreachable!("handled in early return above")
            }
            CaptureEvent::EdgeReport { .. } => {
                unreachable!("handled before the crossing gate")
            }
        };

        let sent_input = match &proto_event {
            ProtoEvent::Input(event) | ProtoEvent::HandoverInput { event, .. } => {
                Some(event.clone())
            }
            _ => None,
        };
        let session = self
            .active_session
            .expect("active capture must retain its DTLS session");
        // Input goes to the computer being controlled, which after a
        // retarget is not the one behind this barrier.
        let target = self
            .active_client
            .expect("active capture must retain its target");
        if let Some(exits) = begin_exit_edges {
            self.send_exit_edges(exits).await;
        }
        if let Err(e) = self
            .conn
            .send_on_session(proto_event, target, session)
            .await
        {
            if let Some(mapper_before) = mapper_before_send {
                self.command_ctrl_mapper = mapper_before;
            }
            if self.hop_in_flight_for(target, session) {
                log::warn!("send to client {target} failed while entering it: {e}");
                return self.advance_hop(capture, true).await;
            }
            const DUR: Duration = Duration::from_millis(500);
            debounce!(PREV_LOG, DUR, log::warn!("releasing capture: {e}"));
            // On a transport error, `send()` tears down the established
            // connection and queues a Disconnected event. On NotConnected,
            // there is likewise no peer that can receive cleanup. Release
            // synchronously here without starting/reusing a connection merely
            // to send key-ups/Leave for the failed session.
            self.clear_failed_session(target, session);
            capture.release().await?;
            return Ok(());
        }
        if let Some(event) = sent_input {
            update_peer_pressed_keys(&mut self.peer_pressed_keys, &event);
            update_peer_pressed_buttons(&mut self.grid.peer_pressed_buttons, &event);
        }

        // Legacy compatibility only: atomic peers already received this
        // landing fraction in the transaction above.
        let legacy_cursor = if matches!(event, CaptureEvent::Begin { .. }) {
            self.pending_handover
                .as_ref()
                .and_then(|pending| pending.legacy_cursor.clone())
        } else {
            None
        };
        if let Some(cursor_event @ ProtoEvent::CursorPos { pos, nx, ny }) = legacy_cursor {
            log::info!("[cursor-pos] legacy send pos={pos:?} nx={nx:.3} ny={ny:.3}");
            if let Err(e) = self
                .conn
                .send_on_session(cursor_event, target, session)
                .await
            {
                log::warn!("CursorPos send failed; releasing capture: {e}");
                self.clear_failed_session(target, session);
                capture.release().await?;
                return Ok(());
            }
        } else if matches!(event, CaptureEvent::Begin { .. })
            && self
                .pending_handover
                .as_ref()
                .is_some_and(|pending| matches!(pending.enter, ProtoEvent::Enter(_)))
        {
            log::info!(
                "[cursor-pos] send skipped — Begin had no cursor or host_normalized_cursor returned None"
            );
        }
        Ok(())
    }

    async fn handle_host_input_state(
        &mut self,
        capture: &mut InputCapture,
        state: HostInputState,
    ) -> Result<(), CaptureError> {
        if state == self.host_input_state {
            return Ok(());
        }
        self.host_input_state = state;
        self.host_input_generation = self.host_input_generation.wrapping_add(1);

        match state {
            HostInputState::Locked => {
                #[cfg(any(target_os = "macos", windows))]
                input_capture::file_drag::cancel();
                // Prefer the peer being controlled at the instant of lock. An
                // active handle can survive a send failure while that peer is
                // asleep, which is exactly the recovery case this state must
                // retain across reconnection.
                if let Some(active) = self.active_client {
                    self.lock_recovery_clients.insert(active);
                }
                self.retry_lock_recovery().await;
                log::info!("host locked; releasing outgoing capture");
                self.release_capture(capture).await?;
                // Nothing captured from here on may reach another computer.
                self.reliable.end_stopping(Instant::now());
            }
            HostInputState::Unlocked => {
                // Inform the same peers, but deliberately do not restart the
                // old capture. The user must make a fresh edge crossing.
                self.retry_lock_recovery().await;
            }
        }
        Ok(())
    }

    async fn retry_lock_recovery(&mut self) {
        for handle in self.lock_recovery_clients.clone() {
            self.retry_lock_recovery_for(handle).await;
        }
    }

    async fn retry_lock_recovery_for(&mut self, handle: CaptureHandle) -> bool {
        if !self.lock_recovery_clients.contains(&handle) {
            return false;
        }
        let wire_state = to_proto_host_input_state(self.host_input_state);
        match self
            .conn
            .send(
                ProtoEvent::HostInputState {
                    state: wire_state,
                    generation: self.host_input_generation,
                },
                handle,
            )
            .await
        {
            Ok(()) => true,
            Err(e) => {
                log::debug!("host-input state for recovery client {handle} not delivered yet: {e}");
                false
            }
        }
    }

    async fn release_capture(&mut self, capture: &mut InputCapture) -> Result<(), CaptureError> {
        self.pending_cross = None;
        self.notify_peer_of_leave().await;
        capture.release().await
    }

    /// Clear sender-side session state when delivery fails or the active
    /// outbound connection disappears. There is no confirmed peer left to
    /// receive key-ups or `Leave`, so this path intentionally avoids
    /// [`Self::notify_peer_of_leave`], which would otherwise start a new
    /// connection while trying to clean up the failed one. The caller performs
    /// the local backend release.
    fn clear_failed_session(&mut self, handle: CaptureHandle, session: ConnectionSession) -> bool {
        if self.active_client != Some(handle) || self.active_session != Some(session) {
            return false;
        }

        if let Some(control) = self.reliable.active.take() {
            self.depart(control, Ending::GiveUp, true);
        }
        #[cfg(any(target_os = "macos", windows))]
        input_capture::file_drag::cancel();
        self.stop_user_activity();
        self.active_client = None;
        self.active_session = None;
        self.active_handover_serial = None;
        self.modeling_disabled_for = None;
        #[cfg(any(target_os = "macos", windows))]
        {
            self.pending_drop = None;
        }
        self.pending_input.clear();
        self.pending_handover = None;
        self.pending_cross = None;
        self.pending_leaves
            .retain(|_, pending| pending.handle != handle || pending.session != session);
        self.state = State::WaitingForAck;
        self.peer_pressed_keys.clear();
        self.command_ctrl_mapper.reset(false);
        self.end_grab();
        true
    }

    /// Release path used when the peer is taking over (they sent
    /// Enter+CursorPos). Same teardown — synthesize key-ups, reset
    /// mods, send Leave — but skip the host-side cursor warp so it
    /// doesn't race against the peer's authoritative CursorPos
    /// warp on our shared cursor.
    async fn release_capture_handover(
        &mut self,
        capture: &mut InputCapture,
    ) -> Result<(), CaptureError> {
        self.pending_cross = None;
        self.notify_peer_of_leave().await;
        capture.release_no_host_warp().await
    }

    async fn release_peer_keys(
        &mut self,
        handle: CaptureHandle,
        session: ConnectionSession,
        handover_serial: Option<u32>,
    ) {
        let keys = self.peer_pressed_keys.drain().collect::<Vec<_>>();
        for key in keys {
            let event = Event::Keyboard(KeyboardEvent::Key {
                time: 0,
                key: key as u32,
                state: 0,
            });
            let key_up = match handover_serial {
                Some(serial) => ProtoEvent::HandoverInput { serial, event },
                None => ProtoEvent::Input(event),
            };
            if let Err(e) = self.conn.send_on_session(key_up, handle, session).await {
                log::warn!("failed to send key-up to client {handle}: {e}");
            }
        }
    }

    async fn notify_peer_of_leave(&mut self) {
        self.stop_user_activity();
        if let Some(control) = self.reliable.active.take() {
            // The caller releases the backend next; what it took until then
            // still belongs to this control.
            self.depart(control, Ending::Deliver, true);
            self.active_client = None;
        }
        #[cfg(any(target_os = "macos", windows))]
        {
            self.pending_drop = None;
        }
        self.pending_input.clear();
        self.pending_handover = None;
        self.pending_cross = None;
        self.state = State::WaitingForAck;
        self.leave_active_peer().await;
        self.end_grab();
    }

    /// Clean up the computer being controlled as if leaving it — key-ups,
    /// (with a route table) button-ups, cleared modifiers, `HandoverLeave` —
    /// without touching the local grab, queued input or a carried file
    /// drag. Shared by every release and by a retarget (H7, H8, H5).
    async fn leave_active_peer(&mut self) {
        self.grid.pending_exit_edges = None;
        if let Some(mut control) = self.reliable.active.take() {
            // The backend keeps capturing for the next computer: whatever comes
            // from now on belongs to that one, as does what this one never saw.
            self.reliable.carried = control.queue.take_unsent();
            self.depart(control, Ending::Deliver, false);
            self.active_client = None;
        }
        // If we have an active client, notify them we're leaving
        if let Some(handle) = self.active_client.take() {
            let session = self.active_session.take();
            let handover_serial = self.active_handover_serial.take();
            // Synthesize key-up events for every logical key still held
            // BEFORE sending Leave. Without
            // this, pressing the release-bind chord (typically all four
            // modifiers) leaves the peer with phantom held modifiers:
            // the down events were forwarded while capture was active,
            // but the matching up events arrive after the local tap
            // flips to passthrough and never reach the peer. The peer
            // then runs every subsequent keystroke through those held
            // mods until its watchdog times out (1+ s) or our Leave
            // arrives — and Leave can be lost over UDP/DTLS.
            // Release exactly what reached the peer. The local capture set may
            // already contain a matching up that failed to send, or may hold
            // raw Command while the peer received an aliased Control.
            if let Some(session) = session {
                self.release_peer_keys(handle, session, handover_serial)
                    .await;
                // Buttons are only tracked for multi-hop (H7, H8); without a
                // route table the leave stays exactly as in 002.
                if self.grid.routes.is_some() {
                    self.release_peer_buttons(handle, session, handover_serial)
                        .await;
                }
                // Reset the modifier mask too. The peer's input-emulation
                // layer keeps a separate XKB-style modifier state that's
                // updated by KeyboardEvent::Modifiers, distinct from the
                // pressed_keys set drained above. Without this, an
                // already-locked CapsLock would survive the release.
                let mods_zero_event = Event::Keyboard(KeyboardEvent::Modifiers {
                    depressed: 0,
                    latched: 0,
                    locked: 0,
                    group: 0,
                });
                let mods_zero = match handover_serial {
                    Some(serial) => ProtoEvent::HandoverInput {
                        serial,
                        event: mods_zero_event,
                    },
                    None => ProtoEvent::Input(mods_zero_event),
                };
                if let Err(e) = self.conn.send_on_session(mods_zero, handle, session).await {
                    log::warn!("failed to reset modifiers on client {handle}: {e}");
                }

                log::info!("sending Leave event to client {handle} session {session}");
                let leave = match handover_serial {
                    Some(serial) => {
                        let pending = PendingLeave {
                            handle,
                            session,
                            serial,
                            mode: LEAVE_HANDOVER,
                        };
                        self.pending_leaves.insert(pending.key(), pending);
                        ProtoEvent::HandoverLeave {
                            serial,
                            mode: pending.mode,
                        }
                    }
                    None => ProtoEvent::Leave(LEAVE_HANDOVER),
                };
                if let Err(e) = self.conn.send_on_session(leave, handle, session).await {
                    log::warn!("failed to send Leave to client {handle}: {e}");
                    if let Some(serial) = handover_serial {
                        self.pending_leaves.remove(&(handle, session, serial));
                    }
                }
            } else {
                self.peer_pressed_keys.clear();
            }
        }
        self.active_session = None;
        self.active_handover_serial = None;
        self.modeling_disabled_for = None;
        self.peer_pressed_keys.clear();
        self.grid.peer_pressed_buttons.clear();
        // Keep neither source state nor the previous session's mapping after
        // Leave; the next Begin snapshots both from scratch.
        self.command_ctrl_mapper.reset(false);
    }

    /// Hand a control over to [`Self::drive_departing`]. `grab_ends`: the
    /// caller also releases the backend.
    fn depart(&mut self, control: ReliableControl, ending: Ending, grab_ends: bool) {
        #[cfg(any(target_os = "macos", windows))]
        if let Some(files) = self
            .pending_drop
            .take()
            .filter(|_| control.queue.is_entered())
        {
            // Service tells the user if they can't be sent any more.
            let target = DropTarget::Peer(control.handle, control.session, control.queue.serial());
            let _ = self
                .event_tx
                .send(ICaptureEvent::FileDrop { files, target });
        }
        let now = Instant::now();
        let mut departing = Departing {
            control,
            ending,
            stopping: self
                .grid
                .grab_barrier
                .filter(|_| grab_ends)
                .map(|barrier| Stopping {
                    barrier,
                    until: now + STOP_TIMEOUT,
                    chord_key: None,
                }),
        };
        if departing.stopping.is_none() {
            departing.stopped(now);
        }
        self.reliable.departing.push(departing);
    }

    /// End the current control without delivering the rest (L7-09), and give
    /// the pointer back like after a lost connection.
    async fn abandon_active(
        &mut self,
        capture: &mut InputCapture,
        ending: Ending,
    ) -> Result<(), CaptureError> {
        let Some((handle, session)) = self.active_client.zip(self.active_session) else {
            return Ok(());
        };
        self.clear_failed_session(handle, session);
        if let Some(departing) = self.reliable.departing.last_mut() {
            departing.ending = ending;
        }
        capture.release().await
    }

    /// Whether the current control goes on although `session` broke. One that
    /// was not confirmed yet does not: nothing was delivered to go on with.
    fn outlives_connection(&self, handle: CaptureHandle, session: ConnectionSession) -> bool {
        self.reliable
            .active
            .as_ref()
            .is_some_and(|c| c.handle == handle && c.session == session && c.queue.is_entered())
    }

    /// Whether the computer being entered from here had its time to answer.
    /// It may be unable to: its display is off, a permission is missing or it
    /// considers this host locked. Retargets have their own, shorter deadline
    /// (H5).
    fn entry_unanswered(&self, now: Instant) -> bool {
        self.state == State::WaitingForAck
            && self.grid.hop.is_none()
            && self
                .pending_handover
                .as_ref()
                .is_some_and(|p| now.saturating_duration_since(p.since) >= GIVE_UP_AFTER)
    }

    /// Give mouse and keyboard back to the user and leave the silent computer
    /// alone for a moment.
    async fn give_up_entry(&mut self, capture: &mut InputCapture) -> Result<(), CaptureError> {
        let Some(pending) = self.pending_handover.as_ref() else {
            return Ok(());
        };
        let (handle, serial) = (pending.handle, pending.serial);
        log::warn!(
            "releasing capture: client {handle} does not answer handover {serial}; \
             its display may be off or its permissions missing"
        );
        self.grid
            .unanswered
            .insert(handle, Instant::now() + ENTRY_COOLDOWN);
        if self.reliable.active.is_some() {
            return self.abandon_active(capture, Ending::GiveUp).await;
        }
        // The entry may arrive after all; the peer must not believe it is
        // controlled then.
        self.release_capture(capture).await
    }

    /// Send what is due for the computer being controlled, or give up.
    async fn drive_active(
        &mut self,
        capture: &mut InputCapture,
        now: Instant,
    ) -> Result<(), CaptureError> {
        let Some(control) = self.reliable.active.as_mut() else {
            return Ok(());
        };
        let recovered = capture.recovered_key_releases();
        control.recovered = recovered - *control.recovered_before.get_or_insert(recovered);
        control.check_connection(&self.conn, now);
        if control.queue.gave_up(now) {
            if self.pending_handover.is_some() && self.grid.hop.is_none() {
                return self.give_up_entry(capture).await;
            }
            log::warn!(
                "releasing capture: client {} does not confirm its input",
                control.handle
            );
            return self.abandon_active(capture, Ending::GiveUp).await;
        }
        if control.queue.is_entered() {
            control.drive(&self.conn, now).await;
        }
        #[cfg(any(target_os = "macos", windows))]
        if self.pending_drop.is_some() && control.all_applied() {
            let target = DropTarget::Peer(control.handle, control.session, control.queue.serial());
            if let Some(files) = self.pending_drop.take() {
                let _ = self
                    .event_tx
                    .send(ICaptureEvent::FileDrop { files, target });
            }
        }
        Ok(())
    }

    /// Deliver the rest of the controls that are over for the user, and finish
    /// those that are done or given up. Works without a backend.
    async fn drive_departing(&mut self, capture: Option<&InputCapture>, now: Instant) {
        let stop_pending = capture.is_some_and(InputCapture::stop_pending);
        let mut remaining = Vec::with_capacity(self.reliable.departing.len());
        for mut departing in std::mem::take(&mut self.reliable.departing) {
            if let Some(stopping) = &departing.stopping {
                let overdue = now >= stopping.until;
                if overdue {
                    log::warn!(
                        "capture did not report its end within {} ms",
                        STOP_TIMEOUT.as_millis()
                    );
                }
                if overdue || !stop_pending {
                    departing.stopped(now);
                }
            }
            let control = &mut departing.control;
            if let (Some(capture), Some(before)) = (capture, control.recovered_before) {
                if departing.stopping.is_some() {
                    control.recovered = capture.recovered_key_releases().saturating_sub(before);
                }
            }
            if departing.ending == Ending::Deliver {
                control.check_connection(&self.conn, now);
                if control.queue.gave_up(now) {
                    departing.ending = Ending::GiveUp;
                } else if control.queue.is_entered() {
                    control.drive(&self.conn, now).await;
                } else if departing.stopping.is_none() {
                    // Nothing was ever sent, so there is nothing to wait for.
                    departing.ending = Ending::GiveUp;
                }
            }
            let done = departing.control.queue.is_done();
            if departing.stopping.is_some() || (departing.ending == Ending::Deliver && !done) {
                remaining.push(departing);
            } else {
                self.finish_control(departing, now);
            }
        }
        self.reliable.departing = remaining;

        for mut farewell in std::mem::take(&mut self.reliable.farewells) {
            if now >= farewell.until {
                continue;
            }
            if now >= farewell.next {
                farewell.next = now + FAREWELL_INTERVAL;
                if let Some(session) = self.conn.current_session(farewell.handle) {
                    let leave = ProtoEvent::InputLeave {
                        serial: farewell.serial,
                        mode: LEAVE_HANDOVER,
                        last_seq: farewell.last_seq,
                    };
                    let sent = self.conn.send_on_session(leave, farewell.handle, session);
                    if let Err(e) = sent.await {
                        log::debug!("InputLeave to client {} not sent: {e}", farewell.handle);
                    }
                }
            }
            self.reliable.farewells.push(farewell);
        }
    }

    /// The one place where a control ends: writes its summary and reports what
    /// was not delivered.
    fn finish_control(&mut self, departing: Departing, now: Instant) {
        let Departing {
            control, ending, ..
        } = departing;
        let (handle, serial) = (control.handle, control.queue.serial());
        let stats = control.queue.finish();
        log::info!(
            "handover {serial} to client {handle}: {stats} recovered={}",
            control.recovered
        );
        if ending == Ending::GiveUp {
            self.reliable.farewells.push(Farewell {
                handle,
                serial,
                last_seq: stats.applied,
                next: now,
                until: now + FAREWELL_TIME,
            });
        }
        if stats.undelivered > 0 {
            let count = stats.undelivered;
            let _ = self
                .event_tx
                .send(ICaptureEvent::InputUndelivered { handle, count });
        }
    }

    /// The `Hello` of a new session with `handle` arrived.
    fn resume_departing(&mut self, handle: CaptureHandle, session: ConnectionSession) {
        let reliable = self.is_reliable(handle, session);
        let fingerprint = self.conn.peer_fingerprint(handle);
        for departing in &mut self.reliable.departing {
            let control = &mut departing.control;
            if departing.ending == Ending::Deliver
                && control.handle == handle
                && control.session != session
                && !control.resume(session, reliable, fingerprint.clone(), Instant::now())
            {
                departing.ending = Ending::Silent;
            }
        }
    }

    /// As [`Self::resume_departing`] for the computer being controlled. If the
    /// control can't go on, `active_session` stays behind and the caller
    /// releases, as with older peers.
    fn resume_active(&mut self, handle: CaptureHandle, session: ConnectionSession) {
        let reliable = self.is_reliable(handle, session);
        let fingerprint = self.conn.peer_fingerprint(handle);
        let now = Instant::now();
        let Some(control) = self
            .reliable
            .active
            .as_mut()
            .filter(|c| c.handle == handle && c.session != session)
        else {
            return;
        };
        if !control.resume(session, reliable, fingerprint, now) {
            return;
        }
        self.active_session = Some(session);
        if let Some((_, generation, _)) = self.modeling_disabled_for.as_mut() {
            *generation = session;
        }
        if let Some(exits) = self.grid.pending_exit_edges.as_mut() {
            // Announced again under the same number: the confirmation shows
            // that the pointer has its way back there. The connection may
            // still be losing packets, so the peer gets as long for it as for
            // any other sign of life.
            exits.session = session;
            exits.acked = false;
            exits.since = now + (GIVE_UP_AFTER - EXIT_ACK_TIMEOUT);
        }
        self.event_tx
            .send(ICaptureEvent::ControlResumed(handle))
            .expect("channel closed");
    }

    /// Await `work` while the rest of earlier controls is being delivered.
    async fn deliver_during<T>(&mut self, work: impl Future<Output = T>) -> T {
        let mut work = std::pin::pin!(work);
        while !self.reliable.is_idle() {
            self.drive_departing(None, Instant::now()).await;
            let wakeup = self.reliable.next_wakeup();
            tokio::select! {
                result = &mut work => return result,
                event = self.conn.recv() => self.forward_without_backend(event),
                _ = wait_until(wakeup) => {}
            }
        }
        work.await
    }

    /// The session loop has ended: take over the input up to the end of the
    /// capture that was just released.
    async fn collect_trailing(&mut self, capture: &mut InputCapture) {
        let deadline = tokio::time::Instant::now() + STOP_TIMEOUT;
        while self.reliable.departing.iter().any(|d| d.stopping.is_some()) && capture.stop_pending()
        {
            let Ok(Some(Ok((barrier, event)))) =
                tokio::time::timeout_at(deadline, capture.next()).await
            else {
                break;
            };
            self.reliable.take_trailing(barrier, &event, Instant::now());
        }
        self.reliable.end_stopping(Instant::now());
    }

    /// The application quits: a last, short chance for what is on its way.
    async fn finish_departing(&mut self) {
        let deadline = Instant::now() + EXIT_TIMEOUT;
        loop {
            let now = Instant::now();
            self.drive_departing(None, now).await;
            let waiting = |d: &Departing| d.control.connected;
            if now >= deadline || !self.reliable.departing.iter().any(waiting) {
                break;
            }
            let wakeup = self
                .reliable
                .next_wakeup()
                .map_or(deadline, |at| at.min(deadline));
            tokio::select! {
                event = self.conn.recv() => self.forward_without_backend(event),
                _ = wait_until(Some(wakeup)) => {}
            }
        }
        for departing in std::mem::take(&mut self.reliable.departing) {
            self.finish_control(departing, Instant::now());
        }
    }

    async fn release_peer_buttons(
        &mut self,
        handle: CaptureHandle,
        session: ConnectionSession,
        handover_serial: Option<u32>,
    ) {
        let buttons = self.grid.peer_pressed_buttons.drain().collect::<Vec<_>>();
        for button in buttons {
            let event = Event::Pointer(PointerEvent::Button {
                time: 0,
                button,
                state: 0,
            });
            let button_up = match handover_serial {
                Some(serial) => ProtoEvent::HandoverInput { serial, event },
                None => ProtoEvent::Input(event),
            };
            if let Err(e) = self.conn.send_on_session(button_up, handle, session).await {
                log::warn!("failed to send button-up to client {handle}: {e}");
            }
        }
    }

    /// `PeerRemoved` bookkeeping that needs no I/O.
    fn forget_peer(&mut self, handle: CaptureHandle) {
        self.lock_recovery_clients.remove(&handle);
        self.reliable.forget(handle);
        self.grid.peer_settings.remove(&handle);
        self.grid.cooldown.remove(&handle);
        self.grid.unanswered.remove(&handle);
        // A retarget away from a removed computer must not fall back to it.
        if let Some(hop) = self.grid.hop.as_mut().filter(|hop| hop.prev == handle) {
            hop.is_fallback = true;
        }
    }

    /// Peer geometry feeds the wall-press model of the grab edge: only from
    /// the computer entered through that edge, and only while modeling is on.
    fn geometry_applies(&self, handle: CaptureHandle, session: ConnectionSession) -> bool {
        self.active_client == Some(handle)
            && self.grid.grab_handle == Some(handle)
            && !self.grid.wall_model_suspended
            && self.modeling_is_enabled(handle, session)
    }

    /// Controlled side: tell Service which report-only edge was hit.
    fn report_edge(
        &self,
        registration: CaptureRegistration,
        normalized_cursor: Option<(f32, f32)>,
    ) {
        if self.host_input_state != HostInputState::Unlocked {
            return;
        }
        log::debug!(
            "report-only edge {} of client {} hit",
            registration.pos,
            registration.handle
        );
        self.event_tx
            .send(ICaptureEvent::EdgeReport {
                handle: registration.handle,
                side: from_capture_pos(registration.pos),
                normalized_cursor,
            })
            .expect("channel closed");
    }

    /// Send an `ExitEdges` to the current target; a loss is covered by the
    /// 100 ms resend.
    async fn send_exit_edges(&self, event: ProtoEvent) {
        let (Some(handle), Some(session)) = (self.active_client, self.active_session) else {
            return;
        };
        if let Err(e) = self.conn.send_on_session(event, handle, session).await {
            log::debug!("ExitEdges to client {handle} not sent yet: {e}");
        }
    }

    async fn retry_pending_exit_edges(&self) {
        if let Some((event, handle, session)) = self.exit_edges_retry() {
            if let Err(e) = self.conn.send_on_session(event, handle, session).await {
                log::debug!("ExitEdges retry to client {handle} failed: {e}");
            }
        }
    }

    /// H5/H6: check a retarget in progress; `failed` when the computer being
    /// entered disconnected or a send to it failed.
    async fn advance_hop(
        &mut self,
        capture: &mut InputCapture,
        failed: bool,
    ) -> Result<(), CaptureError> {
        let Some(hop) = self.grid.hop else {
            return Ok(());
        };
        match hop_timeout(&hop, Instant::now(), failed) {
            HopTimeout::Wait => Ok(()),
            HopTimeout::Release => {
                log::info!(
                    "releasing capture: falling back to client {} failed as well",
                    hop.prev
                );
                self.release_capture(capture).await
            }
            HopTimeout::FallBack {
                cool,
                cool_until,
                prev,
                prev_session,
                entry,
                fraction,
                next,
            } => {
                log::info!(
                    "client {cool} did not take over; cooling it down and returning to client {prev}"
                );
                let routable = self.routable_set();
                if self.conn.current_session(prev) != Some(prev_session)
                    || !routable.contains(&prev)
                {
                    self.grid.cooldown.insert(cool, cool_until);
                    log::info!("releasing capture: client {prev} is gone as well");
                    return self.release_capture(capture).await;
                }
                // It may have taken over and only the Ack got lost.
                self.leave_active_peer().await;
                let (enter, exits) = self.enter_fallback(
                    (cool, cool_until),
                    (prev, prev_session),
                    entry,
                    fraction,
                    next,
                    &|h| routable.contains(&h),
                );
                if let Some(exits) = exits {
                    self.send_exit_edges(exits).await;
                }
                if let Err(e) = self.conn.send_on_session(enter, prev, prev_session).await {
                    log::info!("releasing capture: re-entering client {prev} failed: {e}");
                    return self.release_capture(capture).await;
                }
                Ok(())
            }
        }
    }

    /// H8: leave the current target and enter `to`, keeping the local grab.
    async fn retarget(
        &mut self,
        capture: &mut InputCapture,
        to: CaptureHandle,
        side: roamkey_ipc::Position,
        entry: roamkey_ipc::Position,
        fraction: f32,
    ) -> Result<(), CaptureError> {
        let (Some(prev), Some(prev_session)) = (self.active_client, self.active_session) else {
            return Ok(());
        };
        let Some(to_session) =
            negotiated_capture_session(to, self.conn.current_session(to), &self.peer_capabilities)
        else {
            log::debug!("not retargeting to client {to}: no negotiated session");
            return Ok(());
        };
        log::info!("retargeting from client {prev} ({side} edge) to client {to}");
        self.leave_active_peer().await;
        let pressed_keys = capture.pressed_keys_snapshot();
        let routable = self.routable_set();
        let (enter, exits) = self.enter_retarget(
            (prev, prev_session),
            (to, to_session),
            side,
            entry,
            fraction,
            &pressed_keys,
            Instant::now(),
            &|h| routable.contains(&h),
        );
        if let Some(exits) = exits {
            self.send_exit_edges(exits).await;
        }
        if let Err(e) = self.conn.send_on_session(enter, to, to_session).await {
            log::warn!("entering client {to} failed: {e}");
            return self.advance_hop(capture, true).await;
        }
        Ok(())
    }

    /// An `EdgeExit` arrived from the current target (H7–H10, H16).
    async fn handle_edge_exit(
        &mut self,
        capture: &mut InputCapture,
        from: (CaptureHandle, ConnectionSession, u32),
        side: roamkey_proto::Position,
        fraction: Option<f32>,
    ) -> Result<(), CaptureError> {
        let (handle, _, serial) = from;
        let gate = edge_exit_gate(
            self.state,
            (
                self.active_client,
                self.active_session,
                self.active_handover_serial,
            ),
            from,
        );
        if gate == EdgeExitGate::Stale {
            log::debug!("ignoring stale EdgeExit {serial} from client {handle}");
            return Ok(());
        }
        let side = from_proto_pos(side);
        let decision = {
            let routable = self.routable_set();
            let now = Instant::now();
            #[cfg(any(target_os = "macos", windows))]
            let host_file_drag = input_capture::file_drag::carrying();
            #[cfg(not(any(target_os = "macos", windows)))]
            let host_file_drag = false;
            let routable = |h| routable.contains(&h);
            let cooling = |h| self.cooling(h, now);
            let supports_file_drag = |h| {
                self.conn.current_session(h).is_some_and(|session| {
                    self.peer_capabilities
                        .get(&(h, session))
                        .is_some_and(|caps| caps & roamkey_proto::CAP_FILE_DRAG_V1 != 0)
                })
            };
            let modifier_ok = |h| match self.crossing_modifier(h) {
                None => true,
                Some(modifier) => crossing_modifier_keys(modifier)
                    .iter()
                    .any(|key| capture.keys_pressed(&[*key])),
            };
            let ctx = ExitContext {
                routable: &routable,
                cooling: &cooling,
                buttons: held_buttons(host_file_drag, &self.grid.peer_pressed_buttons),
                supports_file_drag: &supports_file_drag,
                modifier_ok: &modifier_ok,
            };
            exit_decision(self.grid.routes.as_ref(), handle, side, fraction, &ctx)
        };
        if gate == EdgeExitGate::AwaitingAck && !counts_before_ack(&decision) {
            log::debug!("ignoring EdgeExit {serial} from client {handle} before its Ack");
            return Ok(());
        }
        match decision {
            ExitDecision::ReturnHost {
                host_edge,
                fraction,
            } => {
                // H7: the target already gave up ownership; answer with the
                // usual cleanup and land on the edge facing it.
                log::info!("releasing capture: client {handle} returned through its {side} edge");
                self.pending_cross = None;
                self.notify_peer_of_leave().await;
                capture
                    .release_to_edge(to_capture_pos(host_edge), fraction)
                    .await
            }
            ExitDecision::Retarget {
                to,
                entry,
                fraction,
            } => self.retarget(capture, to, side, entry, fraction).await,
            ExitDecision::Ignore(reason) => {
                const DUR: Duration = Duration::from_millis(1000);
                debounce!(
                    PREV_EDGE_IGNORE_LOG,
                    DUR,
                    log::debug!("cursor stays on client {handle} at its {side} edge: {reason:?}")
                );
                Ok(())
            }
        }
    }

    fn start_user_activity(&mut self) {
        // Not in a test instance: this moves the real pointer and wakes the
        // real screen.
        #[cfg(target_os = "macos")]
        if !input_capture::dummy_backend_active() {
            self.user_activity.start();
        }
    }

    fn pulse_user_activity(&mut self) {
        #[cfg(target_os = "macos")]
        self.user_activity.pulse_if_active();
    }

    fn stop_user_activity(&mut self) {
        #[cfg(target_os = "macos")]
        self.user_activity.stop();
    }
}

thread_local! {
    static PREV_LOG: Cell<Option<Instant>> = const { Cell::new(None) };
    static PREV_EDGE_IGNORE_LOG: Cell<Option<Instant>> = const { Cell::new(None) };
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    #[default]
    WaitingForAck,
    Sending,
}

fn to_proto_host_input_state(state: HostInputState) -> ProtoHostInputState {
    match state {
        HostInputState::Unlocked => ProtoHostInputState::Unlocked,
        HostInputState::Locked => ProtoHostInputState::Locked,
    }
}

fn completes_lock_recovery(
    host_input_state: HostInputState,
    host_input_generation: u32,
    recovering: bool,
    ack_state: ProtoHostInputState,
    ack_generation: u32,
) -> bool {
    host_input_state == HostInputState::Unlocked
        && recovering
        && ack_state == ProtoHostInputState::Unlocked
        && ack_generation == host_input_generation
}

fn to_capture_pos(pos: roamkey_ipc::Position) -> input_capture::Position {
    match pos {
        roamkey_ipc::Position::Left => input_capture::Position::Left,
        roamkey_ipc::Position::Right => input_capture::Position::Right,
        roamkey_ipc::Position::Top => input_capture::Position::Top,
        roamkey_ipc::Position::Bottom => input_capture::Position::Bottom,
    }
}

fn from_capture_pos(pos: input_capture::Position) -> roamkey_ipc::Position {
    match pos {
        input_capture::Position::Left => roamkey_ipc::Position::Left,
        input_capture::Position::Right => roamkey_ipc::Position::Right,
        input_capture::Position::Top => roamkey_ipc::Position::Top,
        input_capture::Position::Bottom => roamkey_ipc::Position::Bottom,
    }
}

fn from_proto_pos(pos: roamkey_proto::Position) -> roamkey_ipc::Position {
    match pos {
        roamkey_proto::Position::Left => roamkey_ipc::Position::Left,
        roamkey_proto::Position::Right => roamkey_ipc::Position::Right,
        roamkey_proto::Position::Top => roamkey_ipc::Position::Top,
        roamkey_proto::Position::Bottom => roamkey_ipc::Position::Bottom,
    }
}

fn ipc_to_proto_pos(pos: roamkey_ipc::Position) -> roamkey_proto::Position {
    match pos {
        roamkey_ipc::Position::Left => roamkey_proto::Position::Left,
        roamkey_ipc::Position::Right => roamkey_proto::Position::Right,
        roamkey_ipc::Position::Top => roamkey_proto::Position::Top,
        roamkey_ipc::Position::Bottom => roamkey_proto::Position::Bottom,
    }
}

fn to_proto_pos(pos: input_capture::Position) -> roamkey_proto::Position {
    match pos {
        input_capture::Position::Left => roamkey_proto::Position::Left,
        input_capture::Position::Right => roamkey_proto::Position::Right,
        input_capture::Position::Top => roamkey_proto::Position::Top,
        input_capture::Position::Bottom => roamkey_proto::Position::Bottom,
    }
}

struct DropGuard<T> {
    tx: Sender<T>,
    on_drop: Option<T>,
}

impl<T> DropGuard<T> {
    fn new(tx: Sender<T>, on_new: T, on_drop: T) -> Self {
        tx.send(on_new).expect("channel closed");
        let on_drop = Some(on_drop);
        Self { tx, on_drop }
    }
}

impl<T> Drop for DropGuard<T> {
    fn drop(&mut self) {
        self.tx
            .send(self.on_drop.take().expect("item"))
            .expect("channel closed");
    }
}

#[cfg(all(test, target_os = "macos"))]
#[test]
fn routing_diagnostics_respect_the_log_filter() {
    use log::Log;
    let metadata = log::Metadata::builder()
        .target(input_capture::macos_diagnostics::TARGET)
        .level(log::Level::Debug)
        .build();
    let enabled = |filter: &str| {
        env_logger::Builder::new()
            .parse_filters(filter)
            .build()
            .enabled(&metadata)
    };
    assert!(!enabled(crate::file_log::DEFAULT_FILTER));
    assert!(enabled("info,key_path=debug"));
}

#[cfg(test)]
mod command_ctrl_tests {
    use super::*;
    use scancode::Linux::{
        KeyA, KeyLeftAlt, KeyLeftCtrl, KeyLeftMeta, KeyLeftShift, KeyRightCtrl, KeyRightShift,
        KeyRightalt, KeyRightmeta,
    };

    fn capture_task(active_client: Option<CaptureHandle>) -> CaptureTask {
        capture_task_with_events(active_client).0
    }

    pub(super) fn capture_task_with_events(
        active_client: Option<CaptureHandle>,
    ) -> (CaptureTask, Receiver<ICaptureEvent>) {
        let cert = webrtc_dtls::crypto::Certificate::generate_self_signed([
            "roamkey-disconnect-test".to_owned(),
        ])
        .expect("test certificate");
        let conn = RoamKeyConnection::new(cert, Default::default(), Default::default());
        let (event_tx, event_rx) = channel();
        let (_request_tx, request_rx) = channel();
        let task = CaptureTask {
            active_client,
            active_session: active_client.map(|_| 11),
            backend: None,
            cancellation_token: CancellationToken::new(),
            captures: Vec::new(),
            conn,
            event_tx,
            host_input_state: HostInputState::Unlocked,
            host_input_generation: 0,
            lock_recovery_clients: Default::default(),
            release_bind: Default::default(),
            release_threshold_px: Default::default(),
            request_rx,
            state: State::WaitingForAck,
            command_ctrl_mapper: Default::default(),
            pending_input: Default::default(),
            pending_handover: None,
            #[cfg(any(target_os = "macos", windows))]
            pending_drop: None,
            #[cfg(any(target_os = "macos", windows))]
            settled_returns: Default::default(),
            pending_cross: None,
            pending_leaves: Default::default(),
            active_handover_serial: None,
            modeling_disabled_for: None,
            next_handover_serial: 0,
            peer_capabilities: Default::default(),
            peer_pressed_keys: Default::default(),
            #[cfg(target_os = "macos")]
            user_activity: Default::default(),
            grid: GridState {
                // Before any retarget the grab target is the one controlled.
                grab_handle: active_client,
                ..Default::default()
            },
            reliable: Default::default(),
        };
        (task, event_rx)
    }

    fn key(key: scancode::Linux, state: u8) -> Event {
        Event::Keyboard(KeyboardEvent::Key {
            time: 17,
            key: key as u32,
            state,
        })
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn dropping_files_on_a_peer_without_file_transfer_is_reported() {
        use futures::FutureExt;
        let (mut task, mut events) = capture_task_with_events(Some(7));
        task.state = State::Sending;
        task.active_handover_serial = Some(29);
        let files = input_capture::file_drag::Files::Local(vec!["/example".into()]);

        // Hello without the file capability: reported, nothing queued.
        task.peer_capabilities.insert((7, 11), 0);
        task.deliver_drop(7, files.clone());
        assert!(task.pending_drop.is_none());
        assert!(matches!(
            events.recv().now_or_never(),
            Some(Some(ICaptureEvent::FileDragUnsupported(7)))
        ));

        // A capable peer gets the drop instead of a report.
        task.peer_capabilities
            .insert((7, 11), roamkey_proto::CAP_FILE_DRAG_V1);
        task.deliver_drop(7, files);
        assert!(matches!(
            events.recv().now_or_never(),
            Some(Some(ICaptureEvent::FileDrop { .. }))
        ));
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn file_release_waits_for_exact_peer_and_clears_on_disconnect() {
        let mut task = capture_task(Some(7));
        task.active_handover_serial = Some(29);
        let files = input_capture::file_drag::Files::Local(vec!["/example".into()]);
        task.deliver_drop(7, files.clone());
        assert!(task.pending_drop.is_none());
        task.peer_capabilities
            .insert((7, 11), roamkey_proto::CAP_FILE_DRAG_V1);
        task.deliver_drop(9, files.clone());
        assert!(task.pending_drop.is_none());
        task.deliver_drop(7, files.clone());
        assert_eq!(task.pending_drop, Some(files));
        assert!(!task.clear_failed_session(7, 10));
        assert!(task.pending_drop.is_some());
        assert!(task.clear_failed_session(7, 11));
        assert!(task.pending_drop.is_none());
    }

    #[test]
    fn disconnect_clears_only_the_matching_active_capture_session() {
        let mut task = capture_task(Some(7));
        task.state = State::Sending;
        task.active_handover_serial = Some(29);
        task.modeling_disabled_for = Some((7, 11, 29));
        let pending_leave = PendingLeave {
            handle: 7,
            session: 11,
            serial: 28,
            mode: LEAVE_HANDOVER,
        };
        task.pending_leaves
            .insert(pending_leave.key(), pending_leave);
        assert!(task.pending_input.push(key(KeyA, 1)));
        task.command_ctrl_mapper.reset(true);
        task.peer_pressed_keys.insert(KeyA);

        assert!(!task.clear_failed_session(8, 11));
        assert!(!task.clear_failed_session(7, 12));
        assert_eq!(task.active_client, Some(7));
        assert_eq!(task.state, State::Sending);
        assert!(!task.pending_input.events.is_empty());
        assert!(task.command_ctrl_mapper.enabled);
        assert!(task.peer_pressed_keys.contains(&KeyA));

        assert!(task.clear_failed_session(7, 11));
        assert_eq!(task.active_client, None);
        assert_eq!(task.active_session, None);
        assert_eq!(task.active_handover_serial, None);
        assert_eq!(task.modeling_disabled_for, None);
        assert!(task.pending_leaves.is_empty());
        assert_eq!(task.state, State::WaitingForAck);
        assert!(task.pending_input.events.is_empty());
        assert!(!task.command_ctrl_mapper.enabled);
        assert!(task.peer_pressed_keys.is_empty());
    }

    #[test]
    fn handover_ack_requires_exact_handle_session_and_serial() {
        let pending = PendingHandover {
            handle: 7,
            session: 11,
            serial: 29,
            enter: ProtoEvent::HandoverEnter {
                serial: 29,
                pos: roamkey_proto::Position::Left,
                cross_fraction: Some(0.25),
            },
            legacy_cursor: None,
            transactional: false,
            since: Instant::now(),
        };

        assert!(pending.accepts_ack(7, 11, 29));
        assert!(!pending.accepts_ack(8, 11, 29));
        assert!(!pending.accepts_ack(7, 12, 29));
        assert!(!pending.accepts_ack(7, 11, 28));
        assert!(!pending.accepts_ack(7, 11, 0));
    }

    #[test]
    fn current_build_scopes_input_and_leave_to_the_exact_handover() {
        let mut task = capture_task(Some(7));
        task.active_handover_serial = Some(29);
        assert!(matches!(
            task.scoped_input(key(KeyA, 1)),
            ProtoEvent::HandoverInput {
                serial: 29,
                event: Event::Keyboard(KeyboardEvent::Key { key, state: 1, .. }),
            } if key == KeyA as u32
        ));

        let pending = PendingLeave {
            handle: 7,
            session: 11,
            serial: 29,
            mode: LEAVE_HANDOVER,
        };
        assert_eq!(pending.key(), (7, 11, 29));

        task.modeling_disabled_for = Some((7, 11, 29));
        assert!(!task.modeling_is_enabled(7, 11));
        assert!(task.modeling_is_enabled(7, 12));

        let other = PendingLeave {
            handle: 8,
            session: 12,
            serial: 30,
            mode: LEAVE_HANDOVER,
        };
        task.pending_leaves.insert(pending.key(), pending);
        task.pending_leaves.insert(other.key(), other);
        assert!(task.pending_leaves.remove(&pending.key()).is_some());
        assert_eq!(task.pending_leaves.get(&other.key()), Some(&other));
    }

    #[test]
    fn handover_serial_allocator_skips_reserved_zero() {
        let mut task = capture_task(None);
        task.next_handover_serial = u32::MAX;
        assert_eq!(task.allocate_handover_serial(), 1);
        assert_eq!(task.allocate_handover_serial(), 2);
    }

    #[test]
    fn pong_cannot_make_capture_ready_before_exact_session_hello_is_consumed() {
        let handle = 7;
        let session = 11;
        let replacement = 12;
        let mut peer_capabilities = HashMap::new();

        // `Some(session)` models the DTLS transport already being selected and
        // Pong having made it sendable. Until Capture consumes Hello into its
        // own exact-session map, Begin must release without sending anything.
        assert_eq!(
            negotiated_capture_session(handle, Some(session), &peer_capabilities),
            None
        );

        peer_capabilities.insert((handle, session), 0);
        assert_eq!(
            negotiated_capture_session(handle, Some(session), &peer_capabilities),
            Some(session),
            "a consumed zero-capability Hello must still ready a legacy peer"
        );
        peer_capabilities.insert((handle, session), CAP_TRANSACTIONAL_HANDOVER);
        assert_eq!(
            negotiated_capture_session(handle, Some(session), &peer_capabilities),
            Some(session)
        );
        assert_eq!(
            negotiated_capture_session(handle, Some(replacement), &peer_capabilities),
            None,
            "an old session's Hello must not ready its replacement"
        );
    }

    #[test]
    fn removing_one_same_edge_handle_keeps_position_registration() {
        let mut task = capture_task(Some(7));
        task.add_capture(7, Position::Right, CaptureType::Default, false, None);
        task.add_capture(8, Position::Right, CaptureType::EnterOnly, false, None);

        task.remove_capture(8);

        assert!(task.has_capture_at(Position::Right));
        assert_eq!(task.try_get_pos(7), Some(Position::Right));
        assert_eq!(task.try_get_pos(8), None);
    }

    #[test]
    fn removing_default_clears_metadata_even_when_enter_only_remains() {
        let mut task = capture_task(Some(7));
        task.add_capture(7, Position::Right, CaptureType::Default, false, None);
        task.add_capture(8, Position::Right, CaptureType::EnterOnly, false, None);

        let removed_type = task.get_type(7);
        task.active_client = None;
        task.remove_capture(7);

        assert!(task.has_capture_at(Position::Right));
        assert!(task.should_clear_peer_metadata_after_removal(Position::Right, removed_type));
    }

    #[test]
    fn removing_inactive_same_edge_registration_preserves_active_default_metadata() {
        let mut task = capture_task(Some(7));
        task.add_capture(7, Position::Right, CaptureType::Default, false, None);
        task.add_capture(8, Position::Right, CaptureType::EnterOnly, false, None);

        let removed_type = task.get_type(8);
        task.remove_capture(8);

        assert!(!task.should_clear_peer_metadata_after_removal(Position::Right, removed_type));
    }

    #[test]
    fn removed_handle_metadata_is_ignored_without_position_lookup_panic() {
        let mut task = capture_task(None);
        task.add_capture(7, Position::Right, CaptureType::Default, false, None);
        task.remove_capture(7);

        assert_eq!(task.try_get_pos(7), None);
        assert_ne!(task.active_client, Some(7));
    }

    #[test]
    fn crossing_modifier_accepts_either_physical_side() {
        assert_eq!(
            crossing_modifier_keys(CrossingModifier::Control),
            [KeyLeftCtrl, KeyRightCtrl]
        );
        assert_eq!(
            crossing_modifier_keys(CrossingModifier::Alt),
            [KeyLeftAlt, KeyRightalt]
        );
        assert_eq!(
            crossing_modifier_keys(CrossingModifier::Shift),
            [KeyLeftShift, KeyRightShift]
        );
        assert_eq!(
            crossing_modifier_keys(CrossingModifier::Super),
            [KeyLeftMeta, KeyRightmeta]
        );
    }

    #[test]
    fn aggregate_modifier_snapshot_can_accept_or_reject_crossing() {
        let shift = CaptureEvent::Input(modifiers(SHIFT_MASK));
        assert!(event_has_crossing_modifier(&shift, CrossingModifier::Shift));
        assert!(!event_has_crossing_modifier(
            &shift,
            CrossingModifier::Control
        ));
        assert!(modifier_snapshot_complete(&shift));
        assert_eq!(
            crossing_gate_decision(Some(CrossingModifier::Shift), true, &shift),
            CrossingGateDecision::Accept
        );
        assert_eq!(
            crossing_gate_decision(Some(CrossingModifier::Control), false, &shift),
            CrossingGateDecision::Reject
        );

        let key = CaptureEvent::Input(key(KeyLeftShift, 1));
        assert!(!modifier_snapshot_complete(&key));
        assert_eq!(
            crossing_gate_decision(Some(CrossingModifier::Control), false, &key),
            CrossingGateDecision::WaitForSnapshot
        );
        assert_eq!(
            crossing_gate_decision(None, false, &key),
            CrossingGateDecision::Accept
        );
    }

    #[test]
    fn crossing_modifier_registration_updates_without_recreating_capture() {
        let mut task = capture_task(None);
        task.add_capture(
            7,
            Position::Right,
            CaptureType::Default,
            false,
            Some(CrossingModifier::Alt),
        );
        assert_eq!(task.crossing_modifier(7), Some(CrossingModifier::Alt));
        task.set_crossing_modifier(7, Some(CrossingModifier::Super));
        assert_eq!(task.crossing_modifier(7), Some(CrossingModifier::Super));
        task.set_crossing_modifier(7, None);
        assert_eq!(task.crossing_modifier(7), None);
    }

    fn modifiers(depressed: u32) -> Event {
        Event::Keyboard(KeyboardEvent::Modifiers {
            depressed,
            latched: 0,
            locked: 0,
            group: 0,
        })
    }

    #[test]
    fn disabled_mapper_is_an_exact_passthrough() {
        let mut mapper = CommandCtrlMapper::default();
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 1)),
            Some(key(KeyLeftMeta, 1))
        );
        let modifiers = Event::Keyboard(KeyboardEvent::Modifiers {
            depressed: MOD4_MASK,
            latched: MOD4_MASK,
            locked: MOD4_MASK,
            group: 2,
        });
        assert_eq!(mapper.transform(modifiers.clone()), Some(modifiers));
    }

    #[test]
    fn maps_left_and_right_command_to_same_side_control() {
        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);

        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 1)),
            Some(key(KeyLeftCtrl, 1))
        );
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 0)),
            Some(key(KeyLeftCtrl, 0))
        );
        assert_eq!(
            mapper.transform(key(KeyRightmeta, 1)),
            Some(key(KeyRightCtrl, 1))
        );
        assert_eq!(
            mapper.transform(key(KeyRightmeta, 0)),
            Some(key(KeyRightCtrl, 0))
        );
        assert_eq!(mapper.transform(key(KeyA, 1)), Some(key(KeyA, 1)));
    }

    #[test]
    fn physical_control_and_command_share_one_logical_press() {
        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);

        // Physical Ctrl first: Command adds a source but no second down;
        // releasing Ctrl cannot release the still-held Command alias.
        assert_eq!(
            mapper.transform(key(KeyLeftCtrl, 1)),
            Some(key(KeyLeftCtrl, 1))
        );
        assert_eq!(mapper.transform(key(KeyLeftMeta, 1)), None);
        assert_eq!(mapper.transform(key(KeyLeftCtrl, 0)), None);
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 0)),
            Some(key(KeyLeftCtrl, 0))
        );

        mapper.reset(true);
        // Same guarantee in the opposite press and release order.
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 1)),
            Some(key(KeyLeftCtrl, 1))
        );
        assert_eq!(mapper.transform(key(KeyLeftCtrl, 1)), None);
        assert_eq!(mapper.transform(key(KeyLeftMeta, 0)), None);
        assert_eq!(
            mapper.transform(key(KeyLeftCtrl, 0)),
            Some(key(KeyLeftCtrl, 0))
        );
    }

    #[test]
    fn left_and_right_aliases_are_independent() {
        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);

        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 1)),
            Some(key(KeyLeftCtrl, 1))
        );
        assert_eq!(
            mapper.transform(key(KeyRightmeta, 1)),
            Some(key(KeyRightCtrl, 1))
        );
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 0)),
            Some(key(KeyLeftCtrl, 0))
        );
        assert_eq!(
            mapper.transform(key(KeyRightmeta, 0)),
            Some(key(KeyRightCtrl, 0))
        );
    }

    #[test]
    fn duplicate_and_unmatched_alias_events_do_not_change_logical_state() {
        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);

        assert_eq!(mapper.transform(key(KeyLeftMeta, 0)), None);
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 1)),
            Some(key(KeyLeftCtrl, 1))
        );
        assert_eq!(mapper.transform(key(KeyLeftMeta, 1)), None);
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 0)),
            Some(key(KeyLeftCtrl, 0))
        );
        assert_eq!(mapper.transform(key(KeyLeftMeta, 0)), None);
    }

    #[test]
    fn modifier_masks_alias_mod4_to_control_and_preserve_other_bits() {
        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);
        let shift = 1 << 0;
        let lock = 1 << 1;
        let alt = 1 << 3;
        let unknown = 1 << 12;
        let input = Event::Keyboard(KeyboardEvent::Modifiers {
            depressed: MOD4_MASK | shift | alt,
            latched: MOD4_MASK | unknown,
            locked: MOD4_MASK | lock,
            group: 3,
        });
        let expected = Event::Keyboard(KeyboardEvent::Modifiers {
            depressed: CONTROL_MASK | shift | alt,
            latched: CONTROL_MASK | unknown,
            locked: CONTROL_MASK | lock,
            group: 3,
        });
        assert_eq!(mapper.transform(input), Some(expected));

        // An existing physical Control bit naturally collides into the
        // same single logical bit rather than being toggled away.
        assert_eq!(command_mask_as_ctrl(CONTROL_MASK | MOD4_MASK), CONTROL_MASK);
    }

    #[test]
    fn release_cleanup_emits_one_logical_up_and_clears_state() {
        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 1)),
            Some(key(KeyLeftCtrl, 1))
        );
        assert_eq!(mapper.transform(key(KeyLeftCtrl, 1)), None);
        let releases = mapper.take_release_keys([KeyLeftMeta, KeyLeftCtrl, KeyA]);
        assert_eq!(releases.len(), 2);
        assert!(releases.contains(&KeyLeftCtrl));
        assert!(releases.contains(&KeyA));
        assert!(!releases.contains(&KeyLeftMeta));
        assert!(mapper.take_release_keys([]).is_empty());
    }

    #[test]
    fn reset_drops_stale_source_state_for_the_next_capture() {
        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);
        assert_eq!(
            mapper.transform(key(KeyLeftMeta, 1)),
            Some(key(KeyLeftCtrl, 1))
        );
        mapper.reset(true);
        assert_eq!(mapper.transform(key(KeyLeftMeta, 0)), None);
    }

    #[test]
    fn ack_gate_preserves_held_snapshot_and_fast_keys_in_order() {
        let expected = vec![
            key(KeyLeftShift, 1),
            modifiers(1 << 0),
            key(KeyA, 1),
            key(KeyA, 0),
            key(KeyLeftShift, 0),
            modifiers(0),
        ];
        let mut pending = PendingInput::default();
        for event in expected.iter().cloned() {
            assert!(pending.push(event));
        }

        let mut mapper = CommandCtrlMapper::default();
        assert_eq!(pending.drain_mapped(&mut mapper), expected);
        assert!(pending.events.is_empty());
    }

    #[test]
    fn ack_gate_applies_command_alias_once_for_same_side_overlap() {
        let mut pending = PendingInput::default();
        // This is the crossing snapshot order: physical Control precedes
        // physical Command. Both are held on the same side, so the peer must
        // see one logical Control press and one release, not duplicate edges.
        for event in [
            key(KeyLeftCtrl, 1),
            key(KeyLeftMeta, 1),
            modifiers(CONTROL_MASK | MOD4_MASK),
            key(KeyA, 1),
            key(KeyA, 0),
            key(KeyLeftMeta, 0),
            key(KeyLeftCtrl, 0),
            modifiers(0),
        ] {
            assert!(pending.push(event));
        }

        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);
        assert_eq!(
            pending.drain_mapped(&mut mapper),
            vec![
                key(KeyLeftCtrl, 1),
                modifiers(CONTROL_MASK),
                key(KeyA, 1),
                key(KeyA, 0),
                key(KeyLeftCtrl, 0),
                modifiers(0),
            ]
        );
        assert!(mapper.take_releases().is_empty());
    }

    #[test]
    fn ack_gate_failed_wire_transition_can_restore_release_state() {
        let mut pending = PendingInput::default();
        assert!(pending.push(key(KeyLeftMeta, 1)));
        assert!(pending.push(key(KeyLeftMeta, 0)));

        let mut mapper = CommandCtrlMapper::default();
        mapper.reset(true);

        // The down reached the peer.
        let (down, _) = pending.pop_mapped(&mut mapper).expect("mapped down");
        assert_eq!(down, key(KeyLeftCtrl, 1));

        // Model a failed send of the mapped up. Restoring the per-event
        // snapshot makes Leave cleanup synthesize the Ctrl-up the peer is
        // still owed.
        let (up, mapper_before_failed_send) = pending.pop_mapped(&mut mapper).expect("mapped up");
        assert_eq!(up, key(KeyLeftCtrl, 0));
        mapper = mapper_before_failed_send;
        assert_eq!(mapper.take_releases(), vec![KeyLeftCtrl]);
    }

    #[test]
    fn wire_pressed_state_survives_a_failed_key_up() {
        let mut pressed = HashSet::new();
        update_peer_pressed_keys(&mut pressed, &key(KeyA, 1));
        assert!(pressed.contains(&KeyA));

        // A failed send does not call update_peer_pressed_keys, so cleanup
        // still knows the peer is owed an up even though local capture has
        // already observed the physical release.
        assert!(pressed.contains(&KeyA));
        update_peer_pressed_keys(&mut pressed, &key(KeyA, 0));
        assert!(pressed.is_empty());

        update_peer_pressed_keys(&mut pressed, &modifiers(CONTROL_MASK));
        assert!(pressed.is_empty());
    }

    #[test]
    fn ack_gate_coalesces_only_consecutive_pointer_motion() {
        let mut pending = PendingInput::default();
        assert!(pending.push(Event::Pointer(PointerEvent::Motion {
            time: 1,
            dx: 2.0,
            dy: 3.0,
        })));
        assert!(pending.push(Event::Pointer(PointerEvent::Motion {
            time: 2,
            dx: -1.0,
            dy: 4.0,
        })));
        assert!(pending.push(key(KeyA, 1)));
        assert!(pending.push(Event::Pointer(PointerEvent::Motion {
            time: 3,
            dx: 8.0,
            dy: 9.0,
        })));

        let mut mapper = CommandCtrlMapper::default();
        assert_eq!(
            pending.drain_mapped(&mut mapper),
            vec![
                Event::Pointer(PointerEvent::Motion {
                    time: 2,
                    dx: 1.0,
                    dy: 7.0,
                }),
                key(KeyA, 1),
                Event::Pointer(PointerEvent::Motion {
                    time: 3,
                    dx: 8.0,
                    dy: 9.0,
                }),
            ]
        );
    }

    #[test]
    fn ack_gate_reports_full_without_mutating_existing_events() {
        let mut pending = PendingInput::default();
        for state in 0..MAX_PENDING_INPUT_EVENTS {
            assert!(pending.push(key(KeyA, (state % 2) as u8)));
        }
        assert!(!pending.push(key(KeyLeftShift, 1)));
        assert_eq!(pending.events.len(), MAX_PENDING_INPUT_EVENTS);

        pending.clear();
        assert!(pending.events.is_empty());
    }
}

#[cfg(test)]
mod lock_recovery_tests {
    use super::*;

    #[test]
    fn only_matching_unlocked_ack_completes_recovery() {
        assert!(completes_lock_recovery(
            HostInputState::Unlocked,
            9,
            true,
            ProtoHostInputState::Unlocked,
            9,
        ));
        assert!(!completes_lock_recovery(
            HostInputState::Locked,
            8,
            true,
            ProtoHostInputState::Locked,
            8,
        ));
        assert!(!completes_lock_recovery(
            HostInputState::Unlocked,
            9,
            true,
            ProtoHostInputState::Locked,
            8,
        ));
        assert!(!completes_lock_recovery(
            HostInputState::Unlocked,
            9,
            false,
            ProtoHostInputState::Unlocked,
            9,
        ));
        assert!(!completes_lock_recovery(
            HostInputState::Unlocked,
            9,
            true,
            ProtoHostInputState::Unlocked,
            8,
        ));
    }
}

/// Multi-hop crossing (feature 003, data-model 3.2): one test per row of
/// the H1–H16 table, on the synchronous state transitions the async loop
/// drives, plus the "no route table means 002" guarantee.
#[cfg(test)]
mod multihop_tests {
    use super::command_ctrl_tests::capture_task_with_events;
    use super::*;
    use crate::route;
    use futures::FutureExt;
    use roamkey_ipc::Position as Side;
    use roamkey_ipc::arrangement::Cell as GridCell;
    use scancode::Linux::{KeyA, KeyLeftShift};

    const B: CaptureHandle = 1;
    const C: CaptureHandle = 2;
    const B_SESSION: ConnectionSession = 11;
    const C_SESSION: ConnectionSession = 21;
    const B_SERIAL: u32 = 29;

    /// Host – B – C in a row to the right of the host.
    fn row_table() -> RouteTable {
        RouteTable::from_cells([(B, GridCell::new(1, 0)), (C, GridCell::new(2, 0))])
    }

    fn both(h: CaptureHandle) -> bool {
        h == B || h == C
    }

    fn nobody(_: CaptureHandle) -> bool {
        false
    }

    fn mods(depressed: u32) -> Event {
        Event::Keyboard(KeyboardEvent::Modifiers {
            depressed,
            latched: 0,
            locked: 0,
            group: 0,
        })
    }

    fn key_down(key: scancode::Linux) -> Event {
        Event::Keyboard(KeyboardEvent::Key {
            time: 0,
            key: key as u32,
            state: 1,
        })
    }

    /// The host is sending to B, grabbed through its right barrier.
    fn sending_to_b(routes: Option<RouteTable>) -> (CaptureTask, Receiver<ICaptureEvent>) {
        let (mut task, events) = capture_task_with_events(Some(B));
        let barrier = task.add_capture(B, Position::Right, CaptureType::Default, false, None);
        task.grid.grab_barrier = Some(barrier);
        task.state = State::Sending;
        task.active_handover_serial = Some(B_SERIAL);
        task.next_handover_serial = B_SERIAL;
        task.grid.routes = routes;
        for (handle, session) in [(B, B_SESSION), (C, C_SESSION)] {
            task.peer_capabilities
                .insert((handle, session), ROUTABLE_CAPABILITIES);
        }
        (task, events)
    }

    fn ctx_with<'a>(
        routable: &'a dyn Fn(CaptureHandle) -> bool,
        cooling: &'a dyn Fn(CaptureHandle) -> bool,
        buttons: HeldButtons,
        file_drag: &'a dyn Fn(CaptureHandle) -> bool,
        modifier_ok: &'a dyn Fn(CaptureHandle) -> bool,
    ) -> ExitContext<'a> {
        ExitContext {
            routable,
            cooling,
            buttons,
            supports_file_drag: file_drag,
            modifier_ok,
        }
    }

    /// Retarget B → C through B's right edge at 0.4, Shift held.
    fn retarget_to_c(task: &mut CaptureTask, now: Instant) -> (ProtoEvent, Option<ProtoEvent>) {
        task.grid.last_modifiers = Some(mods(SHIFT_MASK));
        task.active_client = None; // left B (leave_active_peer)
        task.active_session = None;
        task.active_handover_serial = None;
        task.enter_retarget(
            (B, B_SESSION),
            (C, C_SESSION),
            Side::Right,
            Side::Left,
            0.4,
            &[KeyLeftShift],
            now,
            &both,
        )
    }

    fn next_event(events: &mut Receiver<ICaptureEvent>) -> Option<ICaptureEvent> {
        events.recv().now_or_never().flatten()
    }

    #[test]
    fn h1_begin_with_routes_announces_exits_of_a_routable_target() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        task.grid.rev = 3;
        let event = task.arm_exit_edges(B, B_SESSION, B_SERIAL, &both);
        // C behind B's right edge reports; the host lies on B's left.
        assert!(matches!(
            event,
            Some(ProtoEvent::ExitEdges {
                serial: B_SERIAL,
                rev: 3,
                report_mask,
                host_side: Some(roamkey_proto::Position::Left),
            }) if report_mask == route::mask_bit(Side::Right)
        ));
        let pending = task.grid.pending_exit_edges.expect("queued for resend");
        assert!(!pending.acked);
        assert_eq!((pending.handle, pending.session), (B, B_SESSION));

        // Not routable (e.g. Hello without CAP_GRID_V1): nothing is sent.
        assert!(
            task.arm_exit_edges(B, B_SESSION, B_SERIAL, &nobody)
                .is_none()
        );
        assert_eq!(task.grid.pending_exit_edges, None);

        // A grab target outside the table only gets its entry side back.
        task.grid.routes = Some(RouteTable::default());
        let Some(ProtoEvent::ExitEdges {
            report_mask,
            host_side,
            ..
        }) = task.arm_exit_edges(B, B_SESSION, B_SERIAL, &both)
        else {
            panic!("routable target gets ExitEdges");
        };
        assert_eq!(report_mask, 0);
        assert!(matches!(host_side, Some(roamkey_proto::Position::Left)));
    }

    #[test]
    fn h2_input_waiting_for_the_new_target_is_queued_up_to_the_bound() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        retarget_to_c(&mut task, Instant::now());
        assert!(task.pending_input.push(key_down(KeyA)));
        assert_eq!(task.pending_input.events.len(), 3);
        while task.pending_input.events.len() < MAX_PENDING_INPUT_EVENTS {
            assert!(task.pending_input.push(key_down(KeyA)));
        }
        // Full: the caller releases rather than dropping input.
        assert!(!task.pending_input.push(key_down(KeyA)));
        assert_eq!(task.pending_input.events[0], key_down(KeyLeftShift));
    }

    #[test]
    fn h3_without_hop_the_tick_resends_unacknowledged_exit_edges() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        task.state = State::WaitingForAck;
        assert!(task.arm_exit_edges(B, B_SESSION, B_SERIAL, &both).is_some());
        assert!(task.grid.hop.is_none());
        assert!(matches!(
            task.exit_edges_retry(),
            Some((
                ProtoEvent::ExitEdges {
                    serial: B_SERIAL,
                    ..
                },
                B,
                B_SESSION
            ))
        ));

        assert!(task.exit_edges_acked(B, B_SESSION, B_SERIAL, task.grid.rev));
        assert!(task.exit_edges_retry().is_none());

        // Only the current target's exits are resent.
        task.grid.pending_exit_edges.as_mut().unwrap().acked = false;
        task.active_session = Some(B_SESSION + 1);
        assert!(task.exit_edges_retry().is_none());
    }

    #[test]
    fn h4_ack_of_the_new_target_completes_the_retarget() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        retarget_to_c(&mut task, Instant::now());
        let serial = task.active_handover_serial.unwrap();
        assert!(task.grid.hop.is_some());

        assert!(!task.accept_handover_ack(C, C_SESSION, serial.wrapping_add(1), true));
        assert!(!task.accept_handover_ack(B, B_SESSION, serial, true));
        assert_eq!(task.state, State::WaitingForAck);

        assert!(task.accept_handover_ack(C, C_SESSION, serial, true));
        assert_eq!(task.state, State::Sending);
        assert!(task.grid.hop.is_none());
        assert!(task.pending_handover.is_none());
        // The queued keys are still there for the flush.
        assert_eq!(task.pending_input.events.len(), 2);
    }

    #[test]
    fn h5_unacknowledged_retarget_falls_back_to_the_previous_computer() {
        let (mut task, mut events) = sending_to_b(Some(row_table()));
        let start = Instant::now();
        retarget_to_c(&mut task, start);
        assert!(matches!(
            next_event(&mut events),
            Some(ICaptureEvent::ClientEntered(C))
        ));
        let c_serial = task.active_handover_serial.unwrap();
        let hop = task.grid.hop.unwrap();
        assert_eq!(hop_timeout(&hop, start, false), HopTimeout::Wait);

        let late = start + route::HOP_ACK_TIMEOUT + Duration::from_millis(1);
        let HopTimeout::FallBack {
            cool,
            cool_until,
            prev,
            prev_session,
            entry,
            fraction,
            next,
        } = hop_timeout(&hop, late, false)
        else {
            panic!("600 ms without Ack falls back");
        };
        assert_eq!((cool, prev, prev_session), (C, B, B_SESSION));
        let (enter, exits) = task.enter_fallback(
            (cool, cool_until),
            (prev, prev_session),
            entry,
            fraction,
            next,
            &both,
        );
        assert_eq!(task.active_client, Some(B));
        assert_eq!(task.active_session, Some(B_SESSION));
        let serial = task.active_handover_serial.unwrap();
        assert_ne!(serial, c_serial, "re-entry uses a new serial");
        // Back in through the edge the cursor left B by, same fraction.
        assert!(matches!(
            enter,
            ProtoEvent::HandoverEnter {
                serial: s,
                pos: roamkey_proto::Position::Right,
                cross_fraction: Some(f),
            } if s == serial && f == 0.4
        ));
        assert!(matches!(exits, Some(ProtoEvent::ExitEdges { serial: s, .. }) if s == serial));
        assert!(task.cooling(C, late));
        assert!(!task.cooling(C, cool_until));
        assert!(task.grid.hop.unwrap().is_fallback);
        // Queued input is kept for B.
        assert_eq!(task.pending_input.events.len(), 2);
        assert!(matches!(
            next_event(&mut events),
            Some(ICaptureEvent::ClientEntered(B))
        ));
    }

    #[test]
    fn h6_a_failed_fallback_releases() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        let start = Instant::now();
        retarget_to_c(&mut task, start);
        // A send failure or disconnect of the target counts immediately.
        assert!(task.hop_in_flight_for(C, C_SESSION));
        assert!(!task.hop_in_flight_for(C, C_SESSION + 1));
        let mut hop = task.grid.hop.unwrap();
        assert!(matches!(
            hop_timeout(&hop, start, true),
            HopTimeout::FallBack { .. }
        ));
        hop.is_fallback = true;
        assert_eq!(hop_timeout(&hop, start, true), HopTimeout::Release);
        let late = start + route::HOP_ACK_TIMEOUT;
        assert_eq!(hop_timeout(&hop, late, false), HopTimeout::Release);
    }

    #[test]
    fn h7_edge_exit_towards_the_host_returns_at_the_reported_fraction() {
        let (task, _events) = sending_to_b(Some(row_table()));
        assert_eq!(
            edge_exit_gate(
                task.state,
                (
                    task.active_client,
                    task.active_session,
                    task.active_handover_serial
                ),
                (B, B_SESSION, B_SERIAL),
            ),
            EdgeExitGate::Current
        );
        let ctx = ctx_with(&both, &nobody, HeldButtons::None, &both, &both);
        // Host is on B's left: land on the host's right edge (facing B).
        assert_eq!(
            exit_decision(Some(&row_table()), B, Side::Left, Some(0.3), &ctx),
            ExitDecision::ReturnHost {
                host_edge: Side::Right,
                fraction: Some(0.3),
            }
        );
        // A target missing from the table only has its host side to leave by.
        assert_eq!(
            exit_decision(Some(&RouteTable::default()), B, Side::Left, None, &ctx),
            ExitDecision::ReturnHost {
                host_edge: Side::Right,
                fraction: None,
            }
        );
    }

    #[test]
    fn h8_retarget_switches_target_requeues_held_keys_and_reports_entry() {
        let (mut task, mut events) = sending_to_b(Some(row_table()));
        task.set_command_as_ctrl(C, true);
        let ctx = ctx_with(&both, &nobody, HeldButtons::None, &both, &both);
        assert_eq!(
            exit_decision(Some(&row_table()), B, Side::Right, Some(0.4), &ctx),
            ExitDecision::Retarget {
                to: C,
                entry: Side::Left,
                fraction: 0.4,
            }
        );
        let now = Instant::now();
        let (enter, exits) = retarget_to_c(&mut task, now);
        let serial = task.active_handover_serial.unwrap();
        assert_ne!(serial, B_SERIAL);
        assert_eq!(task.active_client, Some(C));
        assert_eq!(task.active_session, Some(C_SESSION));
        assert_eq!(task.grid.grab_handle, Some(B), "the grab stays on B's edge");
        assert_eq!(task.state, State::WaitingForAck);
        assert!(matches!(
            enter,
            ProtoEvent::HandoverEnter {
                serial: s,
                pos: roamkey_proto::Position::Left,
                cross_fraction: Some(f),
            } if s == serial && f == 0.4
        ));
        // C: B (routable) on its left reports; the host is hidden behind B.
        assert!(matches!(
            exits,
            Some(ProtoEvent::ExitEdges {
                serial: s,
                rev,
                report_mask,
                host_side: None,
            }) if s == serial && rev == task.grid.rev && report_mask == route::mask_bit(Side::Left)
        ));
        assert_eq!(
            task.pending_input.events,
            VecDeque::from([key_down(KeyLeftShift), mods(SHIFT_MASK)])
        );
        assert_eq!(
            task.command_ctrl_mapper.enabled,
            cfg!(target_os = "macos"),
            "mapping follows C's settings"
        );
        let hop = task.grid.hop.expect("hop in progress");
        assert_eq!((hop.prev, hop.prev_session, hop.to), (B, B_SESSION, C));
        assert_eq!(
            (hop.side, hop.fraction, hop.is_fallback),
            (Side::Right, 0.4, false)
        );
        assert!(matches!(
            next_event(&mut events),
            Some(ICaptureEvent::ClientEntered(C))
        ));
    }

    #[test]
    fn h9_unmet_preconditions_leave_the_cursor_inside() {
        let table = row_table();
        let decide = |ctx: &ExitContext<'_>| exit_decision(Some(&table), B, Side::Right, None, ctx);
        let cooling = |h: CaptureHandle| h == C;
        assert_eq!(
            decide(&ctx_with(&both, &cooling, HeldButtons::None, &both, &both)),
            ExitDecision::Ignore(route::IgnoreReason::CoolingDown)
        );
        assert_eq!(held_buttons(false, &HashSet::from([1])), HeldButtons::Plain);
        assert_eq!(held_buttons(false, &HashSet::new()), HeldButtons::None);
        assert_eq!(
            held_buttons(true, &HashSet::new()),
            HeldButtons::HostFileDrag
        );
        assert_eq!(
            decide(&ctx_with(&both, &nobody, HeldButtons::Plain, &both, &both)),
            ExitDecision::Ignore(route::IgnoreReason::ButtonsHeld)
        );
        assert_eq!(
            decide(&ctx_with(
                &both,
                &nobody,
                HeldButtons::HostFileDrag,
                &nobody,
                &both
            )),
            ExitDecision::Ignore(route::IgnoreReason::FileDragUnsupported)
        );
        assert!(matches!(
            decide(&ctx_with(
                &both,
                &nobody,
                HeldButtons::HostFileDrag,
                &both,
                &both
            )),
            ExitDecision::Retarget { to: C, .. }
        ));
        assert_eq!(
            decide(&ctx_with(&both, &nobody, HeldButtons::None, &both, &nobody)),
            ExitDecision::Ignore(route::IgnoreReason::ModifierNotHeld)
        );
        let ctx = ctx_with(&both, &nobody, HeldButtons::None, &both, &both);
        assert_eq!(
            exit_decision(Some(&table), B, Side::Top, None, &ctx),
            ExitDecision::Ignore(route::IgnoreReason::NoNeighbor)
        );
    }

    #[test]
    fn h10_before_the_ack_only_a_return_to_the_host_counts() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        task.state = State::WaitingForAck;
        assert_eq!(
            edge_exit_gate(
                task.state,
                (
                    task.active_client,
                    task.active_session,
                    task.active_handover_serial
                ),
                (B, B_SESSION, B_SERIAL),
            ),
            EdgeExitGate::AwaitingAck
        );
        // D7: B gave up ownership with this exit and will not acknowledge
        // any more, so ignoring it would wait forever.
        let table = row_table();
        let no = |_| false;
        let yes = |_| true;
        let ctx = ctx_with(&both, &no, HeldButtons::None, &yes, &yes);
        let decide = |side| exit_decision(Some(&table), B, side, Some(0.5), &ctx);
        assert!(counts_before_ack(&decide(Side::Left)));
        assert!(!counts_before_ack(&decide(Side::Right)), "report only");
        assert!(!counts_before_ack(&decide(Side::Top)));
    }

    #[test]
    fn d1_target_behind_a_corner_is_stranded_when_the_corner_goes() {
        // Host (0,0), C (1,0), B (1,1).
        let corner =
            || RouteTable::from_cells([(C, GridCell::new(1, 0)), (B, GridCell::new(1, 1))]);
        let (mut task, _events) = sending_to_b(Some(corner()));
        assert!(!task.target_stranded(&both));
        task.apply_routes(corner(), &|h| h == B);
        assert!(task.target_stranded(&|h| h == B));
        // In a row the walk skips the computer that left.
        task.apply_routes(
            RouteTable::from_cells([(C, GridCell::new(1, 0)), (B, GridCell::new(2, 0))]),
            &|h| h == B,
        );
        assert!(!task.target_stranded(&|h| h == B));
        // A computer entered the 002 way has its own way back.
        assert!(!task.target_stranded(&nobody));
        let (task, _events) = sending_to_b(None);
        assert!(!task.target_stranded(&both));
    }

    #[test]
    fn d8_wall_model_stays_until_the_target_confirms_its_exits() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        task.grid.grab_handle = Some(B);
        assert!(task.arm_exit_edges(B, B_SESSION, B_SERIAL, &both).is_some());
        assert!(!task.wall_model_obsolete());
        let late = Instant::now() + EXIT_ACK_TIMEOUT;
        assert!(!task.no_way_back(late), "the model brings the cursor back");
        assert!(task.exit_edges_acked(B, B_SESSION, B_SERIAL, task.grid.rev));
        assert!(task.wall_model_obsolete());
        task.grid.wall_model_suspended = true;
        assert!(!task.no_way_back(late));

        // Farther away the model knows nothing: without a confirmation the
        // cursor is taken back.
        retarget_to_c(&mut task, Instant::now());
        assert!(task.wall_model_obsolete());
        task.state = State::Sending;
        assert!(!task.no_way_back(Instant::now()));
        let late = Instant::now() + EXIT_ACK_TIMEOUT;
        assert!(task.no_way_back(late));
        let serial = task.active_handover_serial.unwrap();
        assert!(task.exit_edges_acked(C, C_SESSION, serial, task.grid.rev));
        assert!(!task.no_way_back(late));
    }

    #[test]
    fn h11_release_tears_down_the_deferred_grab_barrier() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        let barrier = task.grid.grab_barrier.unwrap();
        // Destroy while grabbing: nothing to tear down now, events still route.
        assert!(task.remove_capture(B).is_empty());
        assert_eq!(task.try_get_pos(B), None);
        assert_eq!(task.registration(barrier).map(|r| r.handle), Some(B));
        assert_eq!(task.grab_pos(), Some(Position::Right));
        assert!(task.take_deferred_destroys().is_empty());

        // Any release ends the grab (release_capture → notify_peer_of_leave).
        task.end_grab();
        let deferred = task.take_deferred_destroys();
        assert_eq!(deferred.len(), 1);
        assert_eq!(deferred[0].barrier, barrier);
        assert_eq!(task.registration(barrier), None);

        // A barrier that is not grabbing goes at once.
        let other = task.add_capture(C, Position::Left, CaptureType::Default, false, None);
        assert_eq!(
            task.remove_capture(C).first().map(|r| r.barrier),
            Some(other)
        );
    }

    #[test]
    fn h12_target_disconnect_without_hop_releases_as_before() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        assert!(!task.hop_in_flight_for(B, B_SESSION));
        assert!(task.clear_failed_session(B, B_SESSION));
        assert_eq!(task.active_client, None);
        assert_eq!(task.grid.grab_handle, None);
        assert_eq!(task.grid.grab_barrier, None);
        assert_eq!(task.grid.pending_exit_edges, None);
    }

    #[test]
    fn h13_new_routes_bump_rev_and_resend_only_changed_exits() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        assert!(task.arm_exit_edges(B, B_SESSION, B_SERIAL, &both).is_some());
        let rev = task.grid.rev;
        assert!(task.exit_edges_acked(B, B_SESSION, B_SERIAL, rev));

        // Same exits: rev moves on, nothing to resend.
        assert!(task.apply_routes(row_table(), &both).is_none());
        assert_eq!(task.grid.rev, rev.wrapping_add(1));

        // C goes offline: B's right side no longer reports.
        let changed = task.apply_routes(row_table(), &|h| h == B);
        let rev2 = rev.wrapping_add(2);
        assert!(matches!(
            changed,
            Some(ProtoEvent::ExitEdges {
                serial: B_SERIAL,
                rev: r,
                report_mask: 0,
                host_side: Some(roamkey_proto::Position::Left),
            }) if r == rev2
        ));
        assert!(!task.exit_edges_acked(B, B_SESSION, B_SERIAL, rev));
        assert!(task.exit_edges_acked(B, B_SESSION, B_SERIAL, rev2));

        // Idle: only the counter moves.
        task.clear_failed_session(B, B_SESSION);
        assert!(task.apply_routes(row_table(), &both).is_none());
        assert_eq!(task.grid.rev, rev.wrapping_add(3));
    }

    #[test]
    fn h13_first_route_table_during_a_grab_announces_exits() {
        let (mut task, _events) = sending_to_b(None);
        assert!(matches!(
            task.apply_routes(row_table(), &both),
            Some(ProtoEvent::ExitEdges {
                serial: B_SERIAL,
                rev: 1,
                ..
            })
        ));
    }

    #[test]
    fn h14_a_legacy_target_keeps_the_002_path() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        task.peer_capabilities.insert(
            (B, B_SESSION),
            CAP_ATOMIC_HANDOVER | CAP_TRANSACTIONAL_HANDOVER,
        );
        assert!(!routable_peer(B, Some(B_SESSION), &task.peer_capabilities));
        assert!(routable_peer(C, Some(C_SESSION), &task.peer_capabilities));
        assert!(!routable_peer(C, None, &task.peer_capabilities));
        // No ExitEdges, so it builds its return barrier on the entry edge and
        // leaves through HandoverLeave/Leave as before.
        let caps = task.peer_capabilities.clone();
        let legacy = |h| routable_peer(h, Some(B_SESSION), &caps);
        assert!(
            task.arm_exit_edges(B, B_SESSION, B_SERIAL, &legacy)
                .is_none()
        );
        assert!(accepts_peer_event(
            Some(C),
            B,
            &ProtoEvent::HandoverLeave {
                serial: B_SERIAL,
                mode: LEAVE_RELEASE_ONLY,
            }
        ));
    }

    #[test]
    fn h15_group_frames_from_other_computers_pass() {
        let layout = ProtoEvent::GroupLayout(roamkey_proto::GroupLayoutPart {
            epoch: 1,
            seq: 2,
            part: 0,
            parts: 1,
            host_fp: [0; 32],
            entries: Vec::new(),
        });
        let control = ProtoEvent::GroupControl(roamkey_proto::GroupControl {
            id: 7,
            op: roamkey_proto::GroupOp::TakeoverRequest,
        });
        for event in [&layout, &control] {
            assert!(passes_inactive_peer_filter(event));
            assert!(accepts_peer_event(Some(C), B, event));
        }
    }

    #[test]
    fn h15_h16_while_controlling_c_group_control_from_b_passes_and_its_edge_exit_drops() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        retarget_to_c(&mut task, Instant::now());
        let c_serial = task.active_handover_serial.unwrap();
        assert!(task.accept_handover_ack(C, C_SESSION, c_serial, true));
        assert_eq!(task.active_client, Some(C));

        let layout_ack = ProtoEvent::GroupControl(roamkey_proto::GroupControl {
            id: 0,
            op: roamkey_proto::GroupOp::LayoutAck { epoch: 1, seq: 4 },
        });
        assert!(accepts_peer_event(task.active_client, B, &layout_ack));

        let late_exit = ProtoEvent::EdgeExit {
            serial: B_SERIAL,
            side: roamkey_proto::Position::Right,
            fraction: Some(0.5),
        };
        assert!(!accepts_peer_event(task.active_client, B, &late_exit));
        // Even past the filter it would not match the current crossing.
        assert_eq!(
            edge_exit_gate(
                task.state,
                (
                    task.active_client,
                    task.active_session,
                    task.active_handover_serial
                ),
                (B, B_SESSION, B_SERIAL),
            ),
            EdgeExitGate::Stale
        );
    }

    #[test]
    fn h16_exit_messages_of_a_former_target_are_dropped() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        let rev = task.grid.rev;
        retarget_to_c(&mut task, Instant::now());
        let ack = ProtoEvent::ExitEdgesAck {
            serial: B_SERIAL,
            rev,
        };
        assert!(!passes_inactive_peer_filter(&ack));
        assert!(!accepts_peer_event(Some(C), B, &ack));
        assert!(!task.exit_edges_acked(B, B_SESSION, B_SERIAL, rev));
        // The current target's own messages pass.
        assert!(accepts_peer_event(Some(C), C, &ack));
    }

    #[test]
    fn without_a_route_table_everything_stays_as_in_002() {
        let (mut task, _events) = sending_to_b(None);
        // No ExitEdges, nothing to resend, wall-press model untouched.
        assert!(task.arm_exit_edges(B, B_SESSION, B_SERIAL, &both).is_none());
        assert!(task.exit_edges_retry().is_none());
        assert!(!task.grid.wall_model_suspended);
        // Every EdgeExit returns to the host on the edge facing the target.
        let ctx = ctx_with(&both, &nobody, HeldButtons::None, &both, &both);
        assert_eq!(
            exit_decision(None, B, Side::Right, Some(0.2), &ctx),
            ExitDecision::ReturnHost {
                host_edge: Side::Left,
                fraction: Some(0.2),
            }
        );
        // Settings from Create behave as the per-barrier copy did.
        task.add_capture(
            C,
            Position::Left,
            CaptureType::Default,
            true,
            Some(CrossingModifier::Alt),
        );
        assert!(task.command_as_ctrl(C));
        assert_eq!(task.crossing_modifier(C), Some(CrossingModifier::Alt));
        assert_eq!(
            task.crossing_modifier_at(Position::Left),
            Some(CrossingModifier::Alt)
        );
        // Destroy + PeerRemoved (as Service now sends them) release B; only
        // then is its barrier torn down.
        assert!(task.remove_capture(B).is_empty());
        task.forget_peer(B);
        assert!(task.clear_failed_session(B, B_SESSION));
        assert_eq!(task.take_deferred_destroys().len(), 1);
        assert_eq!(task.grid.report_only, HashSet::new());
    }

    #[test]
    fn peer_settings_exist_without_a_barrier() {
        let (mut task, _events) = capture_task_with_events(None);
        task.set_peer_settings(
            C,
            PeerSettings {
                command_as_ctrl: true,
                crossing_modifier: Some(CrossingModifier::Shift),
            },
        );
        assert!(task.command_as_ctrl(C));
        assert_eq!(task.crossing_modifier(C), Some(CrossingModifier::Shift));
        task.forget_peer(C);
        assert_eq!(task.peer_settings(C), PeerSettings::default());
    }

    #[test]
    fn removing_the_previous_computer_prevents_falling_back_to_it() {
        let (mut task, _events) = sending_to_b(Some(row_table()));
        retarget_to_c(&mut task, Instant::now());
        task.forget_peer(B);
        assert!(task.grid.hop.unwrap().is_fallback);
    }

    #[test]
    fn report_only_is_wanted_only_without_a_default_barrier_on_the_edge() {
        let (mut task, _events) = capture_task_with_events(None);
        task.add_capture(B, Position::Top, CaptureType::ExitReport, false, None);
        assert!(task.wants_report_only(Position::Top));
        task.add_capture(C, Position::Top, CaptureType::Default, false, None);
        assert!(!task.wants_report_only(Position::Top));
        assert!(!task.wants_report_only(Position::Left));
    }

    #[test]
    fn retarget_queue_presses_held_keys_then_modifiers() {
        assert_eq!(
            retarget_queue(&[KeyLeftShift, KeyA], Some(&mods(SHIFT_MASK))),
            vec![key_down(KeyLeftShift), key_down(KeyA), mods(SHIFT_MASK)]
        );
        assert!(retarget_queue(&[], None).is_empty());
        let mut buttons = HashSet::new();
        let button = |state| {
            Event::Pointer(PointerEvent::Button {
                time: 0,
                button: 0x110,
                state,
            })
        };
        update_peer_pressed_buttons(&mut buttons, &button(1));
        assert!(buttons.contains(&0x110));
        update_peer_pressed_buttons(&mut buttons, &button(0));
        assert!(buttons.is_empty());
    }

    /// Files B drags back to the host: only B's current crossing through the
    /// grab edge, with the button still held, can deliver them. Every other
    /// return is reported exactly once however often the frame is repeated.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn returned_files_are_armed_or_reported_lost_once() {
        use FileReturnOutcome::{Armed, Lost, Repeated};
        let crossing = (B, B_SESSION, B_SERIAL);

        let (mut task, _events) = sending_to_b(Some(row_table()));
        let mut armed = None;
        let outcome = task.settle_file_return(crossing, true, |pos| {
            armed = Some(pos);
            true
        });
        assert_eq!((outcome, armed), (Armed, Some(Position::Right)));
        let never = |_| -> bool { panic!("must not arm") };
        // The repeats come after the release and must not report a loss.
        assert!(task.clear_failed_session(B, B_SESSION));
        assert_eq!(task.settle_file_return(crossing, true, never), Repeated);

        let lost_once = |task: &mut CaptureTask, crossing, allowed, held| {
            let outcome = task.settle_file_return(crossing, allowed, |_| held);
            assert!(matches!(outcome, Lost(_)), "{outcome:?}");
            assert_eq!(task.settle_file_return(crossing, true, never), Repeated);
        };
        // Button already up, or receiving files turned off.
        for (allowed, held) in [(true, false), (false, true)] {
            let (mut task, _events) = sending_to_b(Some(row_table()));
            lost_once(&mut task, crossing, allowed, held);
        }
        // An older crossing.
        let (mut task, _events) = sending_to_b(Some(row_table()));
        lost_once(&mut task, (B, B_SESSION, B_SERIAL - 1), true, true);
        // C, entered through B: the grab edge belongs to B.
        task.active_client = Some(C);
        task.active_session = Some(C_SESSION);
        lost_once(&mut task, (C, C_SESSION, B_SERIAL), true, true);
        // A later crossing of the same session is judged anew.
        task.grid.grab_handle = Some(C);
        task.active_handover_serial = Some(B_SERIAL + 1);
        let next = (C, C_SESSION, B_SERIAL + 1);
        assert_eq!(task.settle_file_return(next, true, |_| true), Armed);
    }

    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn late_repeats_of_older_returns_are_ignored() {
        use FileReturnOutcome::{Lost, Repeated};
        let (mut task, _events) = sending_to_b(Some(row_table()));
        let mut settle = |session, serial| {
            task.settle_file_return((B, session, serial), true, |_| panic!("must not arm"))
        };
        let lost = |outcome| matches!(outcome, Lost(_));
        assert!(lost(settle(C_SESSION, 5)) && lost(settle(C_SESSION, 7)));
        for serial in [5, 6, 7, 1] {
            assert_eq!(settle(C_SESSION, serial), Repeated);
        }
        assert!(lost(settle(C_SESSION, 8)));
        // Another session counts for itself.
        assert!(lost(settle(C_SESSION + 1, 1)));
        // Serials wrap around, leaving out 0.
        assert!(lost(settle(C_SESSION + 2, u32::MAX - 1)));
        assert!(lost(settle(C_SESSION + 2, 1)));
        for serial in [u32::MAX, u32::MAX - 1, 1] {
            assert_eq!(settle(C_SESSION + 2, serial), Repeated);
        }
        assert!(lost(settle(C_SESSION + 2, 2)));
    }

    /// Going through B on the way to C keeps the files the user carries: a
    /// drop queued before the acknowledgement goes to the computer entered.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    fn a_drop_after_a_retarget_goes_to_the_new_target() {
        let (mut task, mut events) = sending_to_b(Some(row_table()));
        task.peer_capabilities.insert(
            (C, C_SESSION),
            ROUTABLE_CAPABILITIES | roamkey_proto::CAP_FILE_DRAG_V1,
        );
        retarget_to_c(&mut task, Instant::now());
        while next_event(&mut events).is_some() {}
        let files = input_capture::file_drag::Files::Local(vec!["/example".into()]);
        task.deliver_drop(C, files.clone());
        assert_eq!(task.pending_drop, Some(files.clone()));
        task.state = State::Sending;
        task.pending_drop = None;
        task.deliver_drop(C, files);
        assert!(matches!(
            next_event(&mut events),
            Some(ICaptureEvent::FileDrop {
                target: DropTarget::Peer(C, C_SESSION, _),
                ..
            })
        ));
    }
}

/// Reliable input of the controlling computer (feature 007): the real session
/// loop with a scripted capture backend, against peers that answer over UDP
/// with the real receiving state machine.
#[cfg(test)]
mod reliable_tests {
    use super::command_ctrl_tests::capture_task_with_events;
    use super::*;
    use crate::client::ClientManager;
    use crate::reliable_input::ReceiveLog;
    use futures::FutureExt;
    use roamkey_ipc::arrangement::Cell as GridCell;
    use roamkey_proto::{InputFrame, PROTOCOL_CAPABILITIES};
    use std::path::PathBuf;
    use std::sync::Arc;
    use tokio::net::UdpSocket;

    const OLDER: u32 = PROTOCOL_CAPABILITIES & !CAP_RELIABLE_INPUT_V1;

    /// Runs a session with `script` on the capture side.
    struct Rig {
        task: CaptureTask,
        events: Receiver<ICaptureEvent>,
        requests: Sender<CaptureRequest>,
        clients: ClientManager,
        capture: InputCapture,
        dir: PathBuf,
    }

    impl Rig {
        async fn new(name: &str, script: &str) -> Self {
            static ENVIRONMENT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
            let dir = std::env::temp_dir().join(format!("rk007-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("script");
            let script = script.replace("$DIR", dir.to_str().unwrap());
            std::fs::write(&path, script).unwrap();
            let capture = {
                let _guard = ENVIRONMENT.lock().await;
                std::env::set_var("ROAMKEY_DUMMY_SCRIPT", &path);
                let capture = InputCapture::new(Some(input_capture::Backend::Dummy)).await;
                std::env::remove_var("ROAMKEY_DUMMY_SCRIPT");
                capture.unwrap()
            };
            let (mut task, events) = capture_task_with_events(None);
            let (requests, request_rx) = channel();
            task.request_rx = request_rx;
            let clients = ClientManager::default();
            let names = ["roamkey-reliable-test".to_owned()];
            let cert = webrtc_dtls::crypto::Certificate::generate_self_signed(names).unwrap();
            task.conn = RoamKeyConnection::new(cert, clients.clone(), Default::default());
            *task.release_bind.borrow_mut() =
                vec![scancode::Linux::KeyF11, scancode::Linux::KeyF12];
            Self {
                task,
                events,
                requests,
                clients,
                capture,
                dir,
            }
        }

        async fn peer(&mut self, capabilities: u32) -> Peer {
            let handle = self.clients.add_client();
            let mut peer = Peer {
                handle,
                clients: self.clients.clone(),
                conn: self.task.conn.sender_clone(),
                socket: UdpSocket::bind("127.0.0.1:0").await.unwrap(),
                capabilities,
                confirm_enter: true,
                execute: true,
                lose: 0,
                serial: 0,
                log: None,
                frames: 0,
                events: Vec::new(),
                left: None,
                kinds: Vec::new(),
                host_state: None,
                confirm_host_state: true,
            };
            // Otherwise the script may be faster than the Hello.
            let session = peer.connect().await;
            self.task
                .peer_capabilities
                .insert((handle, session), capabilities);
            peer
        }

        async fn barrier(&mut self, peer: &Peer, pos: Position) {
            let barrier =
                self.task
                    .add_capture(peer.handle, pos, CaptureType::Default, false, None);
            self.capture.create(barrier, pos).await.unwrap();
        }

        /// Run the session until `scenario` is over.
        async fn run<T>(&mut self, scenario: impl Future<Output = T>) -> T {
            tokio::select! {
                result = self.task.do_capture_session(&mut self.capture) => {
                    panic!("the session ended: {result:?}")
                }
                result = tokio::time::timeout(Duration::from_secs(15), scenario) => {
                    result.expect("the scenario takes too long")
                }
            }
        }

        fn go(&self) -> impl Fn(&str) + use<> {
            let dir = self.dir.clone();
            move |name| std::fs::write(dir.join(name), "").unwrap()
        }

        fn events(&mut self) -> Vec<ICaptureEvent> {
            std::iter::from_fn(|| self.events.recv().now_or_never().flatten()).collect()
        }

        fn undelivered(&mut self) -> Vec<(CaptureHandle, u64)> {
            self.events()
                .iter()
                .filter_map(|event| match event {
                    ICaptureEvent::InputUndelivered { handle, count } => Some((*handle, *count)),
                    _ => None,
                })
                .collect()
        }
    }

    impl Drop for Rig {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    struct Peer {
        handle: CaptureHandle,
        clients: ClientManager,
        conn: RoamKeyConnection,
        socket: UdpSocket,
        capabilities: u32,
        confirm_enter: bool,
        /// Whether input is executed, and so confirmed.
        execute: bool,
        /// Input frames to lose from now on.
        lose: usize,
        serial: u32,
        log: Option<ReceiveLog>,
        frames: usize,
        /// Executed input.
        events: Vec<Event>,
        left: Option<u64>,
        /// Tags of everything received, without repetitions in a row.
        kinds: Vec<u8>,
        /// Last lock state the host announced.
        host_state: Option<ProtoHostInputState>,
        /// Whether announced lock states are confirmed.
        confirm_host_state: bool,
    }

    impl Peer {
        async fn connect(&mut self) -> ConnectionSession {
            let session = self.open().await;
            self.say_hello();
            session
        }

        /// The new connection stands, but the `Hello` is still on its way.
        async fn open(&mut self) -> ConnectionSession {
            self.socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            let addr = self.socket.local_addr().unwrap();
            let sender = UdpSocket::bind("127.0.0.1:0").await.unwrap();
            sender.connect(addr).await.unwrap();
            let session = self
                .conn
                .open_test_session(self.handle, addr, Arc::new(sender))
                .await;
            session
        }

        fn say_hello(&self) {
            self.answer(ProtoEvent::Hello {
                magic: roamkey_proto::PROTOCOL_MAGIC,
                commit: *b"deadbeef",
                capabilities: self.capabilities,
            });
        }

        async fn disconnect(&self) {
            self.conn.close_test_session(self.handle).await;
        }

        fn answer(&self, event: ProtoEvent) {
            self.conn.receive_in_test(self.handle, event);
        }

        fn confirm_enter(&mut self) {
            self.confirm_enter = true;
            self.log = Some(ReceiveLog::new(self.serial, Instant::now()));
            self.answer(ProtoEvent::HandoverAck {
                serial: self.serial,
                warp: HandoverWarpStatus::Applied,
            });
        }

        /// Answer until `done`, or for `time`.
        async fn serve(&mut self, time: Duration, done: impl Fn(&Peer) -> bool) {
            let deadline = tokio::time::Instant::now() + time;
            while !done(self) {
                let mut buf = [0; 2048];
                let received = tokio::time::timeout_at(deadline, self.socket.recv(&mut buf));
                let Ok(len) = received.await else { return };
                self.receive(&buf[..len.unwrap()]);
            }
        }

        /// As [`Self::serve`], but `done` has to happen.
        async fn until(&mut self, what: &str, done: impl Fn(&Peer) -> bool) {
            self.serve(Duration::from_secs(8), &done).await;
            assert!(done(self), "{what} did not happen");
        }

        fn receive(&mut self, bytes: &[u8]) {
            if self.kinds.last() != Some(&bytes[0]) {
                self.kinds.push(bytes[0]);
            }
            let event = roamkey_proto::decode_input_frame(bytes)
                .or_else(|_| roamkey_proto::decode_fixed_event(bytes))
                .unwrap();
            match event {
                ProtoEvent::HandoverEnter { serial, .. } => {
                    if serial > self.serial {
                        self.serial = serial;
                        self.left = None;
                    }
                    if self.confirm_enter && self.log.as_ref().is_none_or(|l| l.serial() != serial)
                    {
                        self.confirm_enter();
                    }
                }
                ProtoEvent::ExitEdges { serial, rev, .. } => {
                    self.answer(ProtoEvent::ExitEdgesAck { serial, rev });
                }
                ProtoEvent::InputFrame(frame) => self.frame(frame),
                ProtoEvent::InputLeave {
                    serial,
                    mode,
                    last_seq,
                } => {
                    match self.log.as_mut().filter(|log| log.serial() == serial) {
                        Some(log) => {
                            // Executed at once here, so there is nothing to void.
                            let _ = log.leave(last_seq, mode, Instant::now());
                        }
                        None => self.answer(ProtoEvent::HandoverLeaveAck { serial }),
                    }
                    self.finish_leave();
                }
                ProtoEvent::HostInputState { state, generation } => {
                    self.host_state = Some(state);
                    if self.confirm_host_state {
                        self.answer(ProtoEvent::HostInputStateAck { state, generation });
                    }
                }
                ProtoEvent::HandoverInput { event, .. } => self.events.push(event),
                ProtoEvent::HandoverLeave { serial, .. } => {
                    self.left = Some(0);
                    self.answer(ProtoEvent::HandoverLeaveAck { serial });
                }
                _ => {}
            }
        }

        fn frame(&mut self, frame: InputFrame) {
            self.frames += 1;
            if self.lose > 0 {
                self.lose -= 1;
                return;
            }
            let Some(log) = self.log.as_mut().filter(|_| self.execute) else {
                return;
            };
            let now = Instant::now();
            if let Some(batch) = log.accept(frame, now, Some) {
                if let Some((last, _)) = batch.numbered().last() {
                    log.applied(batch.attempt, last, now);
                }
                self.events.extend(batch.events.into_iter().flatten());
            }
            if let Some(applied_seq) = log.poll_ack(now + Duration::from_millis(10)) {
                let serial = log.serial();
                self.answer(ProtoEvent::InputAck {
                    serial,
                    applied_seq,
                });
            }
            self.finish_leave();
        }

        fn finish_leave(&mut self) {
            if let Some(leave) = self.log.as_ref().and_then(ReceiveLog::leave_ready) {
                let serial = self.log.take().unwrap().serial();
                self.left = Some(leave.last_seq);
                self.answer(ProtoEvent::HandoverLeaveAck { serial });
            }
        }

        fn keys(&self) -> Vec<(u32, u8)> {
            self.events
                .iter()
                .filter_map(|event| match event {
                    Event::Keyboard(KeyboardEvent::Key { key, state, .. }) => Some((*key, *state)),
                    _ => None,
                })
                .collect()
        }

        fn pressed(&self) -> Vec<u32> {
            let presses = self.keys().into_iter().filter(|(_, state)| *state == 1);
            presses.map(|(key, _)| key).collect()
        }
    }

    fn type_keys(keys: impl IntoIterator<Item = u32>) -> String {
        keys.into_iter()
            .map(|key| format!("key {key} down\nkey {key} up\n"))
            .collect()
    }

    async fn local<T>(test: impl Future<Output = T>) -> T {
        tokio::task::LocalSet::new().run_until(test).await
    }

    const SECOND: Duration = Duration::from_secs(1);

    #[tokio::test]
    async fn lost_frames_are_repeated_without_further_input() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\n{}waitfile $DIR/leave\nrelease\n",
                type_keys([30, 48])
            );
            let mut rig = Rig::new("lost", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.lose = 4;
                peer.until("the last key", |p| p.keys().len() == 4).await;
                go("leave");
                peer.until("the end", |p| p.left.is_some()).await;
                // The last answer has to get back.
                peer.serve(Duration::from_millis(50), |_| false).await;
            })
            .await;
            assert_eq!(peer.keys(), [(30, 1), (30, 0), (48, 1), (48, 0)]);
            assert_eq!(peer.left, Some(5), "four keys and the cleared modifiers");
            assert!(rig.undelivered().is_empty());
            assert!(rig.task.reliable.is_idle());
        })
        .await;
    }

    #[tokio::test]
    async fn keys_typed_before_the_confirmation_arrive_in_order() {
        local(async {
            let script = format!("waitfile $DIR/go\nbegin left\n{}", type_keys(2..12));
            let mut rig = Rig::new("early", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.confirm_enter = false;
                peer.serve(Duration::from_millis(250), |_| false).await;
                assert_eq!(peer.frames, 0, "nothing goes out before");
                peer.confirm_enter();
                peer.until("all keys", |p| p.keys().len() == 20).await;
            })
            .await;
            assert_eq!(peer.pressed(), (2..12).collect::<Vec<_>>());
        })
        .await;
    }

    #[tokio::test]
    async fn input_up_to_the_end_of_the_capture_belongs_to_the_computer_left() {
        local(async {
            // The peer gives the control back; the backend stops 150 ms later.
            let script = format!(
                "stoplag 150\nwaitfile $DIR/go\nbegin left\n{}waitfile $DIR/tail\n{}wait 300\n{}\
                 begin left\n{}",
                type_keys([30]),
                type_keys([48, 46]),
                type_keys([18]),
                type_keys([33]),
            );
            let mut rig = Rig::new("trailing", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the first key", |p| p.keys().len() == 2).await;
                let serial = peer.serial;
                peer.answer(ProtoEvent::HandoverLeave {
                    serial,
                    mode: LEAVE_RELEASE_ONLY,
                });
                peer.serve(Duration::from_millis(20), |_| false).await;
                go("tail");
                peer.until("the end", |p| p.left.is_some()).await;
                assert_eq!(peer.pressed(), [30, 48, 46]);
                assert_eq!(peer.left, Some(7));
                // The next visit is a new control.
                peer.until("the next visit", |p| p.pressed().contains(&33))
                    .await;
                assert!(peer.serial > serial);
            })
            .await;
            assert_eq!(peer.pressed(), [30, 48, 46, 33], "18 was typed at home");
            assert!(rig.undelivered().is_empty());
        })
        .await;
    }

    #[tokio::test]
    async fn a_missing_end_of_the_capture_is_not_waited_for_long() {
        local(async {
            let script = "stoplag 60000\nwaitfile $DIR/go\nbegin left\nkey 30 down\n";
            let mut rig = Rig::new("marker", script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the key", |p| p.keys().len() == 1).await;
                let released = Instant::now();
                peer.answer(ProtoEvent::HandoverLeave {
                    serial: peer.serial,
                    mode: LEAVE_RELEASE_ONLY,
                });
                peer.until("the end", |p| p.left.is_some()).await;
                assert!(released.elapsed() >= STOP_TIMEOUT);
                assert!(released.elapsed() < STOP_TIMEOUT * 2);
            })
            .await;
            assert_eq!(peer.keys(), [(30, 1), (30, 0)], "released at the end");
        })
        .await;
    }

    /// Host – B – C in a row, both reachable from the right edge.
    async fn row(name: &str, script: &str) -> (Rig, Peer, Peer) {
        let mut rig = Rig::new(name, script).await;
        let b = rig.peer(PROTOCOL_CAPABILITIES).await;
        let c = rig.peer(PROTOCOL_CAPABILITIES).await;
        rig.barrier(&b, Position::Right).await;
        let table = RouteTable::from_cells([
            (b.handle, GridCell::new(1, 0)),
            (c.handle, GridCell::new(2, 0)),
        ]);
        rig.task.apply_routes(table, &|_| true);
        (rig, b, c)
    }

    fn typing(keys: impl IntoIterator<Item = u32>) -> String {
        keys.into_iter()
            .map(|key| format!("key {key} down\nwait 4\nkey {key} up\nwait 4\n"))
            .collect()
    }

    fn cross_to_c(b: &Peer) {
        b.answer(ProtoEvent::EdgeExit {
            serial: b.serial,
            side: roamkey_proto::Position::Right,
            fraction: Some(0.5),
        });
    }

    #[tokio::test]
    async fn crossing_to_the_next_computer_splits_the_keys_between_both() {
        local(async {
            let script = format!("waitfile $DIR/go\nbegin right\n{}", typing(2..50));
            let (mut rig, mut b, mut c) = row("cross", &script).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                b.until("some keys", |p| p.pressed().len() >= 10).await;
                b.lose = 2;
                cross_to_c(&b);
                tokio::join!(
                    b.until("the end on B", |p| p.left.is_some()),
                    c.until("the last key", |p| p.keys().last() == Some(&(49, 0))),
                );
            })
            .await;
            let (mut on_b, on_c) = (b.pressed(), c.pressed());
            // Only a key held at that moment is pressed again on C.
            if on_b.last() == on_c.first() {
                on_b.pop();
            }
            assert!(!on_b.is_empty() && !on_c.is_empty());
            on_b.extend(on_c);
            assert_eq!(on_b, (2..50).collect::<Vec<_>>());
            assert!(rig.undelivered().is_empty());
        })
        .await;
    }

    #[tokio::test]
    async fn keys_for_a_computer_that_does_not_answer_go_to_the_previous_one() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin right\nwaitfile $DIR/type\n{}",
                typing(2..12)
            );
            let (mut rig, mut b, mut c) = row("fallback", &script).await;
            c.confirm_enter = false;
            let go = rig.go();
            rig.run(async {
                go("go");
                b.until("the first visit", |p| p.log.is_some()).await;
                cross_to_c(&b);
                c.until("the enter request", |p| p.serial != 0).await;
                go("type");
                tokio::join!(
                    b.until("all keys on B", |p| p.keys().len() == 20),
                    c.serve(SECOND, |_| false),
                );
            })
            .await;
            assert_eq!(b.pressed(), (2..12).collect::<Vec<_>>());
            assert!(c.keys().is_empty());
            assert!(rig.undelivered().is_empty());
        })
        .await;
    }

    #[tokio::test]
    async fn a_connection_restored_in_time_goes_on_where_it_broke() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\n{}waitfile $DIR/offline\n{}waitfile $DIR/back\n{}",
                type_keys([30]),
                type_keys(2..8),
                type_keys([48]),
            );
            let mut rig = Rig::new("resume", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the first key", |p| p.keys().len() == 2).await;
                let serial = peer.serial;
                peer.disconnect().await;
                go("offline");
                tokio::time::sleep(3 * SECOND).await;
                peer.connect().await;
                peer.until("the keys typed meanwhile", |p| p.keys().len() == 14)
                    .await;
                go("back");
                peer.until("further keys", |p| p.keys().len() == 16).await;
                assert_eq!(peer.serial, serial, "never entered again");
            })
            .await;
            assert_eq!(peer.pressed(), [30, 2, 3, 4, 5, 6, 7, 48]);
            assert_eq!(peer.left, None);
            assert_eq!(rig.task.active_client, Some(peer.handle));
            let events = rig.events();
            assert!(
                events
                    .iter()
                    .any(|e| matches!(e, ICaptureEvent::ControlResumed(h) if *h == peer.handle))
            );
        })
        .await;
    }

    #[tokio::test]
    async fn after_five_seconds_offline_the_user_is_told_how_many_keys_are_lost() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\n{}waitfile $DIR/offline\nkey 42 down\n{}",
                type_keys([30]),
                type_keys(2..9)
            );
            let mut rig = Rig::new("offline", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the first key", |p| p.keys().len() == 2).await;
                peer.disconnect().await;
                go("offline");
                tokio::time::sleep(GIVE_UP_AFTER - SECOND / 2).await;
            })
            .await;
            assert_eq!(rig.task.active_client, Some(peer.handle), "not earlier");
            rig.run(async {
                tokio::time::sleep(SECOND).await;
                // Too late: it is told to end the control, and gets no keys.
                peer.connect().await;
                peer.until("the end", |p| p.left.is_some()).await;
            })
            .await;
            assert_eq!(rig.task.active_client, None);
            assert_eq!(rig.undelivered(), [(peer.handle, 7)], "Shift doesn't count");
            assert_eq!(peer.pressed(), [30]);
            assert_eq!(peer.left, Some(2));
        })
        .await;
    }

    /// Types a key every 100 ms. The network goes after the first ten, which is
    /// noticed 2.5 seconds later. Returns the moment it went.
    async fn typing_while_the_network_goes(name: &str) -> (Rig, Peer, Instant) {
        let keys: String = (0..80)
            .map(|n| format!("key {0} down\nkey {0} up\nwait 100\n", 2 + n % 40))
            .collect();
        let mut rig = Rig::new(name, &format!("waitfile $DIR/go\nbegin left\n{keys}")).await;
        let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
        rig.barrier(&peer, Position::Left).await;
        let go = rig.go();
        let gone = rig
            .run(async {
                go("go");
                peer.until("some keys", |p| p.pressed().len() >= 10).await;
                peer.serve(SECOND / 50, |_| false).await;
                let gone = Instant::now();
                tokio::time::sleep(SECOND * 5 / 2).await;
                peer.disconnect().await;
                gone
            })
            .await;
        (rig, peer, gone)
    }

    async fn at(time: Instant) {
        tokio::time::sleep_until(time.into()).await;
    }

    #[tokio::test]
    async fn the_control_ends_5_seconds_after_the_network_went() {
        local(async {
            let (mut rig, peer, gone) = typing_while_the_network_goes("gone").await;
            rig.run(at(gone + SECOND * 48 / 10)).await;
            assert_eq!(rig.task.active_client, Some(peer.handle), "not earlier");
            rig.run(at(gone + SECOND * 53 / 10)).await;
            assert_eq!(rig.task.active_client, None);
            let undelivered = rig.undelivered();
            assert!(
                matches!(undelivered[..], [(handle, 45..=52)] if handle == peer.handle),
                "{undelivered:?}"
            );
        })
        .await;
    }

    #[tokio::test]
    async fn a_network_gone_for_less_than_5_seconds_loses_nothing() {
        local(async {
            // Back after 4.5 seconds, and after 4.9 with a slow handshake.
            for (name, back, hello) in [("back", 45, 45), ("late", 49, 54)] {
                let (mut rig, mut peer, gone) = typing_while_the_network_goes(name).await;
                rig.run(async {
                    at(gone + SECOND * back / 10).await;
                    peer.open().await;
                    at(gone + SECOND * hello / 10).await;
                    peer.say_hello();
                    peer.until("all keys", |p| p.pressed().len() == 80).await;
                })
                .await;
                assert_eq!(rig.task.active_client, Some(peer.handle));
                let typed: Vec<_> = (0..80).map(|n| 2 + n % 40).collect();
                assert_eq!(peer.pressed(), typed);
                assert!(rig.undelivered().is_empty());
            }
        })
        .await;
    }

    #[tokio::test]
    async fn new_connections_that_break_again_do_not_extend_the_wait() {
        local(async {
            let (mut rig, mut peer, gone) = typing_while_the_network_goes("breaking").await;
            rig.run(async {
                for round in 0..8 {
                    at(gone + SECOND * (30 + 4 * round) / 10).await;
                    peer.open().await;
                    tokio::time::sleep(SECOND / 5).await;
                    peer.disconnect().await;
                }
            })
            .await;
            // 5 seconds, and one more at most if it was just connected then.
            assert!(gone.elapsed() < SECOND * 62 / 10);
            assert_eq!(rig.task.active_client, None);
            assert_eq!(rig.undelivered().len(), 1);
        })
        .await;
    }

    #[tokio::test]
    async fn the_shortcut_works_at_once_while_offline() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\n{}waitfile $DIR/offline\n{}\
                 key 87 down\nkey 88 down\nkey 88 down\nkey 88 up\nkey 87 up\n{}",
                type_keys([30]),
                type_keys([48]),
                type_keys([46]),
            );
            let mut rig = Rig::new("chord", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the first key", |p| p.keys().len() == 2).await;
                peer.disconnect().await;
                go("offline");
                tokio::time::sleep(SECOND / 4).await;
            })
            .await;
            assert_eq!(rig.task.active_client, None);
            assert!(!rig.capture.keys_pressed(&[scancode::Linux::KeyF12]));
            // What was typed before is still delivered if the peer comes back.
            rig.run(async {
                peer.connect().await;
                peer.until("the end", |p| p.left.is_some()).await;
            })
            .await;
            assert_eq!(peer.pressed(), [30, 48, 87], "not the key ending the chord");
            assert!(rig.undelivered().is_empty());
        })
        .await;
    }

    #[tokio::test]
    async fn repeats_of_the_key_that_ends_the_chord_are_not_forwarded() {
        local(async {
            let script = "stoplag 100\nwaitfile $DIR/go\nbegin left\nwaitfile $DIR/type\n\
                          key 87 down\nkey 88 down\nkey 88 up\nkey 88 down\nkey 30 down\nkey 30 up\n";
            let mut rig = Rig::new("chord-tail", script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the visit", |p| p.log.is_some()).await;
                tokio::time::sleep(SECOND / 20).await;
                go("type");
                peer.until("the end", |p| p.left.is_some()).await;
            })
            .await;
            assert_eq!(peer.pressed(), [87, 30]);
            assert_eq!(peer.keys().last(), Some(&(87, 0)));
        })
        .await;
    }

    #[tokio::test]
    async fn a_peer_that_lost_the_control_ends_it_at_once() {
        local(async {
            let script = format!("waitfile $DIR/go\nbegin left\n{}", type_keys([30, 48, 46]));
            let mut rig = Rig::new("lost-ownership", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            peer.execute = false;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("a frame", |p| p.frames > 5).await;
                peer.answer(ProtoEvent::OwnershipLost {
                    serial: peer.serial,
                });
                peer.serve(SECOND / 5, |_| false).await;
            })
            .await;
            assert_eq!(rig.task.active_client, None);
            assert!(rig.task.reliable.is_idle(), "nothing more to say to it");
            assert_eq!(rig.undelivered(), [(peer.handle, 3)]);
        })
        .await;
    }

    #[tokio::test]
    async fn a_peer_that_can_not_execute_input_gets_five_seconds() {
        local(async {
            let script = format!("waitfile $DIR/go\nbegin left\n{}", type_keys([30, 48]));
            let mut rig = Rig::new("disabled", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            peer.execute = false;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("a frame", |p| p.frames > 0).await;
                // As its Pong says when the permission is withdrawn. Input is
                // still sent: the permission may come back.
                peer.clients.set_alive(peer.handle, false);
                let (frames, since) = (peer.frames, Instant::now());
                peer.until("the end", |p| p.left.is_some()).await;
                assert!(peer.frames > frames + 10);
                assert!(since.elapsed() > GIVE_UP_AFTER - SECOND / 2);
            })
            .await;
            assert_eq!(rig.undelivered(), [(peer.handle, 2)]);
            assert_eq!(peer.left, Some(0), "nothing was executed");
        })
        .await;
    }

    #[tokio::test]
    async fn an_enter_request_that_is_never_confirmed_reports_its_keys() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\n{}wait 300\nrelease\n",
                type_keys([30, 48])
            );
            let mut rig = Rig::new("unconfirmed", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            peer.confirm_enter = false;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.serve(SECOND, |_| false).await;
            })
            .await;
            assert_eq!(rig.undelivered(), [(peer.handle, 2)]);
            assert!(rig.task.reliable.is_idle(), "the peer confirmed the leave");
            assert_eq!(peer.frames, 0);
        })
        .await;
    }

    /// A computer that is not ready (display asleep, no permission yet) never
    /// confirms the enter request. The user gets the mouse back even without
    /// having typed or moved anything, and pushing against the edge again does
    /// not take it away at once.
    #[tokio::test]
    async fn a_computer_that_does_not_answer_gives_the_mouse_back() {
        for capabilities in [PROTOCOL_CAPABILITIES, OLDER] {
            local(async {
                let script = "waitfile $DIR/go\nbegin left\nwaitfile $DIR/again\nbegin left\n\
                              waitfile $DIR/later\nbegin left\n";
                let name = format!("no-answer-{capabilities}");
                let mut rig = Rig::new(&name, script).await;
                let mut peer = rig.peer(capabilities).await;
                peer.confirm_enter = false;
                rig.barrier(&peer, Position::Left).await;
                let go = rig.go();
                rig.run(async {
                    go("go");
                    peer.serve(GIVE_UP_AFTER - SECOND, |_| false).await;
                })
                .await;
                assert_eq!(rig.task.active_client, Some(peer.handle), "too early");
                rig.run(peer.serve(SECOND + SECOND / 2, |_| false)).await;
                assert_eq!(rig.task.active_client, None, "still captured");

                let refused = peer.serial;
                rig.run(async {
                    go("again");
                    peer.serve(SECOND / 2, |_| false).await;
                })
                .await;
                assert_eq!(rig.task.active_client, None, "captured again at once");
                assert_eq!(peer.serial, refused, "nothing was asked");

                rig.run(async {
                    peer.serve(ENTRY_COOLDOWN, |_| false).await;
                    peer.confirm_enter = true;
                    go("later");
                    peer.until("the visit", |p| p.log.is_some()).await;
                    tokio::time::sleep(SECOND / 20).await;
                })
                .await;
                assert_eq!(rig.task.active_client, Some(peer.handle));
                assert_eq!(rig.task.state, State::Sending);
            })
            .await;
        }
    }

    /// The display of the other computer needs a moment to wake up.
    #[tokio::test]
    async fn a_computer_that_wakes_up_in_time_is_entered() {
        local(async {
            let script = format!("waitfile $DIR/go\nbegin left\n{}", type_keys([30, 48]));
            let mut rig = Rig::new("wakes-up", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            peer.confirm_enter = false;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.serve(SECOND * 3, |_| false).await;
                peer.confirm_enter = true;
                peer.until("the keys", |p| p.keys().len() == 4).await;
            })
            .await;
            assert_eq!(peer.pressed(), [30, 48]);
            assert_eq!(rig.task.active_client, Some(peer.handle));
        })
        .await;
    }

    /// The host is locked while it controls B, whose confirmation of the
    /// unlock is lost, and later once more while it controls C. B must not
    /// keep the lock: it ignores every entry until it hears of the unlock.
    #[tokio::test]
    async fn every_computer_that_heard_of_the_lock_hears_of_the_unlock() {
        local(async {
            let mut rig = Rig::new("two-locked", "").await;
            let mut b = rig.peer(PROTOCOL_CAPABILITIES).await;
            let mut c = rig.peer(PROTOCOL_CAPABILITIES).await;
            b.confirm_host_state = false;
            for handle in [b.handle, c.handle] {
                rig.task.active_client = Some(handle);
                rig.task.active_session = rig.task.conn.current_session(handle);
                for state in [HostInputState::Locked, HostInputState::Unlocked] {
                    rig.task
                        .handle_host_input_state(&mut rig.capture, state)
                        .await
                        .unwrap();
                }
            }
            // What was sent so far is lost.
            b.serve(SECOND / 10, |_| false).await;
            b.host_state = Some(ProtoHostInputState::Locked);
            b.confirm_host_state = true;
            rig.run(async {
                let unlocked = |p: &Peer| p.host_state == Some(ProtoHostInputState::Unlocked);
                b.until("the unlock of B", unlocked).await;
                c.until("the unlock of C", unlocked).await;
                tokio::time::sleep(SECOND / 20).await;
            })
            .await;
            assert!(rig.task.lock_recovery_clients.is_empty(), "both confirmed");
        })
        .await;
    }

    #[tokio::test]
    async fn a_full_queue_ends_the_control() {
        local(async {
            let mut rig = Rig::new("full", "begin left\n").await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            peer.execute = false;
            rig.barrier(&peer, Position::Left).await;
            rig.run(peer.until("the visit", |p| p.log.is_some())).await;
            rig.run(tokio::time::sleep(SECOND / 20)).await;
            let control = rig.task.reliable.active.as_mut().unwrap();
            for i in 0..3000 {
                for state in [1, 0] {
                    let key = KeyboardEvent::Key {
                        time: 0,
                        key: 30 + i % 2,
                        state,
                    };
                    control.push(&Event::Keyboard(key), Instant::now());
                }
            }
            rig.run(peer.until("the end", |p| p.left.is_some())).await;
            assert_eq!(rig.task.active_client, None);
            assert_eq!(rig.undelivered(), [(peer.handle, 3000)]);
        })
        .await;
    }

    #[tokio::test]
    async fn a_removed_peer_is_not_waited_for() {
        local(async {
            let script = format!("waitfile $DIR/go\nbegin left\n{}", type_keys([30]));
            let mut rig = Rig::new("removed", &script).await;
            let requests = rig.requests.clone();
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            peer.execute = false;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("a frame", |p| p.frames > 2).await;
                requests
                    .send(CaptureRequest::PeerRemoved(peer.handle))
                    .unwrap();
                peer.disconnect().await;
                tokio::time::sleep(SECOND / 5).await;
            })
            .await;
            assert_eq!(rig.task.active_client, None);
            assert!(rig.task.reliable.is_idle());
            assert_eq!(rig.undelivered(), [(peer.handle, 1)]);
        })
        .await;
    }

    #[tokio::test]
    async fn a_peer_that_comes_back_with_an_older_version_can_not_go_on() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\nwaitfile $DIR/offline\n{}",
                type_keys([30, 48])
            );
            let mut rig = Rig::new("downgrade", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the visit", |p| p.log.is_some()).await;
                tokio::time::sleep(SECOND / 20).await;
                peer.disconnect().await;
                go("offline");
                tokio::time::sleep(SECOND / 5).await;
                peer.capabilities = OLDER;
                peer.connect().await;
                tokio::time::sleep(SECOND / 5).await;
            })
            .await;
            assert_eq!(rig.task.active_client, None);
            assert_eq!(rig.undelivered(), [(peer.handle, 2)]);
        })
        .await;
    }

    #[tokio::test]
    async fn an_older_peer_gets_input_the_old_way() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\n{}waitfile $DIR/leave\nrelease\n",
                type_keys([30, 48])
            );
            let mut rig = Rig::new("older", &script).await;
            let mut peer = rig.peer(OLDER).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("the keys", |p| p.keys().len() == 4).await;
                assert!(peer.kinds.iter().all(|kind| *kind < 38));
                go("leave");
                peer.until("the end", |p| p.left.is_some()).await;
                assert!(peer.kinds.iter().all(|kind| *kind < 38));
            })
            .await;
            assert!(rig.task.reliable.is_idle());

            // And loses the control with the connection.
            let mut rig = Rig::new("older-lost", "begin left\nkey 30 down\n").await;
            let mut peer = rig.peer(OLDER).await;
            rig.barrier(&peer, Position::Left).await;
            rig.run(async {
                peer.until("the key", |p| p.keys().len() == 1).await;
                peer.disconnect().await;
                tokio::time::sleep(SECOND / 20).await;
            })
            .await;
            assert_eq!(rig.task.active_client, None);
            assert!(rig.undelivered().is_empty());
        })
        .await;
    }

    /// Coming back within the 5 seconds, a computer gets a second barrier at
    /// the edge that is grabbing.
    #[tokio::test]
    async fn a_second_barrier_at_the_edge_does_not_double_the_input() {
        local(async {
            let script = format!(
                "waitfile $DIR/go\nbegin left\n{}waitfile $DIR/type\n{}move 5 0\n{}",
                type_keys([30]),
                type_keys([48, 46]),
                type_keys([32]),
            );
            let mut rig = Rig::new("two-barriers", &script).await;
            let mut peer = rig.peer(OLDER).await;
            rig.barrier(&peer, Position::Left).await;
            let go = rig.go();
            let requests = rig.requests.clone();
            let handle = peer.handle;
            rig.run(async {
                go("go");
                peer.until("the first key", |p| p.keys().len() == 2).await;
                requests
                    .send(CaptureRequest::Create(
                        handle,
                        Position::Left,
                        CaptureType::Default,
                        false,
                        None,
                    ))
                    .unwrap();
                tokio::time::sleep(SECOND / 10).await;
                go("type");
                peer.until("the last key", |p| p.keys().last() == Some(&(32, 0)))
                    .await;
            })
            .await;
            assert_eq!(peer.pressed(), [30, 48, 46, 32]);
        })
        .await;
    }

    #[cfg(any(target_os = "macos", windows))]
    #[tokio::test]
    async fn dropped_files_follow_the_motion_before_them() {
        local(async {
            let mut rig = Rig::new("drop", "begin left\nmove 40 0\n").await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            peer.execute = false;
            rig.barrier(&peer, Position::Left).await;
            rig.run(peer.until("the motion", |p| p.frames > 0)).await;
            let files = input_capture::file_drag::Files::Local(vec!["/example".into()]);
            rig.task.deliver_drop(peer.handle, files);
            rig.run(peer.serve(SECOND / 10, |_| false)).await;
            let dropped = |events: Vec<ICaptureEvent>| {
                events
                    .iter()
                    .any(|e| matches!(e, ICaptureEvent::FileDrop { .. }))
            };
            assert!(!dropped(rig.events()));
            peer.execute = true;
            rig.run(async {
                peer.until("the motion", |p| !p.events.is_empty()).await;
                tokio::time::sleep(SECOND / 20).await;
            })
            .await;
            assert!(dropped(rig.events()));
        })
        .await;
    }

    #[tokio::test]
    async fn quitting_gives_the_last_keys_a_chance() {
        local(async {
            let script = format!("waitfile $DIR/go\nbegin left\n{}", type_keys([30, 48]));
            let mut rig = Rig::new("quit", &script).await;
            let mut peer = rig.peer(PROTOCOL_CAPABILITIES).await;
            rig.barrier(&peer, Position::Left).await;
            peer.lose = 3;
            let go = rig.go();
            rig.run(async {
                go("go");
                peer.until("a lost frame", |p| p.frames >= 1).await;
            })
            .await;
            rig.task.release_capture(&mut rig.capture).await.unwrap();
            rig.task.collect_trailing(&mut rig.capture).await;
            tokio::join!(
                rig.task.finish_departing(),
                peer.until("the end", |p| p.left.is_some())
            );
            assert_eq!(peer.pressed(), [30, 48]);
            assert!(rig.undelivered().is_empty());
        })
        .await;
    }
}
