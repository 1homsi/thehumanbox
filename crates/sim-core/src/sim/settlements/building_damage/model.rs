use super::*;
pub(crate) use crate::sim::settlements::construction::can_work_on_construction as can_repair;

pub(crate) const DAMAGE_TICK_INTERVAL: u64 = 5;
pub(crate) const REPAIR_TICK_INTERVAL: u64 = 20;
pub(crate) const REPAIR_TICK_OFFSET: u64 = 10;
pub(crate) const REPAIR_REACH: f32 = 18.0;
pub(crate) const RUIN_REOPEN_DAMAGE: f32 = 0.001;
pub(crate) const FIRE_STATION_RANGE: i32 = 14;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DamageCause {
    Fire,
    Flood,
    Storm,
    Battle,
    Age,
    Meteor,
    Lightning,
    Quake,
    Lava,
    Frost,
    Buried,
    Dragonfire,
}

impl DamageCause {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Fire => "fire",
            Self::Flood => "flooding",
            Self::Storm => "a storm",
            Self::Battle => "battle",
            Self::Age => "age and neglect",
            Self::Meteor => "a falling star",
            Self::Lightning => "lightning",
            Self::Quake => "an earthquake",
            Self::Lava => "lava",
            Self::Frost => "the weight of snow",
            Self::Buried => "the rising rock",
            Self::Dragonfire => "dragonfire",
        }
    }

    pub(crate) fn icon(self) -> &'static str {
        match self {
            Self::Fire => "\u{1F525}",
            Self::Flood => "\u{1F30A}",
            Self::Storm => "\u{26C8}\u{FE0F}",
            Self::Battle => "\u{2694}\u{FE0F}",
            Self::Age => "\u{1F3DA}\u{FE0F}",
            Self::Meteor => "\u{2604}\u{FE0F}",
            Self::Lightning => "\u{26A1}",
            Self::Quake => "\u{1F4A5}",
            Self::Lava => "\u{1F30B}",
            Self::Frost => "\u{2744}\u{FE0F}",
            Self::Buried => "\u{1FAA8}",
            Self::Dragonfire => "\u{1F409}",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Exposure {
    pub(crate) amount: f32,
    pub(crate) cause: DamageCause,
}

#[derive(Clone, Copy)]
pub(crate) struct RepairPlan {
    pub(crate) wood: u32,
    pub(crate) stone: u32,
    pub(crate) wealth: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RepairUnit {
    Wood,
    Stone,
    Wealth,
}

pub(crate) fn supports_damage(kind: BuildingKind) -> bool {
    // These two completion effects permanently rewrite terrain. They need an
    // original-terrain record before destruction can be represented honestly.
    !matches!(kind, BuildingKind::Bridge | BuildingKind::Well)
}

pub(crate) fn repair_plan(kind: BuildingKind) -> RepairPlan {
    let construction = kind.construction_cost();
    RepairPlan {
        wood: u32::from(construction.wood).div_ceil(2),
        stone: u32::from(construction.stone).div_ceil(2),
        wealth: construction.wealth.div_ceil(2),
    }
}

impl RepairPlan {
    pub(crate) fn total_units(self) -> u32 {
        self.wood + self.stone + self.wealth
    }

    pub(crate) fn next_unit(self, damage: f32) -> Option<RepairUnit> {
        let total = self.total_units();
        if total == 0 {
            return None;
        }
        // Derive the next bill item from remaining damage rather than
        // accumulating a separate cursor. The epsilon keeps exact unit
        // boundaries stable across f32 subtraction (for example 2/3 * 3).
        let remaining_units = (damage.clamp(0.0, 1.0) * total as f32 - 0.000_1)
            .ceil()
            .clamp(1.0, total as f32) as u32;
        let repaired_units = total.saturating_sub(remaining_units);
        let index = repaired_units.min(total - 1);
        if index < self.wood {
            Some(RepairUnit::Wood)
        } else if index < self.wood + self.stone {
            Some(RepairUnit::Stone)
        } else {
            Some(RepairUnit::Wealth)
        }
    }
}

pub(crate) fn pooled_resource_available(sim: &Simulation, lineage: &str, unit: RepairUnit) -> bool {
    sim.organisms
        .iter()
        .filter(|org| org.alive && org.lineage_id == lineage)
        .any(|org| match unit {
            RepairUnit::Wood => org.inv_wood > 0,
            RepairUnit::Stone => org.inv_stone > 0,
            RepairUnit::Wealth => org.wealth > 0,
        })
}

pub(crate) fn consume_pooled_resource(sim: &mut Simulation, lineage: &str, unit: RepairUnit) {
    let org = sim
        .organisms
        .iter_mut()
        .filter(|org| org.alive && org.lineage_id == lineage)
        .find(|org| match unit {
            RepairUnit::Wood => org.inv_wood > 0,
            RepairUnit::Stone => org.inv_stone > 0,
            RepairUnit::Wealth => org.wealth > 0,
        })
        .expect("resource availability checked before repair payment");
    match unit {
        RepairUnit::Wood => org.inv_wood -= 1,
        RepairUnit::Stone => org.inv_stone -= 1,
        RepairUnit::Wealth => org.wealth -= 1,
    }
}
