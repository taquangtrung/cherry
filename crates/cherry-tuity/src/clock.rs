//! The one clock tuity and Cherry share: tuity's `Instant`s as Cherry
//! [`Timestamp`]s, measured from shortly before the first moment handed to it.
//! [`EditorView`](crate::EditorView) reads it; an app driving a Cherry
//! `Editor` itself passes [`stamp`]s too, and turns a deadline Cherry gives
//! back into an `Instant` with [`instant`], so every view of an editor sees
//! one timeline for its key timeouts and double clicks.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use cherry_engine::keys::Timestamp;

// ========================================================================
// Constants
// ========================================================================

/// How long before the first moment handed to it the clock starts, so a
/// moment read a little earlier, on another thread or by a test's own clock,
/// still has its place on it.
const HEAD_START: Duration = Duration::from_secs(60 * 60);

/// The moment the clock started, the origin of every timestamp.
static ORIGIN: OnceLock<Instant> = OnceLock::new();

// ========================================================================
// Functions
// ========================================================================

/// `at` as Cherry takes it; a moment before the clock started is its
/// start.
pub fn stamp(at: Instant) -> Timestamp {
    Timestamp::from_duration(at.saturating_duration_since(origin(at)))
}

/// The moment `at`, a timestamp of this clock, falls on: a Cherry
/// deadline as the `Instant` tuity's `Application::about_to_wait` returns.
pub fn instant(at: Timestamp) -> Instant {
    origin(Instant::now()) + at.as_duration()
}

/// The moment the clock started, counted from `first` when it has not.
fn origin(first: Instant) -> Instant {
    *ORIGIN.get_or_init(|| first.checked_sub(HEAD_START).unwrap_or(first))
}

// ========================================================================
// Tests
// ========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_moments_come_back_even_one_before_the_first_stamped() {
        let first = Instant::now();
        assert_eq!(instant(stamp(first)), first);
        let earlier = first - Duration::from_millis(250);
        assert_eq!(instant(stamp(earlier)), earlier);
    }
}
