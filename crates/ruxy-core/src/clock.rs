//! Zeitquelle. Der einzige Weg, in Aktionen an die Uhr zu kommen (FR-ENG-004).

use std::time::{SystemTime, UNIX_EPOCH};

/// Liefert die aktuelle Zeit als Unix-Millisekunden in UTC (ADR-011).
pub trait Clock: Send + Sync {
    /// Aktuelle Zeit in Millisekunden seit 1970-01-01T00:00:00Z.
    fn now_unix_ms(&self) -> i64;
}

/// Echte Systemuhr.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_unix_ms(&self) -> i64 {
        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default();
        i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
    }
}

/// Feste Uhr für deterministische Tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixedClock(pub i64);

impl Clock for FixedClock {
    fn now_unix_ms(&self) -> i64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_clock_is_fixed() {
        let clock = FixedClock(1_700_000_000_000);
        assert_eq!(clock.now_unix_ms(), clock.now_unix_ms());
    }

    #[test]
    fn system_clock_is_after_2020() {
        assert!(SystemClock.now_unix_ms() > 1_577_836_800_000);
    }
}
