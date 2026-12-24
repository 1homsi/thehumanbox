use crate::sim::culture::language_tech::BookTopic;
use crate::sim::culture::works::{ArtKind, Artwork};
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use rand::RngExt;

pub(crate) fn tick_artwork(sim: &mut Simulation) {
    let era_map = sim.tribes.lineage_eras.clone();
    let mut new_artworks: Vec<Artwork> = Vec::new();
    for o in &sim.organisms {
        if !o.alive {
            continue;
        }
        if o.age_stage() == AgeStage::Infant || o.age_stage() == AgeStage::Child {
            continue;
        }
        if o.traits.curiosity < 0.6 {
            continue;
        }
        if sim.rng.random::<f32>() > 0.04 {
            continue;
        }
        let era = era_map.get(o.lineage_id.as_str()).copied().unwrap_or(Era::Stone);
        let kind = pick_art_kind(era);
        let id = sim.culture.next_artwork_id;
        sim.culture.next_artwork_id += 1;
        let title = format!("Untitled {} no.{}", kind.name(), id);
        new_artworks.push(Artwork {
            id,
            kind,
            creator_id: o.id.to_string(),
            creator_name: o.name.clone(),
            location: [o.x as i32, o.y as i32],
            tick: sim.tick_count,
            title,
        });
    }
    for a in &new_artworks {
        push_event(
            &mut sim.events,
            sim.tick_count,
            "artwork_created",
            &a.creator_name,
            &format!("created {} '{}'", a.kind.name(), a.title),
        );
    }
    sim.culture.artworks.extend(new_artworks);
    while sim.culture.artworks.len() > 200 {
        sim.culture.artworks.remove(0);
    }
}

pub(crate) fn pick_art_kind(era: Era) -> ArtKind {
    if era >= Era::Information {
        ArtKind::Digital
    } else if era >= Era::Modern {
        ArtKind::Film
    } else if era >= Era::Industrial {
        ArtKind::Photograph
    } else if era >= Era::Renaissance {
        ArtKind::Painting
    } else if era >= Era::Classical {
        ArtKind::Fresco
    } else if era >= Era::Bronze {
        ArtKind::Sculpture
    } else {
        ArtKind::CavePainting
    }
}

pub(crate) fn tick_books(sim: &mut Simulation) {
    let mut authors: Vec<usize> = Vec::new();
    for (i, o) in sim.organisms.iter().enumerate() {
        if !o.alive || o.literacy < 0.4 {
            continue;
        }
        if o.age_stage() != AgeStage::Adult && o.age_stage() != AgeStage::Elder {
            continue;
        }
        if sim.rng.random::<f32>() <= 0.05 {
            authors.push(i);
        }
    }
    sim.write_books(&authors);
}

pub(crate) fn pick_topic(era: Era, seed: u64) -> BookTopic {
    let mut opts = vec![BookTopic::History, BookTopic::Religion, BookTopic::Poetry];
    if era >= Era::Classical {
        opts.extend([
            BookTopic::Philosophy,
            BookTopic::Medicine,
            BookTopic::Mathematics,
            BookTopic::Geography,
        ]);
    }
    if era >= Era::Renaissance {
        opts.extend([
            BookTopic::Science,
            BookTopic::Astronomy,
            BookTopic::Engineering,
            BookTopic::Law,
        ]);
    }
    if era >= Era::Industrial {
        opts.extend([
            BookTopic::Fiction,
            BookTopic::Biography,
            BookTopic::Economics,
            BookTopic::Drama,
        ]);
    }
    opts[(seed % opts.len() as u64) as usize]
}
