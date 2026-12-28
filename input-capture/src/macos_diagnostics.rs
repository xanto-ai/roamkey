//! 临时故障诊断。只接收事件类别和处理结果，不接触键值。
use std::{
    sync::{
        LazyLock,
        atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> u8;
}

pub const TARGET: &str = "key_path";

#[derive(Default)]
pub(crate) struct Counters {
    pub remote: AtomicBool,
    pub tagged: AtomicU64,
    pub local: AtomicU64,
    pub motion: AtomicU64,
    pub down: AtomicU64,
    pub up: AtomicU64,
    pub flags: AtomicU64,
    pub external: AtomicU64,
    pub blocked: AtomicU64,
    pub filtered: AtomicU64,
    pub unmapped: AtomicU64,
    pub delivered: AtomicU64,
    pub closed: AtomicU64,
    pub disabled: AtomicU64,
}

pub(crate) static TAP: LazyLock<Counters> = LazyLock::new(Counters::default);

impl Counters {
    // 回调与采样并行，跨边界的一次回调可能分布在相邻两行。
    fn drain(&self) -> String {
        format!(
            "motion={} down={} up={} flags={} pass_external={} pass_tagged={} local_route={} blocked={} filtered={} unmapped={} channel_ok={} channel_closed={} disabled={}",
            self.motion.swap(0, Relaxed),
            self.down.swap(0, Relaxed),
            self.up.swap(0, Relaxed),
            self.flags.swap(0, Relaxed),
            self.external.swap(0, Relaxed),
            self.tagged.swap(0, Relaxed),
            self.local.swap(0, Relaxed),
            self.blocked.swap(0, Relaxed),
            self.filtered.swap(0, Relaxed),
            self.unmapped.swap(0, Relaxed),
            self.delivered.swap(0, Relaxed),
            self.closed.swap(0, Relaxed),
            self.disabled.swap(0, Relaxed),
        )
    }
}

#[derive(Default)]
pub struct Sampler {
    last: Option<Instant>,
    emitted: Option<Instant>,
    secure: Option<bool>,
    serial: Option<u32>,
    gap: Duration,
}

impl Drop for Sampler {
    fn drop(&mut self) {
        TAP.remote.store(false, Relaxed);
    }
}

impl Sampler {
    pub fn sample(&mut self, now: Instant, serial: Option<u32>) -> Option<String> {
        if self.serial == serial
            && self
                .last
                .is_some_and(|prev| now.duration_since(prev) < Duration::from_millis(95))
        {
            return None;
        }
        // CarbonEventsCore.h 将该查询标为非线程安全。守护进程的本地执行器在主线程。
        let secure =
            unsafe { (libc::pthread_main_np() != 0).then(|| IsSecureEventInputEnabled() != 0) };
        self.observe(now, secure, serial, &TAP)
    }

    fn observe(
        &mut self,
        now: Instant,
        secure: Option<bool>,
        serial: Option<u32>,
        counters: &Counters,
    ) -> Option<String> {
        if let Some(prev) = self.last.replace(now) {
            self.gap = self.gap.max(now.duration_since(prev));
        }
        let elapsed = self
            .emitted
            .map(|t| now.duration_since(t))
            .unwrap_or_default();
        if self.emitted.is_some()
            && self.secure == secure
            && self.serial == serial
            && elapsed < Duration::from_secs(1)
            && self.gap < Duration::from_millis(250)
        {
            return None;
        }
        let before = self.serial;
        self.emitted = Some(now);
        counters.remote.store(serial.is_some(), Relaxed);
        self.serial = serial;
        self.secure = secure;
        let gap = std::mem::take(&mut self.gap);
        let counts = counters.drain();
        if before.is_none() && serial.is_none() {
            return None;
        }
        let utc = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        Some(format!(
            "utc_ms={} span_ms={} max_gap_ms={} previous={before:?} serial={serial:?} secure={secure:?} {counts}",
            utc.as_millis(),
            elapsed.as_millis(),
            gap.as_millis()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_secure_input_and_silent_keyboard_are_visible() {
        let mut sampler = Sampler::default();
        let c = Counters::default();
        let t = Instant::now();
        let mut tick =
            |ms, secure, serial| sampler.observe(t + Duration::from_millis(ms), secure, serial, &c);
        assert!(tick(0, Some(false), None).is_none());
        assert!(
            tick(100, Some(false), Some(957))
                .unwrap()
                .contains("serial=Some(957)")
        );
        c.motion.fetch_add(80, Relaxed);
        assert!(tick(200, Some(false), Some(957)).is_none());
        let line = tick(300, Some(true), Some(957)).unwrap();
        assert!(line.contains("secure=Some(true) motion=80 down=0"));
        assert!(
            tick(400, Some(false), Some(957))
                .unwrap()
                .contains("motion=0")
        );
        assert!(
            tick(850, Some(false), Some(957))
                .unwrap()
                .contains("max_gap_ms=450")
        );
        let end = tick(900, None, None).unwrap();
        assert!(end.contains("previous=Some(957) serial=None secure=None"));
    }

    #[test]
    fn only_aggregate_outcomes_are_exported() {
        let c = Counters::default();
        c.external.fetch_add(1, Relaxed);
        c.blocked.fetch_add(3, Relaxed);
        c.closed.fetch_add(1, Relaxed);
        c.delivered.fetch_add(2, Relaxed);
        assert_eq!(
            c.drain(),
            "motion=0 down=0 up=0 flags=0 pass_external=1 pass_tagged=0 local_route=0 blocked=3 filtered=0 unmapped=0 channel_ok=2 channel_closed=1 disabled=0"
        );
        assert!(c.drain().split_whitespace().all(|s| s.ends_with("=0")));
    }
}
