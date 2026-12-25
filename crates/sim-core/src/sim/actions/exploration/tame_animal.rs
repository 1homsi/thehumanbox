use super::super::ctx::ActionCtx;
use crate::organism::animal::{pick_dog_name, AnimalKind};

pub fn apply(ctx: &mut ActionCtx) -> f32 {
    let owner = ctx.org();
    if owner.belongings.food() < 2
        || owner.energy < 0.55
        || owner.fear_level > 0.4
        || owner.travel.mounted_vehicle().is_some()
    {
        return 0.;
    }
    let id = owner.id;
    let closest = ctx
        .sim
        .wildlife
        .animals()
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            a.alive
                && !a.away
                && !a.sleeping
                && a.keeper.is_none()
                && matches!(a.kind, AnimalKind::Cat | AnimalKind::Dog)
                && a.bonded_org.as_deref().is_none_or(|who| who == id.as_str())
                && a.is_hungry()
        })
        .map(|(i, a)| (i, (a.x - owner.x).abs() + (a.y - owner.y).abs()))
        .filter(|(_, d)| *d <= 1.5)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let Some((i, _)) = closest else {
        return 0.;
    };
    let pet = &mut ctx.sim.wildlife.animals_mut()[i];
    let adopted = pet.bonded_org.is_none();
    pet.energy = (pet.energy + 0.5).min(1.);
    let name = pet
        .name
        .get_or_insert_with(|| pick_dog_name(&mut ctx.sim.rng))
        .clone();
    pet.bonded_org = Some(id.to_string());
    let owner = ctx.org_mut();
    owner.belongings.take_food(1);
    owner.loneliness = (owner.loneliness - 0.05).max(0.);
    if adopted {
        ctx.event("life", &format!("shared food and took in {name}"));
        ctx.discover("animal-taming", "won an animal's trust");
        ctx.think("making a new friend");
        0.02
    } else {
        ctx.think("feeding a companion");
        0.004
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::animal::Animal;
    use crate::sim::{simulation::Simulation, spatial::SpatialIndex};

    #[test]
    fn feeding_a_stray_forms_a_bond_and_protects_the_last_meal() {
        let mut sim = Simulation::new(81);
        let o = &mut sim.organisms[0];
        o.x = 100.;
        o.y = 100.;
        o.energy = 0.9;
        o.fear_level = 0.;
        o.belongings.set_food(1);
        let id = o.id.to_string();
        let mut dog = Animal::new(1, 100., 100., AnimalKind::Dog);
        dog.energy = 0.1;
        dog.bonded_org = Some("neighbor".into());
        let mut cat = Animal::new(2, 101., 100., AnimalKind::Cat);
        cat.energy = 0.1;
        sim.wildlife.replace_animals(vec![dog, cat]);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        assert_eq!(apply(&mut ctx), 0.);
        assert!(ctx.sim.wildlife.animals()[1].bonded_org.is_none());
        ctx.org_mut().belongings.set_food(3);
        assert_eq!(apply(&mut ctx), 0.02);
        assert_eq!(ctx.sim.wildlife.animals()[0].energy, 0.1);
        assert_eq!(ctx.sim.wildlife.animals()[1].bonded_org.as_ref(), Some(&id));
        let name = ctx.sim.wildlife.animals()[1].name.clone().unwrap();
        assert_eq!(apply(&mut ctx), 0.);
        ctx.sim.wildlife.animals_mut()[1].energy = 0.1;
        assert_eq!(apply(&mut ctx), 0.004);
        assert_eq!(ctx.sim.wildlife.animals()[1].name.as_ref(), Some(&name));
        assert_eq!(ctx.org().belongings.food(), 1);
        assert!(ctx.org().knowledge.discoveries().contains("animal-taming"));
    }
}
