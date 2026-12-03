use std::cell::Cell;

thread_local! {
    static SPAN: Cell<u64> = const { Cell::new(1) };
}

pub(crate) fn set_span(ticks: u64) {
    SPAN.set(ticks.max(1));
}

pub(crate) const RACING_SPARSE: u64 = 4;

pub(crate) fn sparse(period: u64) -> (u64, u32) {
    if racing() {
        (period * RACING_SPARSE, RACING_SPARSE as u32)
    } else {
        (period, 1)
    }
}

pub(crate) fn racing() -> bool {
    SPAN.get() > 1
}

pub(crate) fn beats(tick: u64, period: u64, phase: u64) -> u64 {
    if period == 0 {
        return u64::from(tick == 0);
    }
    let phase = phase % period;
    let span = SPAN.get();
    if span <= 1 {
        return u64::from(tick % period == phase);
    }
    let upto = tick + period - phase;
    let from = upto.saturating_sub(span);
    upto / period - from / period
}

pub(crate) fn lands(tick: u64, period: u64, phase: u64) -> bool {
    beats(tick, period, phase) > 0
}

pub(crate) fn falls(tick: u64, period: u64) -> bool {
    lands(tick, period, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_passes_keep_their_period_until_the_world_races() {
        set_span(1);
        assert_eq!(sparse(500), (500, 1));
        set_span(256);
        assert_eq!(sparse(500), (500 * RACING_SPARSE, RACING_SPARSE as u32));
        set_span(1);
    }

    #[test]
    fn a_single_tick_span_is_the_plain_remainder_check() {
        set_span(1);
        for tick in 0..500u64 {
            for period in [1u64, 5, 60, 240] {
                assert_eq!(falls(tick, period), tick.is_multiple_of(period));
                assert_eq!(lands(tick, period, 7), tick % period == 7 % period);
            }
        }
        assert!(falls(0, 0));
        assert!(!falls(3, 0));
    }

    #[test]
    fn a_long_span_counts_every_beat_it_covers_exactly_once() {
        for span in [8u64, 32, 64, 100] {
            for (period, phase) in [(5u64, 0u64), (60, 0), (600, 37), (1200, 600), (7, 3)] {
                set_span(1);
                let single: u64 = (1..=6400u64).map(|t| beats(t, period, phase)).sum();
                set_span(span);
                let strided: u64 = (1..=6400 / span).map(|k| beats(k * span, period, phase)).sum();
                assert_eq!(single, strided, "span {span} period {period} phase {phase}");
            }
        }
        set_span(1);
    }
}
