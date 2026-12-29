use async_trait::async_trait;
use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

use input_event::{
    ClipboardEvent, Event, KeyboardEvent, PointerEvent,
    display::{DisplayEdge, DisplayLayout},
};

use crate::clipboard::ClipboardEmulation;
use crate::key_lease::{HandleLease, ModifierSnapshot, Renewal};

pub use self::error::{EmulationCreationError, EmulationError, InputEmulationError};

#[cfg(windows)]
mod windows;

#[cfg(all(unix, feature = "x11", not(target_os = "macos")))]
mod x11;

#[cfg(all(unix, feature = "wlroots", not(target_os = "macos")))]
mod wlroots;

#[cfg(all(unix, feature = "remote_desktop_portal", not(target_os = "macos")))]
mod xdg_desktop_portal;

#[cfg(all(unix, feature = "libei", not(target_os = "macos")))]
mod libei;

#[cfg(target_os = "macos")]
mod macos;

pub mod clipboard;
/// fallback input emulation (logs events)
mod dummy;
mod error;
mod key_lease;
#[cfg(any(target_os = "macos", windows, test))]
mod key_repeat;

pub type EmulationHandle = u64;

/// Who produces auto-repeat for a held key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RepeatMode {
    /// The backend synthesizes repeats itself and can pause them through
    /// [`Emulation::set_repeat_confirmed`] (macOS, Windows).
    #[cfg_attr(not(any(target_os = "macos", windows, test)), allow(dead_code))]
    Synthesized,
    /// The system repeats injected keys and cannot be paused (Linux, dummy).
    System,
}

/// Result of an entry-edge cursor warp.
///
/// `Applied` carries the exact display snapshot used to project the target so
/// the caller can publish matching topology metadata in the same handover
/// transaction. `Unsupported` means this backend cannot report/project an
/// absolute cursor position; ownership transfer may still proceed without a
/// landing warp.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EdgeWarpOutcome {
    Applied(DisplayLayout),
    Unsupported,
}

fn edge_warp_projection(
    layout: &DisplayLayout,
    edge: DisplayEdge,
    cross_fraction: f64,
) -> Option<((i32, i32), (i32, i32))> {
    let bounds = layout.bounds()?;
    let global = layout.project_fraction(edge, cross_fraction)?;
    let origin = bounds.origin();
    let relative = (
        i32::try_from(i64::from(global.0) - i64::from(origin.0)).ok()?,
        i32::try_from(i64::from(global.1) - i64::from(origin.1)).ok()?,
    );
    Some((global, relative))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Backend {
    #[cfg(all(unix, feature = "wlroots", not(target_os = "macos")))]
    Wlroots,
    #[cfg(all(unix, feature = "libei", not(target_os = "macos")))]
    Libei,
    #[cfg(all(unix, feature = "remote_desktop_portal", not(target_os = "macos")))]
    Xdp,
    #[cfg(all(unix, feature = "x11", not(target_os = "macos")))]
    X11,
    #[cfg(windows)]
    Windows,
    #[cfg(target_os = "macos")]
    MacOs,
    Dummy,
}

impl Display for Backend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            #[cfg(all(unix, feature = "wlroots", not(target_os = "macos")))]
            Backend::Wlroots => write!(f, "wlroots"),
            #[cfg(all(unix, feature = "libei", not(target_os = "macos")))]
            Backend::Libei => write!(f, "libei"),
            #[cfg(all(unix, feature = "remote_desktop_portal", not(target_os = "macos")))]
            Backend::Xdp => write!(f, "xdg-desktop-portal"),
            #[cfg(all(unix, feature = "x11", not(target_os = "macos")))]
            Backend::X11 => write!(f, "X11"),
            #[cfg(windows)]
            Backend::Windows => write!(f, "windows"),
            #[cfg(target_os = "macos")]
            Backend::MacOs => write!(f, "macos"),
            Backend::Dummy => write!(f, "dummy"),
        }
    }
}

/// Per-handle receive-side post-processing applied to forwarded
/// events before they reach the platform emulation backend.
///
/// `roamkey-ipc::IncomingPeerConfig` is the persistent form of
/// these preferences (keyed by TLS fingerprint). The conversion
/// happens in `src/emulation.rs`, so this crate stays decoupled
/// from the IPC layer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReceivePostProcessing {
    /// Sign-flip scroll deltas before injection.
    pub natural_scroll: bool,
    /// Linear multiplier on motion deltas. 1.0 = passthrough.
    pub mouse_sensitivity: f64,
}

impl Default for ReceivePostProcessing {
    fn default() -> Self {
        Self {
            natural_scroll: false,
            mouse_sensitivity: 1.0,
        }
    }
}

pub struct InputEmulation {
    emulation: Box<dyn Emulation>,
    handles: HashSet<EmulationHandle>,
    pressed_keys: HashMap<EmulationHandle, HashSet<u32>>,
    /// Per-handle receive-side post-processing. Populated by the
    /// upper layer before each event is consumed; missing entries
    /// resolve to `ReceivePostProcessing::default()` (passthrough).
    post_processing: HashMap<EmulationHandle, ReceivePostProcessing>,
    /// Cross-platform clipboard sink. Populated lazily on first
    /// access; backends don't need to know clipboards exist.
    /// `None` when the platform clipboard couldn't be opened (e.g.
    /// headless CI, Wayland session without compositor support).
    clipboard: Option<ClipboardEmulation>,
    /// Key lease state of every handle whose lease is on; absent = off.
    /// May exist before the handle is created.
    leases: HashMap<EmulationHandle, HandleLease>,
}

fn key_event(key: u32, state: u8) -> Event {
    Event::Keyboard(KeyboardEvent::Key {
        time: 0,
        key,
        state,
    })
}

fn modifiers_event(snapshot: ModifierSnapshot) -> Event {
    Event::Keyboard(KeyboardEvent::Modifiers {
        depressed: snapshot.depressed,
        latched: snapshot.latched,
        locked: snapshot.locked,
        group: snapshot.group,
    })
}

/// Backends tried, in order, when none is configured. Deliberately excludes
/// [`Backend::Dummy`]: it accepts and discards every event while reporting
/// emulation as available, so falling back to it (e.g. on macOS before
/// Accessibility is granted) lets a sender hand the pointer to a device that
/// silently swallows it. With no real backend, creation fails instead and the
/// device reports emulation as disabled, which makes senders refuse to cross.
/// Dummy remains available when selected explicitly.
fn auto_backends() -> Vec<Backend> {
    vec![
        #[cfg(all(unix, feature = "wlroots", not(target_os = "macos")))]
        Backend::Wlroots,
        #[cfg(all(unix, feature = "libei", not(target_os = "macos")))]
        Backend::Libei,
        #[cfg(all(unix, feature = "remote_desktop_portal", not(target_os = "macos")))]
        Backend::Xdp,
        #[cfg(all(unix, feature = "x11", not(target_os = "macos")))]
        Backend::X11,
        #[cfg(windows)]
        Backend::Windows,
        #[cfg(target_os = "macos")]
        Backend::MacOs,
    ]
}

impl InputEmulation {
    async fn with_backend(backend: Backend) -> Result<InputEmulation, EmulationCreationError> {
        let emulation: Box<dyn Emulation> = match backend {
            #[cfg(all(unix, feature = "wlroots", not(target_os = "macos")))]
            Backend::Wlroots => Box::new(wlroots::WlrootsEmulation::new()?),
            #[cfg(all(unix, feature = "libei", not(target_os = "macos")))]
            Backend::Libei => Box::new(libei::LibeiEmulation::new().await?),
            #[cfg(all(unix, feature = "x11", not(target_os = "macos")))]
            Backend::X11 => Box::new(x11::X11Emulation::new()?),
            #[cfg(all(unix, feature = "remote_desktop_portal", not(target_os = "macos")))]
            Backend::Xdp => Box::new(xdg_desktop_portal::DesktopPortalEmulation::new().await?),
            #[cfg(windows)]
            Backend::Windows => Box::new(windows::WindowsEmulation::new()?),
            #[cfg(target_os = "macos")]
            Backend::MacOs => Box::new(macos::MacOSEmulation::new()?),
            Backend::Dummy => Box::new(dummy::DummyEmulation::new()),
        };
        let clipboard = match ClipboardEmulation::new() {
            Ok(c) => Some(c),
            Err(e) => {
                log::warn!("clipboard emulation unavailable: {e}");
                None
            }
        };
        Ok(Self {
            emulation,
            handles: HashSet::new(),
            pressed_keys: HashMap::new(),
            post_processing: HashMap::new(),
            clipboard,
            leases: HashMap::new(),
        })
    }

    pub async fn new(backend: Option<Backend>) -> Result<InputEmulation, EmulationCreationError> {
        if let Some(backend) = backend {
            let b = Self::with_backend(backend).await;
            if b.is_ok() {
                log::info!("using emulation backend: {backend}");
            }
            return b;
        }

        for backend in auto_backends() {
            match Self::with_backend(backend).await {
                Ok(b) => {
                    log::info!("using emulation backend: {backend}");
                    return Ok(b);
                }
                Err(e) if e.cancelled_by_user() => return Err(e),
                Err(e) => log::warn!("{e}"),
            }
        }

        Err(EmulationCreationError::NoAvailableBackend)
    }

    /// Hand `event` to the system. `Ok` means the system took it, or that
    /// there was nothing to do; trying again would not help. After `Err` the
    /// record of pressed keys is unchanged, so the same event can be repeated.
    pub async fn consume(
        &mut self,
        event: Event,
        handle: EmulationHandle,
    ) -> Result<(), EmulationError> {
        // Clipboard events route through the cross-platform
        // `ClipboardEmulation` sink, not the per-backend pointer /
        // keyboard pipeline. Per-backend `consume` impls treat
        // `Event::Clipboard` as a no-op, so handling it here keeps
        // the dispatch in one place.
        if let Event::Clipboard(
            clipboard_event @ (ClipboardEvent::Text(_) | ClipboardEvent::Image(_)),
        ) = &event
        {
            if let Some(clipboard) = self.clipboard.as_ref() {
                if let Err(e) = clipboard.set(clipboard_event.clone()).await {
                    log::warn!("failed to set clipboard: {e}");
                }
            }
            return Ok(());
        }
        // Apply per-handle receive-side post-processing in a single
        // place rather than per-backend. Backends stay
        // platform-mechanics-only and are spared duplicate sign-flip
        // / multiplier code. Algorithm pattern (mutate-event-and-
        // forward) borrowed from #347.
        let pp = self
            .post_processing
            .get(&handle)
            .copied()
            .unwrap_or_default();
        // Drop the source OS's momentum-coast scroll on a non-macOS sink. This
        // machine doesn't replay OS momentum for injected scroll, and a cohort
        // app synthesises its own fling from the gesture — so replaying a
        // forwarded macOS coast just feeds its gap-inference a gapless stream
        // and pins it at the edges. A macOS sink keeps these (it replays the
        // coast, so a Mac->Mac session still glides). See input_event docs.
        #[cfg(not(target_os = "macos"))]
        if matches!(
            event,
            Event::Pointer(PointerEvent::Axis { momentum: true, .. })
        ) {
            return Ok(());
        }
        let event = match event {
            Event::Pointer(PointerEvent::Motion { time, dx, dy })
                if pp.mouse_sensitivity != 1.0 =>
            {
                Event::Pointer(PointerEvent::Motion {
                    time,
                    dx: dx * pp.mouse_sensitivity,
                    dy: dy * pp.mouse_sensitivity,
                })
            }
            Event::Pointer(PointerEvent::Axis {
                time,
                axis,
                value,
                momentum,
            }) if pp.natural_scroll => Event::Pointer(PointerEvent::Axis {
                time,
                axis,
                value: -value,
                momentum,
            }),
            Event::Pointer(PointerEvent::AxisDiscrete120 { axis, value }) if pp.natural_scroll => {
                Event::Pointer(PointerEvent::AxisDiscrete120 {
                    axis,
                    value: -value,
                })
            }
            other => other,
        };
        match event {
            Event::Keyboard(KeyboardEvent::Key { key, state, .. }) => {
                // prevent double pressed / released keys
                if !self.update_pressed_keys(handle, key, state) {
                    // A release dropped as a duplicate (e.g. of a modifier
                    // carried across the edge whose press this handle never
                    // recorded) still reports that modifier as up, so a
                    // recorded modifier state that may have it down is stale.
                    if state == 0 && key_lease::is_modifier(key) {
                        if let Some(lease) = self.leases.get_mut(&handle) {
                            lease.invalidate_modifiers();
                        }
                    }
                    return Ok(());
                }
                let undone = u8::from(state == 0);
                let Some(lease) = self.leases.get_mut(&handle) else {
                    let result = self.emulation.consume(event, handle).await;
                    if result.is_err() {
                        self.update_pressed_keys(handle, key, undone);
                    }
                    return result;
                };
                if state == 0 {
                    // A key the lease already released is up at the system
                    // level; its late release only clears the record. The
                    // record is dropped only once the release went through,
                    // so a refused one leaves it (and `pressed_at`) intact.
                    if lease.release_needs_injection(key) {
                        if let Err(e) = self.emulation.consume(event, handle).await {
                            self.update_pressed_keys(handle, key, undone);
                            return Err(e);
                        }
                    }
                    if let Some(lease) = self.leases.get_mut(&handle) {
                        lease.on_release(key);
                        if key_lease::is_modifier(key) {
                            lease.invalidate_modifiers();
                        }
                    }
                    return Ok(());
                }
                if !key_lease::is_modifier(key) {
                    if let Err(e) = self.restore_released_modifiers(handle, None).await {
                        self.update_pressed_keys(handle, key, undone);
                        return Err(e);
                    }
                }
                if let Err(e) = self.emulation.consume(event, handle).await {
                    self.update_pressed_keys(handle, key, undone);
                    return Err(e);
                }
                // Recorded only once the press went through, so a refused
                // press never becomes the key that may be pressed again.
                let now = tokio::time::Instant::now();
                if let Some(lease) = self.leases.get_mut(&handle) {
                    lease.on_press(key, now);
                    if key_lease::is_modifier(key) {
                        lease.invalidate_modifiers();
                    }
                }
                // After the backend consumed the press: starting a repeat
                // resets its gate to unrestricted.
                self.emulation.set_repeat_confirmed(handle, key, Some(now));
                Ok(())
            }
            Event::Pointer(
                PointerEvent::Button { state: 1, .. }
                | PointerEvent::Axis { .. }
                | PointerEvent::AxisDiscrete120 { .. },
            ) => {
                self.restore_released_modifiers(handle, None).await?;
                self.emulation.consume(event, handle).await
            }
            Event::Keyboard(KeyboardEvent::Modifiers {
                depressed,
                latched,
                locked,
                group,
            }) => {
                self.emulation.consume(event, handle).await?;
                if let Some(lease) = self.leases.get_mut(&handle) {
                    lease.record_modifiers(ModifierSnapshot {
                        depressed,
                        latched,
                        locked,
                        group,
                    });
                }
                Ok(())
            }
            _ => self.emulation.consume(event, handle).await,
        }
    }

    /// Turn the key lease of `handle` on or off (default off).
    ///
    /// While on, a held key stays effective only as long as
    /// [`renew_key_lease`](Self::renew_key_lease) keeps confirming it; see
    /// [`expire_key_leases`](Self::expire_key_leases). May be called before or
    /// after `create`, but [`destroy`](Self::destroy) drops the lease: turn it
    /// on again after re-creating the handle.
    ///
    /// Turning it off drops all lease records, forgets keys the lease had
    /// already released and lifts the repeat limit. Doing so while the peer
    /// is stalled and a key is still effective brings back unlimited repeat
    /// for that key.
    pub fn set_key_lease(&mut self, handle: EmulationHandle, enabled: bool) {
        if enabled {
            if self.leases.contains_key(&handle) {
                return;
            }
            let now = tokio::time::Instant::now();
            let mut lease = HandleLease::default();
            // Keys already held when the lease starts are leased from now.
            let mut held = self
                .pressed_keys
                .get(&handle)
                .map(|keys| keys.iter().copied().collect::<Vec<_>>())
                .unwrap_or_default();
            held.sort_unstable();
            for key in held {
                lease.adopt(key, now);
                self.emulation.set_repeat_confirmed(handle, key, Some(now));
            }
            self.leases.insert(handle, lease);
        } else if let Some(mut lease) = self.leases.remove(&handle) {
            for key in lease.keys() {
                self.emulation.set_repeat_confirmed(handle, key, None);
            }
            let released = lease.clear_keys();
            if let Some(pressed) = self.pressed_keys.get_mut(&handle) {
                pressed.retain(|key| !released.contains(key));
            }
        }
    }

    /// Press again the modifiers the lease released while they are still
    /// logically held, then replay the last modifier state. Does nothing when
    /// no modifier was released by the lease and no replay is pending.
    ///
    /// Callers need not call this before every batch of input: `consume`
    /// restores modifiers by itself right before the next input that needs
    /// them (a non-modifier key press, a mouse button press, scrolling).
    ///
    /// When a modifier is refused, returns the error; modifiers pressed again
    /// before it stay effective, the rest stay released for a later attempt.
    /// A refused replay of the modifier state is retried by the next restore.
    /// The last modifier state counts only until the next modifier key event
    /// of `handle`; without a fresh one, modifiers come back without a replay.
    pub async fn restore_modifiers(
        &mut self,
        handle: EmulationHandle,
    ) -> Result<(), EmulationError> {
        self.restore_released_modifiers(handle, None).await
    }

    /// Shared by `restore_modifiers`, the automatic restore in `consume` and
    /// the restore before a renewal presses a key again. A single map lookup
    /// and check when nothing is waiting.
    ///
    /// `only` limits which released modifiers come back (a renewal restores
    /// only the ones it lists). The last modifier state is replayed once no
    /// modifier is left released; until it went through, the next restore
    /// retries it. A modifier pressed again before a refusal stays effective.
    async fn restore_released_modifiers(
        &mut self,
        handle: EmulationHandle,
        only: Option<&[u32]>,
    ) -> Result<(), EmulationError> {
        let Some(lease) = self.leases.get_mut(&handle) else {
            return Ok(());
        };
        if !lease.needs_modifier_restore() {
            return Ok(());
        }
        let Some(pressed) = self.pressed_keys.get(&handle) else {
            return Ok(());
        };
        let keys = lease
            .modifiers_to_restore()
            .into_iter()
            .filter(|key| pressed.contains(key) && only.is_none_or(|only| only.contains(key)))
            .collect::<Vec<_>>();
        let now = tokio::time::Instant::now();
        for key in keys {
            self.emulation.consume(key_event(key, 1), handle).await?;
            lease.mark_active(key, now);
            lease.set_replay_pending(true);
            // Windows repeats modifiers too; limit it like a fresh press.
            self.emulation.set_repeat_confirmed(handle, key, Some(now));
        }
        // Replaying while a modifier is still released (its release may be on
        // the way) would apply it without its key; wait until none is left.
        if lease.replay_pending() && !lease.has_released_modifiers() {
            if let Some(snapshot) = lease.last_modifiers() {
                self.emulation
                    .consume(modifiers_event(snapshot), handle)
                    .await?;
            }
            lease.set_replay_pending(false);
        }
        Ok(())
    }

    /// Confirm that the peer still holds `held`, which must come from its
    /// latest input. Only keys recorded as pressed are renewed; a listed key
    /// that is not pressed is ignored and never produces a press, and a held
    /// key that is not listed is not renewed.
    ///
    /// After a key's lease lapsed (no renewal for over 250 ms, or released by
    /// the lease), renewals first only observe it: the key neither repeats
    /// again nor is pressed again until renewals have kept coming, at most
    /// 250 ms apart, for 150 ms. A stalled link delivers its backlog at once,
    /// so the first renewal after a stall may predate the key's release. A
    /// gap above 250 ms restarts the observation. A new press is unaffected.
    ///
    /// A key the lease released (after one second, or after 250 ms for the
    /// non-modifier keys of a system-repeated backend) is pressed again here
    /// only if it is the most recently pressed non-modifier key (and, with
    /// system repeat, has been held long enough); never Caps Lock. Before
    /// that, the released modifiers listed in `held` are pressed again and
    /// the last modifier state is replayed; if that is refused, nothing is
    /// pressed again this time and the next renewal retries. A renewal that
    /// presses nothing again restores no modifier: they come back through
    /// [`restore_modifiers`](Self::restore_modifiers) or automatically in
    /// `consume` when input needs them.
    pub async fn renew_key_lease(
        &mut self,
        handle: EmulationHandle,
        held: &[u32],
    ) -> Result<(), EmulationError> {
        let Some(lease) = self.leases.get_mut(&handle) else {
            return Ok(());
        };
        let Some(pressed) = self.pressed_keys.get(&handle) else {
            return Ok(());
        };
        let mode = self.emulation.repeat_mode();
        let now = tokio::time::Instant::now();
        let mut repress = Vec::new();
        for &key in held {
            if !pressed.contains(&key) {
                continue;
            }
            match lease.renew(key, now, mode) {
                Renewal::Ignored | Renewal::Observing | Renewal::StillReleased => {}
                Renewal::Extended => self.emulation.set_repeat_confirmed(handle, key, Some(now)),
                Renewal::Repress => repress.push(key),
            }
        }
        if repress.is_empty() {
            return Ok(());
        }
        // The key must come back with its modifiers (Shift+A, Cmd+Z).
        self.restore_released_modifiers(handle, Some(held)).await?;
        for key in repress {
            self.emulation.consume(key_event(key, 1), handle).await?;
            if let Some(lease) = self.leases.get_mut(&handle) {
                lease.mark_active(key, now);
            }
            self.emulation.set_repeat_confirmed(handle, key, Some(now));
        }
        Ok(())
    }

    /// Release, at the system level, every leased key whose lease ran out,
    /// keeping it logically held. Synthesized repeat needs no action at the
    /// pause mark (the backend's repeat gate stops it); system-repeated
    /// non-modifier keys are released there instead.
    ///
    /// Returns when to call again, or `None` when no leased key is pending.
    /// After `None`, the next press on a leased handle needs a new call to
    /// learn its time; otherwise its one-second release never happens.
    ///
    /// The time is a `std::time::Instant`; tests on a paused clock convert it
    /// back with `tokio::time::Instant::from_std` before comparing.
    pub async fn expire_key_leases(
        &mut self,
    ) -> Result<Option<std::time::Instant>, EmulationError> {
        let mode = self.emulation.repeat_mode();
        let now = tokio::time::Instant::now();
        let mut handles = self.leases.keys().copied().collect::<Vec<_>>();
        handles.sort_unstable();
        let mut next: Option<tokio::time::Instant> = None;
        for handle in handles {
            let Some(lease) = self.leases.get_mut(&handle) else {
                continue;
            };
            let due = lease.due_releases(now, mode);
            let mut released_modifier = false;
            for &key in &due {
                self.emulation.consume(key_event(key, 0), handle).await?;
                lease.mark_released(key);
                released_modifier |= key_lease::is_modifier(key);
            }
            if released_modifier && !lease.any_active_modifier() {
                self.emulation
                    .consume(modifiers_event(ModifierSnapshot::default()), handle)
                    .await?;
            }
            if !due.is_empty() {
                log::warn!("key lease expired: released {} key(s)", due.len());
            }
            if let Some(at) = lease.next_check(mode) {
                next = Some(next.map_or(at, |n| n.min(at)));
            }
        }
        Ok(next.map(tokio::time::Instant::into_std))
    }

    /// Set the receive-side post-processing for a specific handle.
    /// Subsequent `consume()` calls for this handle apply the
    /// `natural_scroll` and `mouse_sensitivity` transforms.
    pub fn set_post_processing(
        &mut self,
        handle: EmulationHandle,
        post_processing: ReceivePostProcessing,
    ) {
        self.post_processing.insert(handle, post_processing);
    }

    pub async fn create(&mut self, handle: EmulationHandle) -> bool {
        if self.handles.insert(handle) {
            self.pressed_keys.insert(handle, HashSet::new());
            self.emulation.create(handle).await;
            true
        } else {
            false
        }
    }

    /// Release every key of `handle` and forget it, its key lease included:
    /// after re-creating the handle, turn the lease on again.
    pub async fn destroy(&mut self, handle: EmulationHandle) {
        let _ = self.release_keys(handle).await;
        self.leases.remove(&handle);
        if self.handles.remove(&handle) {
            self.pressed_keys.remove(&handle);
            self.post_processing.remove(&handle);
            self.emulation.destroy(handle).await
        }
    }

    pub async fn terminate(&mut self) {
        for handle in self.handles.iter().cloned().collect::<Vec<_>>() {
            self.destroy(handle).await
        }
        self.leases.clear();
        self.emulation.terminate().await
    }

    /// Display geometry of this device (union of all active
    /// displays), if the backend can report it. See
    /// `Emulation::display_bounds`.
    pub fn display_bounds(&mut self) -> Option<(u32, u32)> {
        self.emulation.display_bounds()
    }

    /// Full logical topology of this device's active displays. Backends that
    /// only report a bounding size inherit a single-rectangle layout from the
    /// trait default.
    pub fn display_layout(&mut self) -> Option<DisplayLayout> {
        self.emulation.display_layout()
    }

    /// Warp the local cursor to the given absolute position. See
    /// `Emulation::warp_cursor`.
    pub async fn warp_cursor(&mut self, x: i32, y: i32) -> Result<(), EmulationError> {
        self.emulation.warp_cursor(x, y).await
    }

    /// Warp to the actual exposed contour on `edge`, preserving the
    /// normalized position along its cross axis. Unlike a rectangular
    /// bounding-box warp, this cannot land in the empty corner of a stepped
    /// multi-monitor layout.
    pub async fn warp_cursor_to_edge(
        &mut self,
        edge: DisplayEdge,
        cross_fraction: f64,
    ) -> Result<EdgeWarpOutcome, EmulationError> {
        // Before looking at the displays: while they sleep there is no layout,
        // the warp fails and the host sends no input, so nothing else would
        // ever wake them. It repeats the entry, which succeeds once they are on.
        self.emulation.wake_display();
        if !self.emulation.supports_edge_warp() {
            return Ok(EdgeWarpOutcome::Unsupported);
        }
        let layout = self
            .emulation
            .display_layout()
            .ok_or(EmulationError::DisplayTopologyUnavailable)?;
        let Some(((global_x, global_y), (x, y))) =
            edge_warp_projection(&layout, edge, cross_fraction)
        else {
            return Err(EmulationError::DisplayTopologyUnavailable);
        };
        log::info!(
            "[cursor-pos] projected {edge:?} fraction={cross_fraction:.4} onto global=({global_x},{global_y}), union-relative=({x},{y})"
        );
        self.emulation.warp_cursor_in_layout(x, y, &layout).await?;
        Ok(EdgeWarpOutcome::Applied(layout))
    }

    /// Release everything `handle` still holds. A key the system refuses to
    /// release stays recorded and does not keep the others down; call again.
    pub async fn release_keys(&mut self, handle: EmulationHandle) -> Result<(), EmulationError> {
        let mut result = Ok(());
        // Keys the lease already released are up at the system level.
        let already_released = self
            .leases
            .get_mut(&handle)
            .map(HandleLease::clear_keys)
            .unwrap_or_default();
        if let Some(keys) = self.pressed_keys.get_mut(&handle) {
            let mut released = 0usize;
            let mut refused = Vec::new();
            for key in keys.drain().collect::<Vec<_>>() {
                if already_released.contains(&key) {
                    continue;
                }
                match self.emulation.consume(key_event(key, 0), handle).await {
                    Ok(()) => released += 1,
                    Err(e) => {
                        keys.insert(key);
                        refused.push(key);
                        result = Err(e);
                    }
                }
            }
            if released > 0 {
                log::warn!("releasing {released} stuck key(s)");
            }
            // Still down: keep them leased so they expire like any other.
            if let Some(lease) = self.leases.get_mut(&handle) {
                let now = tokio::time::Instant::now();
                for key in refused {
                    lease.adopt(key, now);
                    self.emulation.set_repeat_confirmed(handle, key, Some(now));
                }
            }
        }

        let event = Event::Keyboard(KeyboardEvent::Modifiers {
            depressed: 0,
            latched: 0,
            locked: 0,
            group: 0,
        });
        self.emulation.consume(event, handle).await?;
        result
    }

    pub fn has_pressed_keys(&self, handle: EmulationHandle) -> bool {
        self.pressed_keys
            .get(&handle)
            .is_some_and(|p| !p.is_empty())
    }

    /// update the pressed_keys for the given handle
    /// returns whether the event should be processed
    fn update_pressed_keys(&mut self, handle: EmulationHandle, key: u32, state: u8) -> bool {
        let Some(pressed_keys) = self.pressed_keys.get_mut(&handle) else {
            return false;
        };

        if state == 0 {
            // currently pressed => can release
            pressed_keys.remove(&key)
        } else {
            // currently not pressed => can press
            pressed_keys.insert(key)
        }
    }
}

/// What a test sees of the system, see [`InputEmulation::with_sink`].
#[cfg(any(test, feature = "test-util"))]
#[derive(Clone, Debug, PartialEq)]
pub enum SinkCall {
    Consume(EmulationHandle, Event),
    /// The cursor was placed.
    Warp(i32, i32),
    /// The display was asked to turn on.
    WakeDisplay,
}

#[cfg(any(test, feature = "test-util"))]
struct Sink<F>(F);

#[cfg(any(test, feature = "test-util"))]
#[async_trait]
impl<F: FnMut(SinkCall) -> Result<(), EmulationError> + Send> Emulation for Sink<F> {
    async fn consume(
        &mut self,
        event: Event,
        handle: EmulationHandle,
    ) -> Result<(), EmulationError> {
        (self.0)(SinkCall::Consume(handle, event))
    }
    async fn create(&mut self, _: EmulationHandle) {}
    async fn destroy(&mut self, _: EmulationHandle) {}
    async fn terminate(&mut self) {}

    fn display_bounds(&mut self) -> Option<(u32, u32)> {
        Some((1920, 1080))
    }
    fn supports_edge_warp(&self) -> bool {
        true
    }
    async fn warp_cursor(&mut self, x: i32, y: i32) -> Result<(), EmulationError> {
        (self.0)(SinkCall::Warp(x, y))
    }
    fn wake_display(&mut self) {
        let _ = (self.0)(SinkCall::WakeDisplay);
    }
    fn repeat_mode(&self) -> RepeatMode {
        RepeatMode::Synthesized
    }
}

#[cfg(any(test, feature = "test-util"))]
impl InputEmulation {
    /// Hands everything to `sink` in place of the system. For tests.
    pub fn with_sink(
        sink: impl FnMut(SinkCall) -> Result<(), EmulationError> + Send + 'static,
    ) -> Self {
        Self {
            emulation: Box::new(Sink(sink)),
            handles: HashSet::new(),
            pressed_keys: HashMap::new(),
            post_processing: HashMap::new(),
            clipboard: None,
            leases: HashMap::new(),
        }
    }
}

#[async_trait]
trait Emulation: Send {
    async fn consume(
        &mut self,
        event: Event,
        handle: EmulationHandle,
    ) -> Result<(), EmulationError>;
    async fn create(&mut self, handle: EmulationHandle);
    async fn destroy(&mut self, handle: EmulationHandle);
    async fn terminate(&mut self);

    /// Turn sleeping displays on, as local input would. Must not block; it is
    /// called for every entry, also while the displays are on. Backends where
    /// input arriving later does it anyway keep the default no-op.
    fn wake_display(&mut self) {}

    /// Geometry (width, height) of the union of this device's
    /// active displays in pixels. Used by the protocol-level
    /// `Bounds` event so a capturing peer can model the guest
    /// cursor's position. Backends that can't report geometry
    /// should leave the default `None` and the wall-press
    /// auto-release fallback will degrade to "no upper clamp"
    /// behavior on the host.
    fn display_bounds(&mut self) -> Option<(u32, u32)> {
        None
    }

    /// Full logical display topology used to project edge warps onto the
    /// actual monitor contour. Backends that only expose a bounding size get
    /// rectangular behavior from this default; topology-aware backends should
    /// override it with every active display rectangle.
    fn display_layout(&mut self) -> Option<DisplayLayout> {
        let (width, height) = self.display_bounds()?;
        let layout = DisplayLayout::new([(0, 0, width, height)]);
        (!layout.is_empty()).then_some(layout)
    }

    /// Whether this backend can project and apply an absolute entry-edge
    /// cursor warp. Backends that only support relative emulation retain the
    /// default and complete handover with an `Unsupported` outcome.
    fn supports_edge_warp(&self) -> bool {
        false
    }

    /// Apply a union-relative target using the exact layout snapshot that was
    /// used to project it. Geometry-aware backends override this to avoid
    /// mixing the target from one hotplug generation with the extent/origin
    /// from another; the default preserves existing backends whose
    /// `warp_cursor` query is already self-contained.
    async fn warp_cursor_in_layout(
        &mut self,
        x: i32,
        y: i32,
        _layout: &DisplayLayout,
    ) -> Result<(), EmulationError> {
        self.warp_cursor(x, y).await
    }

    /// Warp the cursor to an absolute position on the receiving
    /// device's primary display, if the backend supports absolute
    /// positioning. Called when an `Enter` event arrives so the
    /// guest cursor lands at the entry edge instead of staying
    /// wherever the previous capture session left it. Backends
    /// without absolute positioning can leave the default no-op
    /// — the wall-press auto-release will be inaccurate but the
    /// connection still works.
    async fn warp_cursor(&mut self, _x: i32, _y: i32) -> Result<(), EmulationError> {
        Ok(())
    }

    /// Whether this backend synthesizes key repeat itself (and can pause it)
    /// or leaves it to the system.
    fn repeat_mode(&self) -> RepeatMode {
        RepeatMode::System
    }

    /// Record when the peer last confirmed `key` (evdev code) of `handle` is
    /// still held; repeats stop once that confirmation is older than the
    /// repeat window. `None` lifts the limit. Only affects `key` while it is
    /// the repeating key of `handle`.
    fn set_repeat_confirmed(
        &mut self,
        _handle: EmulationHandle,
        _key: u32,
        _confirmed_at: Option<tokio::time::Instant>,
    ) {
    }
}

#[cfg(test)]
mod backend_selection_tests {
    use super::{Backend, auto_backends};

    #[test]
    fn automatic_selection_never_falls_back_to_dummy() {
        // A dummy fallback would make a device without a working backend
        // (e.g. macOS without Accessibility) advertise emulation as active
        // and silently swallow the pointer.
        assert!(!auto_backends().contains(&Backend::Dummy));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_tries_only_the_native_backend() {
        assert_eq!(auto_backends(), vec![Backend::MacOs]);
    }
}

#[cfg(test)]
mod display_tests {
    use super::{DisplayEdge, DisplayLayout, edge_warp_projection};

    #[test]
    fn edge_warps_are_union_relative_but_follow_the_real_contour() {
        let linux = DisplayLayout::new([
            (-1024, 0, 1024, 600),
            (0, 0, 3072, 1728),
            (836, 1728, 1280, 360),
        ]);
        assert_eq!(
            edge_warp_projection(&linux, DisplayEdge::Right, 500.5 / 2088.0),
            Some(((3071, 500), (4095, 500))),
        );
        assert_eq!(
            edge_warp_projection(&linux, DisplayEdge::Right, 1800.5 / 2088.0),
            Some(((2115, 1800), (3139, 1800))),
        );

        let mac = DisplayLayout::new([(0, 0, 3072, 1728), (-1728, 0, 1728, 1117)]);
        assert_eq!(
            edge_warp_projection(&mac, DisplayEdge::Left, 500.5 / 1728.0),
            Some(((-1728, 500), (0, 500))),
        );
        assert_eq!(
            edge_warp_projection(&mac, DisplayEdge::Left, 1500.5 / 1728.0),
            Some(((0, 1500), (1728, 1500))),
        );
    }
}

#[cfg(test)]
mod key_lease_tests {
    use super::*;
    use input_event::scancode::Linux;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;
    use tokio::time::{Instant, advance};

    const H: EmulationHandle = 1;
    const BACKSPACE: u32 = Linux::KeyBackspace as u32;
    const A: u32 = Linux::KeyA as u32;
    const B: u32 = Linux::KeyB as u32;
    const SHIFT: u32 = Linux::KeyLeftShift as u32;
    const CTRL: u32 = Linux::KeyRightCtrl as u32;
    const CAPS: u32 = Linux::KeyCapsLock as u32;

    #[derive(Clone, Debug, PartialEq)]
    enum Rec {
        Key(u32, u8),
        Modifiers(u32, u32, u32, u32),
        Confirmed(u32, Option<Instant>),
        Button(u32, u32),
        Scroll,
        Motion,
    }

    /// Records every key/modifier event and repeat deadline it receives.
    struct RecordingBackend {
        mode: RepeatMode,
        log: Arc<Mutex<Vec<Rec>>>,
        /// Per upcoming event: `true` refuses it. Empty = accept everything.
        refuse: Arc<Mutex<std::collections::VecDeque<bool>>>,
    }

    #[async_trait]
    impl Emulation for RecordingBackend {
        async fn consume(
            &mut self,
            event: Event,
            _: EmulationHandle,
        ) -> Result<(), EmulationError> {
            let rec = match event {
                Event::Keyboard(KeyboardEvent::Key { key, state, .. }) => Rec::Key(key, state),
                Event::Keyboard(KeyboardEvent::Modifiers {
                    depressed,
                    latched,
                    locked,
                    group,
                }) => Rec::Modifiers(depressed, latched, locked, group),
                Event::Pointer(PointerEvent::Button { button, state, .. }) => {
                    Rec::Button(button, state)
                }
                Event::Pointer(
                    PointerEvent::Axis { .. } | PointerEvent::AxisDiscrete120 { .. },
                ) => Rec::Scroll,
                Event::Pointer(PointerEvent::Motion { .. }) => Rec::Motion,
                _ => return Ok(()),
            };
            if self.refuse.lock().unwrap().pop_front() == Some(true) {
                return Err(EmulationError::Refused);
            }
            self.log.lock().unwrap().push(rec);
            Ok(())
        }
        async fn create(&mut self, _: EmulationHandle) {}
        async fn destroy(&mut self, _: EmulationHandle) {}
        async fn terminate(&mut self) {}

        fn repeat_mode(&self) -> RepeatMode {
            self.mode
        }

        fn set_repeat_confirmed(
            &mut self,
            _: EmulationHandle,
            key: u32,
            confirmed_at: Option<Instant>,
        ) {
            self.log
                .lock()
                .unwrap()
                .push(Rec::Confirmed(key, confirmed_at));
        }
    }

    struct Rig {
        emu: InputEmulation,
        log: Arc<Mutex<Vec<Rec>>>,
        refuse: Arc<Mutex<std::collections::VecDeque<bool>>>,
    }

    impl Rig {
        fn new(mode: RepeatMode) -> Self {
            let log = Arc::new(Mutex::new(Vec::new()));
            let refuse = Arc::new(Mutex::new(std::collections::VecDeque::new()));
            let emu = InputEmulation {
                emulation: Box::new(RecordingBackend {
                    mode,
                    log: log.clone(),
                    refuse: refuse.clone(),
                }),
                handles: HashSet::new(),
                pressed_keys: HashMap::new(),
                post_processing: HashMap::new(),
                clipboard: None,
                leases: HashMap::new(),
            };
            Self { emu, log, refuse }
        }

        /// Accept (`false`) or refuse (`true`) the next events in order.
        fn plan(&self, refusals: &[bool]) {
            self.refuse.lock().unwrap().extend(refusals);
        }

        async fn try_event(&mut self, event: Event) -> Result<(), EmulationError> {
            self.emu.consume(event, H).await
        }

        async fn pointer(&mut self, event: PointerEvent) {
            self.emu.consume(Event::Pointer(event), H).await.unwrap();
        }

        /// A created handle with its lease on.
        async fn leased(mode: RepeatMode) -> Self {
            let mut rig = Self::new(mode);
            rig.emu.create(H).await;
            rig.emu.set_key_lease(H, true);
            rig
        }

        async fn key(&mut self, key: u32, state: u8) {
            self.emu.consume(key_event(key, state), H).await.unwrap();
        }

        async fn modifiers(&mut self, depressed: u32, locked: u32) {
            let event = Event::Keyboard(KeyboardEvent::Modifiers {
                depressed,
                latched: 0,
                locked,
                group: 0,
            });
            self.emu.consume(event, H).await.unwrap();
        }

        async fn expire(&mut self) -> Option<std::time::Instant> {
            self.emu.expire_key_leases().await.unwrap()
        }

        async fn renew(&mut self, held: &[u32]) {
            self.emu.renew_key_lease(H, held).await.unwrap();
        }

        /// Renew `held`, all of whose keys lapsed, in three frames 100 ms
        /// apart, as after a stall. The first two only observe: no key is
        /// injected and no repeat gate confirmed. The third frame's records
        /// stay in the log.
        async fn renew_observed(&mut self, held: &[u32]) {
            self.renew(held).await;
            advance(ms(100)).await;
            self.renew(held).await;
            let early = self.take();
            assert!(early.is_empty(), "observation frames recorded {early:?}");
            advance(ms(100)).await;
            self.renew(held).await;
        }

        /// Records since the last call.
        fn take(&self) -> Vec<Rec> {
            std::mem::take(&mut *self.log.lock().unwrap())
        }

        fn pressed(&self) -> Vec<u32> {
            let mut keys = self.emu.pressed_keys[&H]
                .iter()
                .copied()
                .collect::<Vec<_>>();
            keys.sort_unstable();
            keys
        }
    }

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    fn at(t: Instant) -> Option<std::time::Instant> {
        Some(t.into_std())
    }

    const ZERO_MODIFIERS: Rec = Rec::Modifiers(0, 0, 0, 0);

    #[tokio::test(start_paused = true)]
    async fn leased_press_injects_once_and_limits_repeat_to_the_pause() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        let t0 = Instant::now();
        rig.key(BACKSPACE, 1).await;
        assert_eq!(
            rig.take(),
            vec![Rec::Key(BACKSPACE, 1), Rec::Confirmed(BACKSPACE, Some(t0))]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn unrenewed_key_is_released_after_one_second_and_late_release_is_swallowed() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        let t0 = Instant::now();
        rig.key(BACKSPACE, 1).await;
        rig.take();

        advance(ms(999)).await;
        assert_eq!(rig.expire().await, at(t0 + ms(1000)));
        assert!(rig.take().is_empty());

        advance(ms(1)).await;
        assert_eq!(rig.expire().await, None);
        assert_eq!(rig.take(), vec![Rec::Key(BACKSPACE, 0)]);
        // Logically still held.
        assert_eq!(rig.pressed(), vec![BACKSPACE]);

        advance(ms(500)).await;
        rig.key(BACKSPACE, 0).await;
        assert!(rig.take().is_empty(), "late release must not be injected");
        assert!(!rig.emu.has_pressed_keys(H));
        assert_eq!(rig.expire().await, None);
        assert!(rig.take().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn pressing_again_after_expiry_and_late_release_injects_normally() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(BACKSPACE, 1).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.key(BACKSPACE, 0).await;
        rig.take();

        let t1 = Instant::now();
        rig.key(BACKSPACE, 1).await;
        assert_eq!(
            rig.take(),
            vec![Rec::Key(BACKSPACE, 1), Rec::Confirmed(BACKSPACE, Some(t1))]
        );
        rig.key(BACKSPACE, 0).await;
        assert_eq!(rig.take(), vec![Rec::Key(BACKSPACE, 0)]);
    }

    #[tokio::test(start_paused = true)]
    async fn renewal_within_a_second_extends_repeat_without_pressing_again() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        let t0 = Instant::now();
        rig.key(BACKSPACE, 1).await;
        rig.take();

        // Paused (no renewal for 600 ms), then renewed while still held:
        // confirmed again after the observation.
        advance(ms(600)).await;
        assert_eq!(rig.expire().await, at(t0 + ms(1000)));
        rig.renew_observed(&[BACKSPACE]).await;
        let t1 = Instant::now();
        assert_eq!(rig.take(), vec![Rec::Confirmed(BACKSPACE, Some(t1))]);
        assert_eq!(rig.expire().await, at(t1 + ms(1000)));
        assert!(rig.take().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn renewal_after_expiry_presses_the_key_again_and_resumes_repeat() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(BACKSPACE, 1).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        advance(ms(300)).await;
        rig.renew_observed(&[BACKSPACE]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(BACKSPACE, 1), Rec::Confirmed(BACKSPACE, Some(t1))]
        );
        assert_eq!(rig.expire().await, at(t1 + ms(1000)));
        // Pressed again exactly once; its release now goes through.
        rig.renew(&[BACKSPACE]).await;
        assert_eq!(rig.take(), vec![Rec::Confirmed(BACKSPACE, Some(t1))]);
        rig.key(BACKSPACE, 0).await;
        assert_eq!(rig.take(), vec![Rec::Key(BACKSPACE, 0)]);
    }

    #[tokio::test(start_paused = true)]
    async fn renewal_skips_keys_it_does_not_list() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.key(B, 1).await;
        rig.take();

        // B's release is still on the way: the renewals list only A.
        let mut t1 = Instant::now();
        for _ in 0..5 {
            advance(ms(200)).await;
            rig.renew(&[A]).await;
            t1 = Instant::now();
            assert_eq!(rig.take(), vec![Rec::Confirmed(A, Some(t1))]);
        }

        // t = 1000: B expires, A does not
        assert_eq!(rig.expire().await, at(t1 + ms(1000)));
        assert_eq!(rig.take(), vec![Rec::Key(B, 0)]);

        // B's release arrives: nothing more is injected and no press appears.
        rig.key(B, 0).await;
        rig.renew(&[A]).await;
        let t2 = Instant::now();
        assert_eq!(rig.take(), vec![Rec::Confirmed(A, Some(t2))]);
    }

    #[tokio::test(start_paused = true)]
    async fn renewal_never_presses_a_key_that_is_not_held() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.renew(&[A, SHIFT, CAPS]).await;
        assert!(rig.take().is_empty());
        assert!(!rig.emu.has_pressed_keys(H));

        // Also after the key was released normally.
        rig.key(A, 1).await;
        rig.key(A, 0).await;
        rig.take();
        advance(ms(2000)).await;
        rig.renew(&[A]).await;
        assert!(rig.take().is_empty());
        assert_eq!(rig.expire().await, None);
    }

    #[tokio::test(start_paused = true)]
    async fn expired_modifier_is_released_but_stays_logically_held() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 0).await;
        rig.take();

        advance(ms(1000)).await;
        assert_eq!(rig.expire().await, None);
        assert_eq!(rig.take(), vec![Rec::Key(SHIFT, 0), ZERO_MODIFIERS]);
        assert_eq!(rig.pressed(), vec![SHIFT]);

        // Renewal alone, confirmed or not, does not press a modifier again.
        rig.renew_observed(&[SHIFT]).await;
        assert!(rig.take().is_empty());
        advance(ms(100)).await;
        rig.renew(&[SHIFT]).await;
        assert!(rig.take().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn restore_modifiers_presses_them_again_and_replays_the_last_state() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 2).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.emu.restore_modifiers(H).await.unwrap();
        let t1 = Instant::now();
        // The pressed-again modifier is repeat-limited like a fresh press.
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Modifiers(1, 0, 2, 0)
            ]
        );
        // Leased again from now.
        assert_eq!(rig.expire().await, at(t1 + ms(1000)));
        rig.emu.restore_modifiers(H).await.unwrap();
        assert!(rig.take().is_empty());
        rig.key(SHIFT, 0).await;
        assert_eq!(rig.take(), vec![Rec::Key(SHIFT, 0)]);
    }

    #[tokio::test(start_paused = true)]
    async fn restore_modifiers_does_nothing_when_none_was_released() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.emu.restore_modifiers(H).await.unwrap();
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 0).await;
        rig.take();
        advance(ms(500)).await;
        rig.emu.restore_modifiers(H).await.unwrap();
        assert!(rig.take().is_empty());

        // Lease off: nothing either.
        let mut rig = Rig::new(RepeatMode::Synthesized);
        rig.emu.create(H).await;
        rig.key(SHIFT, 1).await;
        rig.take();
        rig.emu.restore_modifiers(H).await.unwrap();
        assert!(rig.take().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn zero_modifiers_follow_only_once_every_modifier_is_released() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.key(CTRL, 1).await;
        rig.take();

        advance(ms(500)).await;
        rig.renew(&[CTRL]).await;
        rig.take();
        advance(ms(500)).await;
        rig.expire().await;
        assert_eq!(rig.take(), vec![Rec::Key(SHIFT, 0)]);

        advance(ms(500)).await;
        rig.expire().await;
        assert_eq!(rig.take(), vec![Rec::Key(CTRL, 0), ZERO_MODIFIERS]);
    }

    #[tokio::test(start_paused = true)]
    async fn without_lease_repeat_is_unrestricted_and_nothing_expires() {
        let mut rig = Rig::new(RepeatMode::Synthesized);
        rig.emu.create(H).await;
        rig.key(BACKSPACE, 1).await;
        rig.key(SHIFT, 1).await;
        assert_eq!(rig.take(), vec![Rec::Key(BACKSPACE, 1), Rec::Key(SHIFT, 1)]);

        advance(ms(5000)).await;
        assert_eq!(rig.expire().await, None);
        rig.renew(&[BACKSPACE]).await;
        assert!(rig.take().is_empty());
        assert_eq!(rig.pressed(), vec![BACKSPACE, SHIFT]);

        rig.key(BACKSPACE, 0).await;
        assert_eq!(rig.take(), vec![Rec::Key(BACKSPACE, 0)]);
        rig.emu.release_keys(H).await.unwrap();
        assert_eq!(rig.take(), vec![Rec::Key(SHIFT, 0), ZERO_MODIFIERS]);
    }

    #[tokio::test(start_paused = true)]
    async fn system_backend_releases_non_modifiers_at_the_pause_and_modifiers_at_one_second() {
        let mut rig = Rig::leased(RepeatMode::System).await;
        let t0 = Instant::now();
        rig.key(A, 1).await;
        rig.key(SHIFT, 1).await;
        rig.take();

        advance(ms(249)).await;
        assert_eq!(rig.expire().await, at(t0 + ms(250)));
        assert!(rig.take().is_empty());

        advance(ms(1)).await;
        assert_eq!(rig.expire().await, at(t0 + ms(1000)));
        assert_eq!(rig.take(), vec![Rec::Key(A, 0)]);

        advance(ms(750)).await;
        assert_eq!(rig.expire().await, None);
        assert_eq!(rig.take(), vec![Rec::Key(SHIFT, 0), ZERO_MODIFIERS]);
    }

    #[tokio::test(start_paused = true)]
    async fn system_backend_presses_again_only_after_six_hundred_ms_from_the_press() {
        let mut rig = Rig::leased(RepeatMode::System).await;
        rig.key(A, 1).await;
        advance(ms(250)).await;
        rig.expire().await;
        rig.take();

        // A slightly long tap: renewed at 350 ms, must not become two.
        advance(ms(100)).await;
        rig.renew(&[A]).await;
        assert!(rig.take().is_empty());

        advance(ms(250)).await; // t = 600, not yet past
        rig.renew(&[A]).await;
        assert!(rig.take().is_empty());

        advance(ms(1)).await; // t = 601
        rig.renew(&[A]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t1))]
        );
        assert_eq!(rig.expire().await, at(t1 + ms(250)));
    }

    #[tokio::test(start_paused = true)]
    async fn caps_lock_is_released_on_expiry_but_never_pressed_again() {
        for mode in [RepeatMode::Synthesized, RepeatMode::System] {
            let mut rig = Rig::leased(mode).await;
            rig.key(CAPS, 1).await;
            rig.take();
            advance(ms(1000)).await;
            rig.expire().await;
            assert_eq!(rig.take(), vec![Rec::Key(CAPS, 0)], "{mode:?}");

            advance(ms(1000)).await;
            rig.renew_observed(&[CAPS]).await;
            rig.emu.restore_modifiers(H).await.unwrap();
            assert!(rig.take().is_empty(), "{mode:?}");
            advance(ms(100)).await;
            rig.renew(&[CAPS]).await;
            assert!(rig.take().is_empty(), "{mode:?}");
            rig.key(CAPS, 0).await;
            assert!(rig.take().is_empty(), "{mode:?}");
        }
    }

    #[tokio::test(start_paused = true)]
    async fn turning_the_lease_off_lifts_the_limit_and_forgets_released_keys() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        advance(ms(500)).await;
        rig.key(B, 1).await;
        advance(ms(500)).await;
        rig.expire().await; // releases A only
        rig.take();

        rig.emu.set_key_lease(H, false);
        assert_eq!(
            rig.take(),
            vec![Rec::Confirmed(A, None), Rec::Confirmed(B, None)]
        );
        assert_eq!(rig.pressed(), vec![B]);

        // Legacy behavior from here on.
        rig.key(A, 0).await;
        assert!(rig.take().is_empty());
        advance(ms(5000)).await;
        assert_eq!(rig.expire().await, None);
        rig.key(B, 0).await;
        assert_eq!(rig.take(), vec![Rec::Key(B, 0)]);
    }

    #[tokio::test(start_paused = true)]
    async fn release_keys_skips_keys_the_lease_already_released() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.key(B, 1).await;
        advance(ms(500)).await;
        rig.renew(&[B]).await;
        advance(ms(500)).await;
        rig.expire().await;
        assert_eq!(rig.take().last(), Some(&Rec::Key(A, 0)));

        rig.emu.release_keys(H).await.unwrap();
        assert_eq!(rig.take(), vec![Rec::Key(B, 0), ZERO_MODIFIERS]);
        assert!(!rig.emu.has_pressed_keys(H));
        assert_eq!(rig.expire().await, None);
    }

    #[tokio::test(start_paused = true)]
    async fn destroy_does_not_release_expired_keys_twice_and_drops_the_lease() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.emu.destroy(H).await;
        assert_eq!(rig.take(), vec![ZERO_MODIFIERS]);

        // Recreated handle starts with the lease off.
        rig.emu.create(H).await;
        rig.key(A, 1).await;
        assert_eq!(rig.take(), vec![Rec::Key(A, 1)]);
    }

    #[tokio::test(start_paused = true)]
    async fn lease_enabled_before_create_applies_to_the_handle() {
        let mut rig = Rig::new(RepeatMode::Synthesized);
        rig.emu.set_key_lease(H, true);
        rig.emu.create(H).await;
        let t0 = Instant::now();
        rig.key(A, 1).await;
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t0))]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn lease_enabled_while_a_key_is_held_leases_it_from_then() {
        let mut rig = Rig::new(RepeatMode::Synthesized);
        rig.emu.create(H).await;
        rig.key(A, 1).await;
        rig.take();
        advance(ms(300)).await;

        rig.emu.set_key_lease(H, true);
        let t1 = Instant::now();
        assert_eq!(rig.take(), vec![Rec::Confirmed(A, Some(t1))]);
        assert_eq!(rig.expire().await, at(t1 + ms(1000)));
    }

    const D: u32 = Linux::KeyD as u32;
    const BTN_LEFT: u32 = input_event::BTN_LEFT;

    fn button(state: u32) -> PointerEvent {
        PointerEvent::Button {
            time: 0,
            button: BTN_LEFT,
            state,
        }
    }

    /// Shift held with modifier state 1, then released by its lease.
    async fn rig_with_expired_shift() -> Rig {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 0).await;
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        assert_eq!(rig.take(), vec![Rec::Key(SHIFT, 0), ZERO_MODIFIERS]);
        rig
    }

    #[tokio::test(start_paused = true)]
    async fn after_an_outage_only_the_last_pressed_key_is_pressed_again() {
        for held in [[A, B], [B, A]] {
            let mut rig = Rig::leased(RepeatMode::Synthesized).await;
            rig.key(A, 1).await;
            rig.key(B, 1).await;
            rig.take();
            advance(ms(1000)).await;
            rig.expire().await;
            assert_eq!(rig.take(), vec![Rec::Key(A, 0), Rec::Key(B, 0)]);

            rig.renew_observed(&held).await;
            let t1 = Instant::now();
            assert_eq!(
                rig.take(),
                vec![Rec::Key(B, 1), Rec::Confirmed(B, Some(t1))],
                "held order {held:?}"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_key_whose_repeat_a_later_tap_ended_is_not_pressed_again() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.key(B, 1).await;
        rig.key(B, 0).await;
        advance(ms(1000)).await;
        rig.expire().await;
        assert_eq!(rig.take().last(), Some(&Rec::Key(A, 0)));

        rig.renew_observed(&[A]).await;
        assert!(rig.take().is_empty());
        advance(ms(100)).await;
        rig.renew(&[A]).await;
        assert!(rig.take().is_empty());
        assert_eq!(rig.pressed(), vec![A]);
    }

    #[tokio::test(start_paused = true)]
    async fn release_of_an_expired_shift_injects_nothing() {
        let mut rig = rig_with_expired_shift().await;
        rig.key(SHIFT, 0).await;
        assert!(rig.take().is_empty(), "no press-then-release of Shift");
        assert!(!rig.emu.has_pressed_keys(H));
    }

    #[tokio::test(start_paused = true)]
    async fn a_key_press_restores_an_expired_shift_first_and_only_once() {
        let mut rig = rig_with_expired_shift().await;
        let t1 = Instant::now();
        rig.key(A, 1).await;
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Modifiers(1, 0, 0, 0),
                Rec::Key(A, 1),
                Rec::Confirmed(A, Some(t1)),
            ]
        );
        rig.key(B, 1).await;
        assert_eq!(
            rig.take(),
            vec![Rec::Key(B, 1), Rec::Confirmed(B, Some(t1))]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_mouse_press_restores_an_expired_shift_first() {
        let mut rig = rig_with_expired_shift().await;
        let t1 = Instant::now();
        rig.pointer(button(1)).await;
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Modifiers(1, 0, 0, 0),
                Rec::Button(BTN_LEFT, 1),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn scrolling_restores_an_expired_shift_first() {
        for scroll in [
            PointerEvent::Axis {
                time: 0,
                axis: 0,
                value: 3.0,
                momentum: false,
            },
            PointerEvent::AxisDiscrete120 {
                axis: 0,
                value: 120,
            },
        ] {
            let mut rig = rig_with_expired_shift().await;
            let t1 = Instant::now();
            rig.pointer(scroll).await;
            assert_eq!(
                rig.take(),
                vec![
                    Rec::Key(SHIFT, 1),
                    Rec::Confirmed(SHIFT, Some(t1)),
                    Rec::Modifiers(1, 0, 0, 0),
                    Rec::Scroll,
                ]
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn motion_releases_and_modifier_events_do_not_restore() {
        let mut rig = rig_with_expired_shift().await;
        rig.pointer(PointerEvent::Motion {
            time: 0,
            dx: 1.0,
            dy: 1.0,
        })
        .await;
        rig.pointer(button(0)).await;
        rig.modifiers(4, 0).await;
        let t1 = Instant::now();
        rig.key(CTRL, 1).await;
        rig.key(CTRL, 0).await;
        assert_eq!(
            rig.take(),
            vec![
                Rec::Motion,
                Rec::Button(BTN_LEFT, 0),
                Rec::Modifiers(4, 0, 0, 0),
                Rec::Key(CTRL, 1),
                Rec::Confirmed(CTRL, Some(t1)),
                Rec::Key(CTRL, 0),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn handles_without_lease_never_restore_modifiers() {
        const OTHER: EmulationHandle = 2;
        let mut rig = rig_with_expired_shift().await;
        rig.emu.create(OTHER).await;
        rig.emu.consume(key_event(A, 1), OTHER).await.unwrap();
        rig.emu
            .consume(Event::Pointer(button(1)), OTHER)
            .await
            .unwrap();
        assert_eq!(rig.take(), vec![Rec::Key(A, 1), Rec::Button(BTN_LEFT, 1)]);
    }

    #[tokio::test]
    async fn a_refused_event_changes_no_record_and_is_injected_once_when_repeated() {
        let mut rig = Rig::new(RepeatMode::Synthesized);
        rig.emu.create(H).await;
        rig.plan(&[true]);
        assert!(rig.try_event(key_event(A, 1)).await.is_err());
        assert!(rig.take().is_empty());
        assert!(rig.pressed().is_empty());
        rig.key(A, 1).await;
        assert_eq!(rig.take(), vec![Rec::Key(A, 1)]);
        assert_eq!(rig.pressed(), vec![A]);

        rig.plan(&[true]);
        assert!(rig.try_event(key_event(A, 0)).await.is_err());
        assert!(rig.take().is_empty());
        assert_eq!(rig.pressed(), vec![A]);
        rig.key(A, 0).await;
        assert_eq!(rig.take(), vec![Rec::Key(A, 0)]);
        assert!(rig.pressed().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_release_keeps_the_lease_record_and_its_press_time() {
        let mut rig = Rig::leased(RepeatMode::System).await;
        rig.key(A, 1).await;
        rig.take();
        advance(ms(100)).await;
        rig.plan(&[true]);
        assert!(rig.try_event(key_event(A, 0)).await.is_err());
        assert_eq!(rig.pressed(), vec![A]);

        // Still leased from the original press.
        advance(ms(150)).await; // t = 250
        rig.expire().await;
        assert_eq!(rig.take(), vec![Rec::Key(A, 0)]);
        // 600 ms rule counts from the original press, not the refused release:
        // observed from 401 ms, confirmed at 601 ms.
        advance(ms(151)).await; // t = 401
        rig.renew_observed(&[A]).await;
        assert_eq!(rig.take().first(), Some(&Rec::Key(A, 1)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_press_never_becomes_the_key_pressed_again() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.plan(&[true]);
        assert!(rig.try_event(key_event(B, 1)).await.is_err());
        assert_eq!(rig.pressed(), vec![A]);
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.renew_observed(&[A]).await;
        assert_eq!(rig.take().first(), Some(&Rec::Key(A, 1)));
    }

    #[tokio::test(start_paused = true)]
    async fn keys_refused_by_release_keys_stay_leased_and_expire() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.take();
        rig.plan(&[true]);
        assert!(rig.emu.release_keys(H).await.is_err());
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Confirmed(A, Some(t1)), ZERO_MODIFIERS]
        );
        assert_eq!(rig.pressed(), vec![A]);

        assert_eq!(rig.expire().await, at(t1 + ms(1000)));
        advance(ms(1000)).await;
        rig.expire().await;
        assert_eq!(rig.take(), vec![Rec::Key(A, 0)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_automatic_restore_changes_nothing_and_drops_the_event() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 0).await;
        rig.key(D, 1).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.plan(&[true]);
        assert!(rig.try_event(key_event(A, 1)).await.is_err());
        assert!(rig.take().is_empty(), "A must not reach the backend");
        assert_eq!(rig.pressed(), vec![D, SHIFT]);

        // D is still the key that may be pressed again, and Shift (still
        // released) comes back before it.
        rig.renew_observed(&[SHIFT, D]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Modifiers(1, 0, 0, 0),
                Rec::Key(D, 1),
                Rec::Confirmed(D, Some(t1)),
            ]
        );
        rig.key(A, 1).await;
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t1))]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_explicit_restore_keeps_what_succeeded() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.key(CTRL, 1).await;
        rig.modifiers(5, 0).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        // Shift goes through, Ctrl is refused.
        rig.plan(&[false, true]);
        assert!(rig.emu.restore_modifiers(H).await.is_err());
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(SHIFT, 1), Rec::Confirmed(SHIFT, Some(t1))]
        );

        rig.emu.restore_modifiers(H).await.unwrap();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(CTRL, 1),
                Rec::Confirmed(CTRL, Some(t1)),
                Rec::Modifiers(5, 0, 0, 0)
            ]
        );
    }

    /// Shift+A held (A repeating), then both released by their lease.
    async fn rig_with_expired_shift_a() -> Rig {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 0).await;
        rig.key(A, 1).await;
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 0), Rec::Key(SHIFT, 0), ZERO_MODIFIERS]
        );
        rig
    }

    #[tokio::test(start_paused = true)]
    async fn renewal_restores_listed_modifiers_before_pressing_a_key_again() {
        let mut rig = rig_with_expired_shift_a().await;
        rig.renew_observed(&[SHIFT, A]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Modifiers(1, 0, 0, 0),
                Rec::Key(A, 1),
                Rec::Confirmed(A, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn renewal_does_not_restore_a_modifier_it_does_not_list() {
        let mut rig = rig_with_expired_shift_a().await;
        rig.renew_observed(&[A]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t1))]
        );
        // Shift's release, still on the way, then injects nothing.
        rig.key(SHIFT, 0).await;
        assert!(rig.take().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn renewal_pressing_nothing_again_restores_no_modifier() {
        let mut rig = rig_with_expired_shift().await;
        rig.renew_observed(&[SHIFT]).await;
        assert!(rig.take().is_empty());
        advance(ms(100)).await;
        rig.renew(&[SHIFT]).await;
        assert!(rig.take().is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn refused_modifier_restore_on_renewal_presses_nothing_and_retries() {
        let mut rig = rig_with_expired_shift_a().await;
        rig.renew(&[SHIFT, A]).await;
        advance(ms(100)).await;
        rig.renew(&[SHIFT, A]).await;
        advance(ms(100)).await;
        // The confirming frame: restoring Shift is refused.
        rig.plan(&[true]);
        assert!(rig.emu.renew_key_lease(H, &[SHIFT, A]).await.is_err());
        assert!(rig.take().is_empty(), "A must not come back without Shift");

        // Already confirmed: the very next renewal retries.
        advance(ms(100)).await;
        rig.renew(&[SHIFT, A]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Modifiers(1, 0, 0, 0),
                Rec::Key(A, 1),
                Rec::Confirmed(A, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_modifier_state_replay_is_retried_by_the_next_restore() {
        let mut rig = rig_with_expired_shift().await;
        // Shift goes through, the replay is refused, so B is dropped.
        rig.plan(&[false, true]);
        assert!(rig.try_event(key_event(B, 1)).await.is_err());
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(SHIFT, 1), Rec::Confirmed(SHIFT, Some(t1))]
        );

        rig.key(B, 1).await;
        assert_eq!(
            rig.take(),
            vec![
                Rec::Modifiers(1, 0, 0, 0),
                Rec::Key(B, 1),
                Rec::Confirmed(B, Some(t1)),
            ]
        );
        // Replayed once only.
        rig.pointer(button(1)).await;
        assert_eq!(rig.take(), vec![Rec::Button(BTN_LEFT, 1)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_zero_snapshot_older_than_the_shift_press_is_not_replayed() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.modifiers(0, 0).await; // entry snapshot only, as from Windows capture
        rig.key(SHIFT, 1).await;
        rig.key(A, 1).await;
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.renew_observed(&[SHIFT, A]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Key(A, 1),
                Rec::Confirmed(A, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_crossing_ctrl_snapshot_is_not_replayed_after_later_modifier_keys() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.modifiers(4, 0).await; // Ctrl bit carried across the edge
        rig.key(CTRL, 0).await; // never pressed here: dropped, but invalidates too
        rig.key(SHIFT, 1).await; // a processed modifier key: snapshot stale
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.key(B, 1).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Key(B, 1),
                Rec::Confirmed(B, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_processed_modifier_release_invalidates_the_snapshot() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.key(CTRL, 1).await;
        rig.modifiers(5, 0).await;
        rig.key(CTRL, 0).await; // the snapshot still has Ctrl: stale now
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.key(B, 1).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Key(B, 1),
                Rec::Confirmed(B, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_invalidated_snapshot_leaves_no_pending_replay() {
        let mut rig = rig_with_expired_shift().await;
        // Shift goes through, the replay is refused: a replay is pending.
        rig.plan(&[false, true]);
        assert!(rig.try_event(key_event(B, 1)).await.is_err());
        rig.take();

        rig.key(CTRL, 1).await; // invalidates the snapshot and the pending replay
        rig.take();
        let t1 = Instant::now();
        rig.key(B, 1).await;
        assert_eq!(
            rig.take(),
            vec![Rec::Key(B, 1), Rec::Confirmed(B, Some(t1))]
        );
        assert!(!rig.emu.leases[&H].needs_modifier_restore());
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_modifier_key_keeps_the_snapshot() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 0).await;
        rig.plan(&[true]);
        assert!(rig.try_event(key_event(CTRL, 1)).await.is_err());
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        // The refused Ctrl press changed nothing, so the snapshot still holds.
        rig.key(B, 1).await;
        assert_eq!(
            rig.take()[..3],
            [
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(Instant::now())),
                Rec::Modifiers(1, 0, 0, 0),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_dropped_release_of_a_crossing_ctrl_invalidates_the_snapshot() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await; // before the snapshot, so it cannot invalidate it
        rig.modifiers(5, 0).await; // Shift plus a Ctrl carried across the edge
        rig.key(CTRL, 0).await; // never pressed here: dropped, nothing injected
        assert!(rig.take().ends_with(&[Rec::Modifiers(5, 0, 0, 0)]));
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.key(B, 1).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Key(B, 1),
                Rec::Confirmed(B, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_dropped_repeated_modifier_press_keeps_the_snapshot() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.modifiers(1, 0).await;
        rig.key(SHIFT, 1).await; // duplicate press: dropped, snapshot kept
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.key(B, 1).await;
        assert_eq!(rig.take().get(2), Some(&Rec::Modifiers(1, 0, 0, 0)));
    }

    #[tokio::test(start_paused = true)]
    async fn a_stall_backlog_does_not_type_an_extra_key() {
        for mode in [RepeatMode::System, RepeatMode::Synthesized] {
            let mut rig = Rig::leased(mode).await;
            let t0 = Instant::now();
            rig.key(A, 1).await;
            advance(ms(1000)).await;
            rig.expire().await; // released by the lease
            advance(ms(100)).await;

            // The backlog arrives at once.
            let t1 = Instant::now();
            rig.renew(&[A]).await;
            rig.renew(&[A]).await;
            rig.key(A, 0).await;
            rig.key(A, 1).await;
            rig.key(A, 0).await;
            assert_eq!(
                rig.take(),
                vec![
                    Rec::Key(A, 1),
                    Rec::Confirmed(A, Some(t0)),
                    Rec::Key(A, 0), // by the lease
                    Rec::Key(A, 1), // the real next press, not a renewal
                    Rec::Confirmed(A, Some(t1)),
                    Rec::Key(A, 0),
                ],
                "{mode:?}"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_short_stall_backlog_neither_presses_nor_reopens_the_gate() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.take();
        advance(ms(600)).await; // gate closed, not yet released
        rig.expire().await;
        assert!(rig.take().is_empty());

        rig.renew(&[A]).await;
        rig.key(A, 0).await;
        assert_eq!(rig.take(), vec![Rec::Key(A, 0)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_released_key_comes_back_on_the_third_frame_after_a_stall() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        advance(ms(300)).await;
        for _ in 0..2 {
            rig.renew(&[A]).await;
            assert!(rig.take().is_empty());
            advance(ms(100)).await;
        }
        rig.renew(&[A]).await; // 200 ms into the observation
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t1))]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn an_active_key_reopens_its_gate_on_the_third_frame_after_a_stall() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.take();

        advance(ms(600)).await;
        for _ in 0..2 {
            rig.renew(&[A]).await;
            assert!(rig.take().is_empty());
            advance(ms(100)).await;
        }
        rig.renew(&[A]).await;
        let t1 = Instant::now();
        assert_eq!(rig.take(), vec![Rec::Confirmed(A, Some(t1))]);
        // Timely renewals from here on confirm every frame.
        advance(ms(100)).await;
        rig.renew(&[A]).await;
        assert_eq!(rig.take(), vec![Rec::Confirmed(A, Some(t1 + ms(100)))]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_gap_during_the_observation_starts_it_over() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.take();

        advance(ms(600)).await;
        rig.renew(&[A]).await;
        advance(ms(300)).await; // over 250 ms: starts over at 900 ms
        rig.renew(&[A]).await;
        advance(ms(100)).await;
        rig.renew(&[A]).await;
        assert!(rig.take().is_empty());
        advance(ms(50)).await; // 150 ms since the restart
        rig.renew(&[A]).await;
        assert_eq!(rig.take(), vec![Rec::Confirmed(A, Some(Instant::now()))]);
    }

    #[tokio::test(start_paused = true)]
    async fn an_abandoned_observation_releases_a_second_after_the_last_renewal() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        rig.take();

        advance(ms(600)).await;
        rig.renew(&[A]).await;
        let last = Instant::now();
        assert!(rig.take().is_empty());
        assert_eq!(rig.expire().await, at(last + ms(1000)));
        advance(ms(999)).await;
        assert_eq!(rig.expire().await, at(last + ms(1000)));
        assert!(rig.take().is_empty());
        advance(ms(1)).await;
        assert_eq!(rig.expire().await, None);
        assert_eq!(rig.take(), vec![Rec::Key(A, 0)]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_late_release_of_an_expired_modifier_invalidates_the_snapshot() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.key(CTRL, 1).await;
        rig.modifiers(5, 0).await;
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.key(SHIFT, 0).await; // released by the lease: not injected
        assert!(rig.take().is_empty());
        rig.key(B, 1).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(CTRL, 1),
                Rec::Confirmed(CTRL, Some(t1)),
                Rec::Key(B, 1),
                Rec::Confirmed(B, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_modifier_release_keeps_the_snapshot() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(SHIFT, 1).await;
        rig.key(CTRL, 1).await;
        rig.modifiers(5, 0).await;
        rig.plan(&[true]);
        assert!(rig.try_event(key_event(CTRL, 0)).await.is_err());
        rig.take();
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();

        rig.key(B, 1).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![
                Rec::Key(SHIFT, 1),
                Rec::Confirmed(SHIFT, Some(t1)),
                Rec::Key(CTRL, 1),
                Rec::Confirmed(CTRL, Some(t1)),
                Rec::Modifiers(5, 0, 0, 0),
                Rec::Key(B, 1),
                Rec::Confirmed(B, Some(t1)),
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_key_pressed_again_and_expired_again_is_observed_again() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();
        advance(ms(300)).await;
        rig.renew_observed(&[A]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t1))]
        );

        // A second stall: released again, and observed again on recovery.
        advance(ms(1000)).await;
        rig.expire().await;
        assert_eq!(rig.take(), vec![Rec::Key(A, 0)]);
        advance(ms(300)).await;
        rig.renew(&[A]).await;
        assert!(rig.take().is_empty(), "first frame after the stall");
        advance(ms(100)).await;
        rig.renew(&[A]).await;
        assert!(rig.take().is_empty());
        advance(ms(100)).await;
        rig.renew(&[A]).await;
        let t2 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t2))]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn a_refused_repress_is_retried_by_the_next_frame_without_observing() {
        let mut rig = Rig::leased(RepeatMode::Synthesized).await;
        rig.key(A, 1).await;
        advance(ms(1000)).await;
        rig.expire().await;
        rig.take();
        advance(ms(300)).await;
        rig.renew(&[A]).await;
        advance(ms(100)).await;
        rig.renew(&[A]).await;
        advance(ms(100)).await;
        // The confirming frame: pressing A again is refused.
        rig.plan(&[true]);
        assert!(rig.emu.renew_key_lease(H, &[A]).await.is_err());
        assert!(rig.take().is_empty());
        assert_eq!(rig.pressed(), vec![A]);

        advance(ms(100)).await;
        rig.renew(&[A]).await;
        let t1 = Instant::now();
        assert_eq!(
            rig.take(),
            vec![Rec::Key(A, 1), Rec::Confirmed(A, Some(t1))]
        );
    }
}
