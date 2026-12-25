/// Ticks of work a hull takes on the slip before the boat is launched. The work is done only while
/// someone of the tribe stands on the quay (the labour), so an empty quay stops the hull.
pub(crate) const HULL_TICKS: u64 = 300;
/// The stages a hull shows on the slip, from a bare keel to a planked hull waiting for a berth.
const SLIP_STAGES: u64 = 3;

/// What a shipyard's slip shows: `None` when it is empty, else the hull's stage, 1 (the keel is
/// laid) to `SLIP_STAGES` (planked, ready to launch). A hull counts as planked once its work is done,
/// so one waiting for a free berth stays on the slip whole.
pub(crate) fn slip_stage(hull_work: Option<u64>) -> Option<u8> {
    let done = HULL_TICKS.saturating_sub(hull_work?.min(HULL_TICKS));
    Some(1 + (done * SLIP_STAGES / HULL_TICKS).min(SLIP_STAGES - 1) as u8)
}
