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

/// Ticks this call covers: 1 in normal play, the stride while racing.
pub(crate) fn span() -> u64 {
    SPAN.get()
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

/// The ticks inside this call that land on `phase`, oldest first.
pub(crate) fn ticks(tick: u64, period: u64, phase: u64) -> impl Iterator<Item = u64> {
    let last = (tick + period).saturating_sub(phase % period.max(1)) / period.max(1);
    (0..beats(tick, period, phase))
        .rev()
        .map(move |back| (last - 1 - back) * period + phase % period.max(1))
}

const RACING_TURN_TICKS: u64 = 512;

/// Ticks between two full turns of the same person.
pub(crate) fn turn_ticks(span: u64) -> u64 {
    if span > 1 {
        span * (RACING_TURN_TICKS / span).max(1)
    } else {
        1
    }
}

/// `lands` for something asked on a person's full turn: any tick since their last one counts.
pub(crate) fn lands_in_turn(tick: u64, period: u64, phase: u64) -> bool {
    (tick + period - phase % period) % period < turn_ticks(span())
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
    fn beat_ticks_are_the_ones_a_single_tick_walk_lands_on() {
        for span in [1u64, 8, 256, 1000] {
            for (period, phase) in [(1u64, 0u64), (5, 0), (240, 59), (600, 150), (1200, 1000)] {
                let mut raced = Vec::new();
                for start in [0u64, 37] {
                    raced.clear();
                    set_span(span);
                    for k in 1..=(12_000 / span) {
                        raced.extend(ticks(start + k * span, period, phase));
                    }
                    set_span(1);
                    let end = start + 12_000 / span * span;
                    let walked: Vec<u64> = (start + 1..=end)
                        .filter(|t| t % period == phase % period)
                        .collect();
                    assert_eq!(
                        raced, walked,
                        "span {span} period {period} phase {phase} from {start}"
                    );
                }
            }
        }
        assert_eq!(ticks(0, 600, 0).collect::<Vec<_>>(), [0]);
        assert_eq!(ticks(10, 600, 20).count(), 0);
    }

    #[test]
    fn a_turn_sees_every_tick_since_the_last_one() {
        set_span(1);
        for tick in 0..300u64 {
            assert_eq!(lands_in_turn(tick, 40, 7), tick % 40 == 7);
        }
        set_span(256);
        assert_eq!(turn_ticks(256), 512);
        let seen = |phase| {
            (1..=1200u64)
                .filter(|k| lands_in_turn(k * 512, 900, phase))
                .count()
        };
        let counts: Vec<usize> = (0..900).step_by(31).map(seen).collect();
        set_span(1);
        assert!(counts.iter().all(|n| (670..=695).contains(n)), "{counts:?}");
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
