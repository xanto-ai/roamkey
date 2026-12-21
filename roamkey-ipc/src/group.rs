//! Types shared between the daemon and the frontends for the
//! host/member grouping feature (one keyboard-and-mouse "host" that
//! discovers and controls nearby "member" computers), plus the pure
//! placement rules used to put discovered computers around the host.
//!
//! Nothing in here touches the network, the file system or the clock.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::{ClientHandle, Position, arrangement::Cell, thumb::Thumb};

/// What this computer currently is (G01).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Not part of any group: shows the home screen and can be found
    /// by a host.
    #[default]
    Standby,
    /// The computer with the keyboard and mouse.
    Host,
    /// Controlled by a host.
    Member,
}

/// Operating system family of a computer (G02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceOs {
    Macos,
    Windows,
    Linux,
}

/// Name, LAN address and identity of this computer (G03).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalIdentity {
    /// User-facing computer name.
    pub name: String,
    /// Primary LAN address; `None` when not connected to a network.
    pub address: Option<IpAddr>,
    /// Certificate fingerprint of this computer.
    pub fingerprint: String,
    pub os: DeviceOs,
    /// Colour blocks of this computer's desktop wallpaper (feature 003,
    /// G03); the host draws its own tile with them. `None` when the
    /// wallpaper cannot be read.
    #[serde(default)]
    pub wallpaper: Option<Thumb>,
}

/// Connection state of the host a member belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OwnerStatus {
    /// The host currently has a session with this computer.
    Connected,
    /// The host is on the network but not connected.
    Online,
    /// The host is not on the network.
    Offline,
}

/// The host this computer belongs to, as shown on the member screen
/// (G04).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerInfo {
    pub fingerprint: String,
    pub name: String,
    pub address: Option<IpAddr>,
    pub status: OwnerStatus,
}

/// A host seen on the local network (G05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostInfo {
    pub fingerprint: String,
    pub name: String,
    pub address: Option<IpAddr>,
    pub os: Option<DeviceOs>,
}

/// A decision the user has to make on a standby or member computer
/// (G06).
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JoinPrompt {
    /// Nothing to decide.
    #[default]
    None,
    /// Several hosts are nearby; pick one.
    Choose,
    /// Join this host (instead of the current one)?
    Confirm { fingerprint: String },
    /// Reconnect to the host this computer belongs to?
    Reconnect { fingerprint: String },
}

/// State of one computer in the host's device list (G08).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceStatus {
    Connected,
    Connecting,
    Offline,
    /// The member disconnected from this host (or now belongs to
    /// another host).
    Disconnected,
    /// Belongs to this host but every side is taken.
    WaitingArrangement,
    /// A standby computer that has not joined (yet).
    WaitingConfirm,
    /// Belongs to this host but the user has not allowed it yet. Tiles
    /// in this state have neither a `handle` nor a `side`.
    WaitingApproval,
}

/// One computer in the host's device list (G07, data-model E05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceTile {
    /// Fingerprint when known, otherwise `handle:<n>`.
    pub key: String,
    /// Outgoing connection, if one exists.
    pub handle: Option<ClientHandle>,
    pub fingerprint: Option<String>,
    pub name: String,
    pub os: Option<DeviceOs>,
    pub address: Option<IpAddr>,
    /// `None` while waiting to be arranged (or not part of the group).
    ///
    /// Transitional (feature 003, until the frontend uses `cell`): the
    /// side of the host the computer is directly next to, `None` when
    /// its cell does not touch the host.
    pub side: Option<Position>,
    pub status: DeviceStatus,
    /// Cell on the arrangement grid (feature 003, G07). Always `None` for
    /// [`DeviceStatus::WaitingConfirm`] and [`DeviceStatus::WaitingApproval`]
    /// entries: those are not part of the arrangement.
    #[serde(default)]
    pub cell: Option<Cell>,
    /// Colour blocks of the computer's wallpaper, from its advertisement;
    /// `None` when it publishes none (the tile then uses its own gradient).
    #[serde(default)]
    pub wallpaper: Option<Thumb>,
    /// `false` while the computer is online but the cursor cannot get to
    /// it (only around a corner past an offline computer).
    #[serde(default)]
    pub reachable: bool,
    /// The computer's session announced group support (`CAP_GROUP_V1`):
    /// its tile offers "Identify".
    #[serde(default)]
    pub group: bool,
}

/// Whether "make this the host instead" is possible on a member (G15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TakeOverStatus {
    Available,
    Unavailable(TakeOverBlock),
    /// A request was sent and no answer has arrived yet.
    InProgress,
    /// The last attempt failed.
    Failed(TakeOverFailure),
}

/// Why taking over is not possible right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TakeOverBlock {
    /// This computer is not a member.
    NotMember,
    /// The host it belongs to is not online and connected.
    HostOffline,
    /// The host runs a version without group support.
    HostTooOld,
    /// The host is handing over to another computer.
    Busy,
}

/// How a take-over attempt failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TakeOverFailure {
    /// The host did not answer in time.
    NoAnswer,
    /// The host declined.
    Denied,
}

/// Order in which discovered computers are placed around the host.
pub const SIDE_ORDER: [Position; 4] = [
    Position::Right,
    Position::Left,
    Position::Bottom,
    Position::Top,
];

/// First free side in the order right, left, bottom, top (G09).
/// `None` when all four sides are taken.
pub fn next_free_side<I>(occupied: I) -> Option<Position>
where
    I: IntoIterator<Item = Position>,
{
    let occupied: Vec<Position> = occupied.into_iter().collect();
    SIDE_ORDER.into_iter().find(|side| !occupied.contains(side))
}

/// Move `mover` to `target` (G10). When another device already sits on
/// `target` the two swap sides.
///
/// Returns the full, updated assignment in the input order. The input
/// is returned unchanged when `mover` is not in `sides`, or when
/// `mover` has no side yet and `target` is taken (a swap would leave
/// the displaced device without a side, i.e. unusable).
pub fn move_to_side<K>(
    sides: &[(K, Option<Position>)],
    mover: &K,
    target: Position,
) -> Vec<(K, Option<Position>)>
where
    K: PartialEq + Clone,
{
    let mut result = sides.to_vec();
    let Some(mover_idx) = result.iter().position(|(k, _)| k == mover) else {
        return result;
    };
    let from = result[mover_idx].1;
    if from == Some(target) {
        return result;
    }
    let occupant = result
        .iter()
        .position(|(k, side)| k != mover && *side == Some(target));
    match (occupant, from) {
        (Some(_), None) => return result,
        (Some(idx), Some(from)) => result[idx].1 = Some(from),
        (None, _) => {}
    }
    result[mover_idx].1 = Some(target);
    result
}

/// Number of bytes in a certificate fingerprint (SHA-256).
const FINGERPRINT_BYTES: usize = 32;

/// Canonical form of a certificate fingerprint: 32 lowercase hex byte
/// pairs separated by `:` — the format the daemon itself produces.
/// Surrounding whitespace is ignored and upper-case hex is accepted.
/// Anything else (wrong length, other separators, non-hex characters)
/// is rejected with `None`, so an untrusted value can never match a
/// trusted one by accident.
pub fn normalize_fingerprint(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let mut out = String::with_capacity(FINGERPRINT_BYTES * 3 - 1);
    let mut groups = 0usize;
    for group in raw.split(':') {
        let mut chars = group.chars();
        let (Some(hi), Some(lo), None) = (chars.next(), chars.next(), chars.next()) else {
            return None;
        };
        if !hi.is_ascii_hexdigit() || !lo.is_ascii_hexdigit() {
            return None;
        }
        groups += 1;
        if groups > FINGERPRINT_BYTES {
            return None;
        }
        if groups > 1 {
            out.push(':');
        }
        out.push(hi.to_ascii_lowercase());
        out.push(lo.to_ascii_lowercase());
    }
    (groups == FINGERPRINT_BYTES).then_some(out)
}

/// The 32 raw bytes of a fingerprint in any form
/// [`normalize_fingerprint`] accepts (the wire format of `GroupLayout`
/// and `OwnerTransfer`, contracts 5.7).
pub fn fingerprint_bytes(text: &str) -> Option<[u8; FINGERPRINT_BYTES]> {
    let canonical = normalize_fingerprint(text)?;
    let mut out = [0u8; FINGERPRINT_BYTES];
    for (byte, pair) in out.iter_mut().zip(canonical.split(':')) {
        *byte = u8::from_str_radix(pair, 16).ok()?;
    }
    Some(out)
}

/// Canonical text of a fingerprint received as raw bytes: the format
/// [`normalize_fingerprint`] produces.
pub fn fingerprint_text(bytes: &[u8; FINGERPRINT_BYTES]) -> String {
    bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(":")
}

#[cfg(test)]
mod tests {
    use super::*;
    use Position::*;

    #[test]
    fn next_free_side_goes_right_left_bottom_top() {
        assert_eq!(next_free_side([]), Some(Right));
        assert_eq!(next_free_side([Right]), Some(Left));
        assert_eq!(next_free_side([Right, Left]), Some(Bottom));
        assert_eq!(next_free_side([Left, Right, Bottom]), Some(Top));
    }

    #[test]
    fn next_free_side_skips_any_taken_side() {
        // A manual connection on the left does not push the next
        // device past the free right side.
        assert_eq!(next_free_side([Left]), Some(Right));
        assert_eq!(next_free_side([Right, Bottom]), Some(Left));
        assert_eq!(next_free_side([Right, Right, Left]), Some(Bottom));
    }

    #[test]
    fn next_free_side_none_when_all_taken() {
        assert_eq!(next_free_side([Right, Left, Bottom, Top]), None);
        assert_eq!(next_free_side([Top, Bottom, Left, Right, Right]), None);
    }

    #[test]
    fn move_to_free_side_moves_only_the_mover() {
        let sides = [(1u64, Some(Right)), (2, Some(Left))];
        assert_eq!(
            move_to_side(&sides, &1, Bottom),
            vec![(1, Some(Bottom)), (2, Some(Left))]
        );
    }

    #[test]
    fn move_to_taken_side_swaps_both() {
        let sides = [(1u64, Some(Right)), (2, Some(Left)), (3, Some(Bottom))];
        assert_eq!(
            move_to_side(&sides, &1, Left),
            vec![(1, Some(Left)), (2, Some(Right)), (3, Some(Bottom))]
        );
    }

    #[test]
    fn move_to_current_side_is_a_no_op() {
        let sides = [(1u64, Some(Right)), (2, Some(Left))];
        assert_eq!(move_to_side(&sides, &1, Right), sides.to_vec());
    }

    #[test]
    fn move_unknown_device_is_a_no_op() {
        let sides = [(1u64, Some(Right))];
        assert_eq!(move_to_side(&sides, &9, Left), sides.to_vec());
    }

    #[test]
    fn move_unplaced_device_onto_taken_side_is_refused() {
        let sides = [(1u64, Some(Right)), (2, None)];
        assert_eq!(move_to_side(&sides, &2, Right), sides.to_vec());
        // ...but it may take a free side.
        assert_eq!(
            move_to_side(&sides, &2, Top),
            vec![(1, Some(Right)), (2, Some(Top))]
        );
    }

    const SAMPLE_FP: &str = "a7:42:1c:e9:5b:03:f8:6d:92:b4:17:c0:3e:a5:48:d1:6f:2b:90:e3:c7:58:0a:14:bd:66:f1:29:83:4e:d7:c5";

    #[test]
    fn normalize_fingerprint_accepts_canonical_and_case_variants() {
        assert_eq!(normalize_fingerprint(SAMPLE_FP).as_deref(), Some(SAMPLE_FP));
        let upper = format!("  {}\n", SAMPLE_FP.to_ascii_uppercase());
        assert_eq!(normalize_fingerprint(&upper).as_deref(), Some(SAMPLE_FP));
    }

    #[test]
    fn normalize_fingerprint_rejects_malformed_values() {
        let bare_hex = SAMPLE_FP.replace(':', "");
        let short = &SAMPLE_FP[..SAMPLE_FP.len() - 3];
        let long = format!("{SAMPLE_FP}:00");
        let non_hex = SAMPLE_FP.replacen("a7", "g7", 1);
        let dashes = SAMPLE_FP.replace(':', "-");
        // Multi-byte characters must not panic or slip through.
        let unicode = SAMPLE_FP.replacen("a7", "é7", 1);
        let fullwidth = SAMPLE_FP.replacen("a7", "ａ7", 1);
        for bad in [
            "",
            "sample-fingerprint",
            bare_hex.as_str(),
            short,
            long.as_str(),
            non_hex.as_str(),
            dashes.as_str(),
            unicode.as_str(),
            fullwidth.as_str(),
            "::",
        ] {
            assert_eq!(normalize_fingerprint(bad), None, "accepted {bad:?}");
        }
    }

    #[test]
    fn shared_types_round_trip_json() {
        let tile = DeviceTile {
            key: SAMPLE_FP.into(),
            handle: Some(3),
            fingerprint: Some(SAMPLE_FP.into()),
            name: "sample-studio".into(),
            os: Some(DeviceOs::Macos),
            address: Some("192.0.2.20".parse().unwrap()),
            side: Some(Right),
            status: DeviceStatus::WaitingArrangement,
            cell: Some(Cell::new(1, 0)),
            wallpaper: None,
            reachable: true,
            group: true,
        };
        let json = serde_json::to_string(&tile).unwrap();
        assert_eq!(serde_json::from_str::<DeviceTile>(&json).unwrap(), tile);

        let waiting = DeviceTile {
            handle: None,
            side: None,
            status: DeviceStatus::WaitingApproval,
            cell: None,
            reachable: false,
            group: false,
            ..tile
        };
        let json = serde_json::to_string(&waiting).unwrap();
        assert!(json.contains("\"status\":\"WaitingApproval\""), "{json}");
        assert_eq!(serde_json::from_str::<DeviceTile>(&json).unwrap(), waiting);

        for prompt in [
            JoinPrompt::None,
            JoinPrompt::Choose,
            JoinPrompt::Confirm {
                fingerprint: SAMPLE_FP.into(),
            },
            JoinPrompt::Reconnect {
                fingerprint: SAMPLE_FP.into(),
            },
        ] {
            let json = serde_json::to_string(&prompt).unwrap();
            assert_eq!(serde_json::from_str::<JoinPrompt>(&json).unwrap(), prompt);
        }
        assert_eq!(serde_json::to_string(&Role::Member).unwrap(), "\"member\"");
        assert_eq!(
            serde_json::to_string(&DeviceOs::Windows).unwrap(),
            "\"windows\""
        );
    }

    fn sample_thumb() -> Thumb {
        let mut rgb = [0u8; 120];
        for (i, b) in rgb.iter_mut().enumerate() {
            *b = (i * 7 % 256) as u8;
        }
        Thumb::new(rgb)
    }

    #[test]
    fn tile_with_cell_and_wallpaper_round_trips_json() {
        let tile = DeviceTile {
            key: SAMPLE_FP.into(),
            handle: Some(4),
            fingerprint: Some(SAMPLE_FP.into()),
            name: "sample-mini".into(),
            os: Some(DeviceOs::Linux),
            address: None,
            side: None,
            status: DeviceStatus::Connected,
            cell: Some(Cell::new(-2, 3)),
            wallpaper: Some(sample_thumb()),
            reachable: false,
            group: true,
        };
        let json = serde_json::to_string(&tile).unwrap();
        assert_eq!(serde_json::from_str::<DeviceTile>(&json).unwrap(), tile);
    }

    #[test]
    fn local_identity_with_wallpaper_round_trips_json() {
        let identity = LocalIdentity {
            name: "sample-desk".into(),
            address: Some("192.0.2.7".parse().unwrap()),
            fingerprint: SAMPLE_FP.into(),
            os: DeviceOs::Macos,
            wallpaper: Some(sample_thumb()),
        };
        let json = serde_json::to_string(&identity).unwrap();
        assert_eq!(
            serde_json::from_str::<LocalIdentity>(&json).unwrap(),
            identity
        );
        let without = LocalIdentity {
            wallpaper: None,
            ..identity
        };
        let json = serde_json::to_string(&without).unwrap();
        assert_eq!(
            serde_json::from_str::<LocalIdentity>(&json).unwrap(),
            without
        );
    }

    #[test]
    fn messages_without_the_new_fields_still_decode() {
        // Written by a daemon from before feature 003.
        let identity = r#"{"name":"sample-desk","address":null,"fingerprint":"x","os":"linux"}"#;
        let identity: LocalIdentity = serde_json::from_str(identity).unwrap();
        assert_eq!(identity.wallpaper, None);
        let tile = r#"{"key":"k","handle":null,"fingerprint":null,"name":"n","os":null,
            "address":null,"side":"left","status":"Connected"}"#;
        let tile: DeviceTile = serde_json::from_str(tile).unwrap();
        assert_eq!(
            (tile.cell, tile.wallpaper, tile.reachable, tile.group),
            (None, None, false, false)
        );
    }

    #[test]
    fn take_over_status_round_trips_json() {
        for status in [
            TakeOverStatus::Available,
            TakeOverStatus::InProgress,
            TakeOverStatus::Unavailable(TakeOverBlock::NotMember),
            TakeOverStatus::Unavailable(TakeOverBlock::HostOffline),
            TakeOverStatus::Unavailable(TakeOverBlock::HostTooOld),
            TakeOverStatus::Unavailable(TakeOverBlock::Busy),
            TakeOverStatus::Failed(TakeOverFailure::NoAnswer),
            TakeOverStatus::Failed(TakeOverFailure::Denied),
        ] {
            let json = serde_json::to_string(&status).unwrap();
            assert_eq!(
                serde_json::from_str::<TakeOverStatus>(&json).unwrap(),
                status
            );
        }
    }

    #[test]
    fn fingerprint_bytes_and_text_round_trip() {
        let bytes = fingerprint_bytes(SAMPLE_FP).expect("valid");
        assert_eq!(bytes[0], 0xa7);
        assert_eq!(bytes[31], 0xc5);
        assert_eq!(fingerprint_text(&bytes), SAMPLE_FP);
        // Any accepted spelling gives the same bytes.
        let upper = format!(" {} ", SAMPLE_FP.to_ascii_uppercase());
        assert_eq!(fingerprint_bytes(&upper), Some(bytes));
        for raw in [[0u8; 32], [0xff; 32], core::array::from_fn(|i| i as u8)] {
            let text = fingerprint_text(&raw);
            assert_eq!(normalize_fingerprint(&text).as_deref(), Some(text.as_str()));
            assert_eq!(fingerprint_bytes(&text), Some(raw));
        }
    }

    #[test]
    fn fingerprint_bytes_rejects_malformed_text() {
        let short = &SAMPLE_FP[..SAMPLE_FP.len() - 3];
        let long = format!("{SAMPLE_FP}:00");
        for bad in [
            "",
            "sample-fingerprint",
            short,
            long.as_str(),
            &SAMPLE_FP.replace(':', ""),
            &SAMPLE_FP.replacen("a7", "zz", 1),
            &SAMPLE_FP.replacen("a7", "é7", 1),
        ] {
            assert_eq!(fingerprint_bytes(bad), None, "accepted {bad:?}");
        }
    }
}
