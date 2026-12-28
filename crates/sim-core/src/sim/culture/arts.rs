use super::language_tech::BookTopic;
use super::library::Library;
use super::ports::*;
use super::works::{ArtKind, Artwork};
use rand::RngExt;

/// How long finishing a work gladdens its maker, in ticks.
const MAKER_JOY: u32 = 240;
/// The comfort seeing a new work gives, and from how many tiles away.
const ADMIRED: f32 = 0.06;
const SEEN_FROM: f32 = 6.0;

pub(crate) fn tick_artwork(sim: &mut impl World) {
    let mut new_artworks: Vec<Artwork> = Vec::new();
    for i in 0..sim.guests().len() {
        let o = &sim.guests()[i];
        if !o.alive() {
            continue;
        }
        if o.age_stage() == AgeStage::Infant || o.age_stage() == AgeStage::Child {
            continue;
        }
        if o.curiosity() < 0.6 {
            continue;
        }
        if sim.draws().random::<f32>() > 0.04 {
            continue;
        }
        let o = &sim.guests()[i];
        let era = sim.known_era(o.lineage_id().as_str()).unwrap_or(Era::Stone);
        let kind = pick_art_kind(era);
        let id = sim.culture().next_artwork_id;
        sim.culture_mut().next_artwork_id += 1;
        let o = &sim.guests()[i];
        let title = format!("Untitled {} no.{}", kind.name(), id);
        new_artworks.push(Artwork {
            id,
            kind,
            creator_id: o.id().to_string(),
            creator_name: o.name().to_string(),
            location: [o.x() as i32, o.y() as i32],
            tick: sim.now(),
            title,
        });
    }
    for a in &new_artworks {
        sim.event(
            sim.now(),
            "artwork_created",
            Who::Named(&a.creator_name),
            &format!("created {} '{}'", a.kind.name(), a.title),
        );
    }
    for a in &new_artworks {
        admire(sim, a);
    }
    sim.culture_mut().artworks.extend(new_artworks);
    while sim.culture().artworks.len() > 200 {
        sim.culture_mut().artworks.remove(0);
    }
}

/// The maker is glad of a finished work, and whoever is near enough to see it is warmed by it.
fn admire(sim: &mut impl World, work: &Artwork) {
    let [x, y] = work.location;
    for o in sim.guests_mut().iter_mut().filter(|o| o.alive()) {
        if o.id() == work.creator_id.as_str() {
            o.set_joy_ticks((o.joy_ticks() + MAKER_JOY).min(1_200));
        } else if (o.x() - x as f32).abs().max((o.y() - y as f32).abs()) <= SEEN_FROM {
            o.set_comfort((o.comfort() + ADMIRED).min(1.0));
        }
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

pub(crate) fn tick_books(sim: &mut impl World) {
    let mut authors: Vec<usize> = Vec::new();
    for i in 0..sim.guests().len() {
        let o = &sim.guests()[i];
        if !o.alive() || o.literacy() < 0.4 {
            continue;
        }
        if o.age_stage() != AgeStage::Adult && o.age_stage() != AgeStage::Elder {
            continue;
        }
        if sim.draws().random::<f32>() <= 0.05 {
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
