//! Events 41 and 42: a host has its computers install a new version together
//! (feature 015, U01).
//!
//! An order names the step a computer should be at, not a one-off command, so
//! repeating or losing one does no harm. It carries a version and nothing
//! else: no address and no file. The computer finds out by itself where to
//! get that version and whether it is genuine.

use num_enum::{IntoPrimitive, TryFromPrimitive};

use crate::{EventType, ProtoEvent, ProtocolError, take_u32, take_u64};

const UPDATE_VERSION: u8 = 1;
/// Longest version text in either event.
pub const UPDATE_VERSION_TEXT_MAX: usize = 32;
/// The computer is sending or receiving files.
pub const UPDATE_FLAG_TRANSFERRING: u8 = 1 << 0;
/// The system does not let RoamKey control the computer.
pub const UPDATE_FLAG_NEEDS_PERMISSION: u8 = 1 << 1;

/// Largest codes of `support`, `state` and `error` (U03).
const SUPPORT_MAX: u8 = 5;
const STATE_MAX: u8 = 7;
const ERROR_MAX: u8 = 16;

/// What the host wants a computer to be doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum UpdateStep {
    /// Only answer with a report.
    Query = 1,
    /// Download and check the version.
    Prepare = 2,
    /// Stay ready.
    Hold = 3,
    /// The installation starts in `secs` seconds.
    Countdown = 4,
    /// Install now.
    Install = 5,
    /// Give up and remove what was downloaded.
    Cancel = 6,
}

/// Event 41, host -> controlled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateOrder {
    /// Tells two updates apart; 0 for a plain query.
    pub run: u64,
    /// Goes up when a failed computer should try again.
    pub attempt: u8,
    pub step: UpdateStep,
    /// Seconds left, for [`UpdateStep::Countdown`].
    pub secs: u8,
    /// The host can start an update for the whole group.
    pub can_lead: bool,
    /// Empty for a query.
    pub version: String,
}

/// Event 42, controlled -> host. `support`, `state` and `error` are the codes
/// of U03 (`roamkey_ipc::update`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateReport {
    pub run: u64,
    pub attempt: u8,
    /// Goes up with every report sent, to drop reports that arrive late.
    pub rev: u32,
    /// Version the computer is running.
    pub version: String,
    pub support: u8,
    pub state: u8,
    /// 0-100
    pub percent: u8,
    /// 0 for none
    pub error: u8,
    pub flags: u8,
}

const fn invalid(what: &'static str) -> ProtocolError {
    ProtocolError::InvalidUpdateFrame(what)
}

fn start(tag: EventType) -> Vec<u8> {
    let mut buf = Vec::with_capacity(64);
    buf.extend([tag as u8, UPDATE_VERSION]);
    buf
}

fn push_version(buf: &mut Vec<u8>, version: &str) -> Result<(), ProtocolError> {
    if version.len() > UPDATE_VERSION_TEXT_MAX || !version.is_ascii() {
        return Err(invalid("version text"));
    }
    buf.push(version.len() as u8);
    buf.extend_from_slice(version.as_bytes());
    Ok(())
}

fn take_u8(data: &mut &[u8]) -> Result<u8, ProtocolError> {
    let (&first, rest) = data.split_first().ok_or(invalid("truncated"))?;
    *data = rest;
    Ok(first)
}

/// The version text, which ends the frame.
fn take_version(data: &mut &[u8]) -> Result<String, ProtocolError> {
    let len = usize::from(take_u8(data)?);
    if len > UPDATE_VERSION_TEXT_MAX || data.len() != len || !data.is_ascii() {
        return Err(invalid("version text"));
    }
    String::from_utf8(data.to_vec()).map_err(|_| invalid("version text"))
}

fn check_prefix(data: &mut &[u8], tag: EventType) -> Result<(), ProtocolError> {
    if take_u8(data)? != tag as u8 {
        return Err(invalid("unexpected event tag"));
    }
    if take_u8(data)? != UPDATE_VERSION {
        return Err(invalid("unknown version"));
    }
    Ok(())
}

/// Encode event 41 or 42.
///
/// Wire format, big-endian: `[41][1][run u64][attempt][step][secs][can_lead]
/// [len][version]` and `[42][1][run u64][attempt][rev u32][support][state]
/// [percent][error][flags][len][version]`.
///
/// Panics if `event` is neither.
pub fn encode_update(event: &ProtoEvent) -> Result<Vec<u8>, ProtocolError> {
    match event {
        ProtoEvent::UpdateOrder(order) => {
            let mut buf = start(EventType::UpdateOrder);
            buf.extend_from_slice(&order.run.to_be_bytes());
            buf.extend([
                order.attempt,
                order.step.into(),
                order.secs,
                u8::from(order.can_lead),
            ]);
            push_version(&mut buf, &order.version)?;
            Ok(buf)
        }
        ProtoEvent::UpdateReport(report) => {
            check_report(report)?;
            let mut buf = start(EventType::UpdateReport);
            buf.extend_from_slice(&report.run.to_be_bytes());
            buf.push(report.attempt);
            buf.extend_from_slice(&report.rev.to_be_bytes());
            buf.extend([
                report.support,
                report.state,
                report.percent,
                report.error,
                report.flags,
            ]);
            push_version(&mut buf, &report.version)?;
            Ok(buf)
        }
        _ => panic!("encode_update called on another event"),
    }
}

fn check_report(report: &UpdateReport) -> Result<(), ProtocolError> {
    if report.support > SUPPORT_MAX
        || report.state > STATE_MAX
        || report.percent > 100
        || report.error > ERROR_MAX
    {
        return Err(invalid("value out of range"));
    }
    Ok(())
}

/// Decode what [`encode_update`] produced. A version, length or value it does
/// not know is an error.
pub fn decode_update(buf: &[u8]) -> Result<ProtoEvent, ProtocolError> {
    let truncated = |_| invalid("truncated");
    let mut data = buf;
    if buf.first() == Some(&(EventType::UpdateOrder as u8)) {
        check_prefix(&mut data, EventType::UpdateOrder)?;
        let order = UpdateOrder {
            run: take_u64(&mut data).map_err(truncated)?,
            attempt: take_u8(&mut data)?,
            step: UpdateStep::try_from(take_u8(&mut data)?).map_err(|_| invalid("unknown step"))?,
            secs: take_u8(&mut data)?,
            can_lead: match take_u8(&mut data)? {
                0 => false,
                1 => true,
                _ => return Err(invalid("value out of range")),
            },
            version: take_version(&mut data)?,
        };
        return Ok(ProtoEvent::UpdateOrder(order));
    }
    check_prefix(&mut data, EventType::UpdateReport)?;
    let report = UpdateReport {
        run: take_u64(&mut data).map_err(truncated)?,
        attempt: take_u8(&mut data)?,
        rev: take_u32(&mut data).map_err(truncated)?,
        support: take_u8(&mut data)?,
        state: take_u8(&mut data)?,
        percent: take_u8(&mut data)?,
        error: take_u8(&mut data)?,
        flags: take_u8(&mut data)?,
        version: take_version(&mut data)?,
    };
    check_report(&report)?;
    Ok(ProtoEvent::UpdateReport(report))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(step: UpdateStep, version: &str) -> ProtoEvent {
        ProtoEvent::UpdateOrder(UpdateOrder {
            run: u64::MAX - 1,
            attempt: 3,
            step,
            secs: 10,
            can_lead: true,
            version: version.into(),
        })
    }

    fn report() -> UpdateReport {
        UpdateReport {
            run: 7,
            attempt: 1,
            rev: u32::MAX,
            version: "0.20.0".into(),
            support: 0,
            state: 1,
            percent: 42,
            error: 16,
            flags: UPDATE_FLAG_TRANSFERRING | UPDATE_FLAG_NEEDS_PERMISSION,
        }
    }

    #[test]
    fn orders_and_reports_survive_the_wire() {
        for step in 1..=6 {
            let sent = order(UpdateStep::try_from(step).unwrap(), "0.20.0");
            let bytes = encode_update(&sent).unwrap();
            assert!(bytes.len() <= 128);
            let ProtoEvent::UpdateOrder(got) = decode_update(&bytes).unwrap() else {
                panic!("expected an order");
            };
            let ProtoEvent::UpdateOrder(sent) = sent else {
                unreachable!()
            };
            assert_eq!(got, sent);
        }
        let bytes = encode_update(&ProtoEvent::UpdateReport(report())).unwrap();
        assert!(matches!(
            decode_update(&bytes),
            Ok(ProtoEvent::UpdateReport(got)) if got == report()
        ));
    }

    #[test]
    fn damaged_frames_are_rejected() {
        for event in [
            order(UpdateStep::Prepare, "0.20.0"),
            ProtoEvent::UpdateReport(report()),
        ] {
            let bytes = encode_update(&event).unwrap();
            for len in 0..bytes.len() {
                assert!(decode_update(&bytes[..len]).is_err(), "cut to {len}");
            }
            let mut longer = bytes.clone();
            longer.push(0);
            assert!(decode_update(&longer).is_err());
            let mut newer = bytes;
            newer[1] = 2;
            assert!(decode_update(&newer).is_err());
        }
    }

    #[test]
    fn values_out_of_range_are_rejected() {
        let mut bytes = encode_update(&order(UpdateStep::Install, "1.2.3")).unwrap();
        bytes[11] = 7;
        assert!(decode_update(&bytes).is_err(), "unknown step");
        assert!(encode_update(&order(UpdateStep::Prepare, &"1".repeat(33))).is_err());
        assert!(encode_update(&order(UpdateStep::Prepare, "版本")).is_err());
        for bad in [
            UpdateReport {
                support: 6,
                ..report()
            },
            UpdateReport {
                state: 8,
                ..report()
            },
            UpdateReport {
                percent: 101,
                ..report()
            },
            UpdateReport {
                error: 17,
                ..report()
            },
        ] {
            assert!(encode_update(&ProtoEvent::UpdateReport(bad)).is_err());
        }
    }
}
