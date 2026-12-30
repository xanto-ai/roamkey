//! Which displays of a Mac count as places for the cursor.
//!
//! Remote-control programs add displays that exist only in software. macOS
//! arranges them next to the real ones, so a cursor that enters from that side
//! lands where nobody in front of the computer can see it.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use core_foundation::base::{CFType, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_graphics::base::CGError;
use core_graphics::display::CGDisplay;

/// The active displays that somebody can look at: all but the virtual ones, or
/// all if there are no others, as on a Mac without a monitor.
///
/// Called for every movement of the cursor, and each question to WindowServer
/// takes about 0.1 ms, so what a display is gets asked only once.
pub fn visible_displays() -> Result<Vec<u32>, CGError> {
    static KNOWN: Mutex<BTreeMap<u32, bool>> = Mutex::new(BTreeMap::new());
    let displays = CGDisplay::active_displays()?;
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    // A number may be used again for another display.
    known.retain(|display, _| displays.contains(display));
    Ok(without_hidden(displays, |display| {
        *known.entry(display).or_insert_with(|| is_virtual(display))
            // With mirroring only one display of the set is active, and it may
            // be the virtual one although a monitor shows the same picture.
            && !CGDisplay::new(display).is_in_mirror_set()
    }))
}

fn without_hidden(displays: Vec<u32>, mut is_hidden: impl FnMut(u32) -> bool) -> Vec<u32> {
    let visible: Vec<_> = displays
        .iter()
        .copied()
        .filter(|&display| !is_hidden(display))
        .collect();
    if visible.is_empty() {
        displays
    } else {
        visible
    }
}

fn is_virtual(display: u32) -> bool {
    let is_virtual = display_info(display).is_some_and(|info| describes_virtual(&info));
    if is_virtual {
        log::info!("display {display} is virtual; the cursor stays on the others");
    }
    is_virtual
}

/// AirPlay displays are virtual as well, but there is a screen at the other end.
fn describes_virtual(info: &CFDictionary<CFString, CFType>) -> bool {
    let is_set = |key: &'static str| {
        info.find(CFString::from_static_string(key))
            .is_some_and(|value| {
                value
                    .downcast::<CFBoolean>()
                    .map(bool::from)
                    .or_else(|| value.downcast::<CFNumber>()?.to_i32().map(|n| n != 0))
                    .unwrap_or(false)
            })
    };
    is_set("kCGDisplayIsVirtualDevice") && !is_set("kCGDisplayIsAirPlay")
}

/// CoreDisplay has no public header, so its function is looked up at run time.
/// Without it every display counts, as before.
fn display_info(display: u32) -> Option<CFDictionary<CFString, CFType>> {
    type CreateInfo = unsafe extern "C" fn(u32) -> CFDictionaryRef;
    static CREATE_INFO: OnceLock<Option<CreateInfo>> = OnceLock::new();
    let create_info = (*CREATE_INFO.get_or_init(|| unsafe {
        let library = libc::dlopen(
            c"/System/Library/Frameworks/CoreDisplay.framework/CoreDisplay".as_ptr(),
            libc::RTLD_LAZY,
        );
        if library.is_null() {
            return None;
        }
        let function = libc::dlsym(library, c"CoreDisplay_DisplayCreateInfoDictionary".as_ptr());
        (!function.is_null())
            .then(|| std::mem::transmute::<*mut libc::c_void, CreateInfo>(function))
    }))?;
    let info = unsafe { create_info(display) };
    (!info.is_null()).then(|| unsafe { CFDictionary::wrap_under_create_rule(info) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(values: &[(&'static str, CFType)]) -> CFDictionary<CFString, CFType> {
        CFDictionary::from_CFType_pairs(
            &values
                .iter()
                .map(|(key, value)| (CFString::from_static_string(key), value.clone()))
                .collect::<Vec<_>>(),
        )
    }

    #[test]
    fn a_virtual_display_next_to_a_monitor_is_left_out() {
        assert_eq!(without_hidden(vec![2, 14], |id| id == 14), [2]);
        assert_eq!(without_hidden(vec![14, 2, 3], |id| id == 14), [2, 3]);
    }

    #[test]
    fn a_mac_without_a_monitor_uses_its_virtual_display() {
        assert_eq!(without_hidden(vec![14], |_| true), [14]);
        assert!(without_hidden(vec![], |_| true).is_empty());
    }

    #[test]
    fn only_virtual_displays_that_nobody_sees_are_told_apart() {
        let (yes, no) = (CFNumber::from(1).as_CFType(), CFNumber::from(0).as_CFType());
        let is_virtual = "kCGDisplayIsVirtualDevice";
        assert!(describes_virtual(&info(&[(is_virtual, yes.clone())])));
        assert!(describes_virtual(&info(&[(
            is_virtual,
            CFBoolean::true_value().as_CFType()
        )])));
        assert!(!describes_virtual(&info(&[(is_virtual, no)])));
        assert!(!describes_virtual(&info(&[])));
        assert!(!describes_virtual(&info(&[
            (is_virtual, yes.clone()),
            ("kCGDisplayIsAirPlay", yes)
        ])));
    }

    /// Prints what this Mac has: run it with a virtual display next to a
    /// monitor and compare.
    #[test]
    #[ignore = "depends on the displays of this Mac"]
    fn print_displays() {
        let active = CGDisplay::active_displays().unwrap();
        for &id in &active {
            let bounds = CGDisplay::new(id).bounds();
            println!(
                "display {id}: x {} width {} info {} virtual {}",
                bounds.origin.x,
                bounds.size.width,
                display_info(id).is_some(),
                is_virtual(id)
            );
        }
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            visible_displays().unwrap();
        }
        println!(
            "active {active:?} visible {:?}; {:?} per call",
            visible_displays().unwrap(),
            start.elapsed() / 1000
        );
    }
}
