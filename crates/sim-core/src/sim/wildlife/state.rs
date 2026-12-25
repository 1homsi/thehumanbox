use self::animal::Animal;
use self::animal::AnimalKind;
use crate::hashing::FxHashMap;

/// Animals and what they do to the land: herds, predators, kills and pasture.
#[derive(Default)]
pub struct Wildlife {
    animals: Vec<Animal>,
    /// How wary the game in each patch of land has grown of hunters (see `wary_game`).
    game_wariness: crate::hashing::FxHashMap<(i32, i32), f32>,
    /// Where predators made kills, and what is left of the prey (see `carcasses`).
    carcasses: Vec<self::carcasses::Carcass>,
    next_animal_id: usize,
    /// Wild animals of each censused kind at the last census (not saved: a
    /// reload takes a fresh census before it announces anything).
    animal_census: Vec<u32>,
    /// How cropped the land is where wild animals graze.
    pasture: self::pasture::Pasture,
    /// Kinds with no wild pair left, and since when.
    wild_gone_since: FxHashMap<AnimalKind, u64>,
}

type Snare = ((i32, i32), u64, u64);
#[derive(Clone, Debug, Default)]
pub struct Hunting {
    snare: Option<Snare>,
    tracking_lesson_day: Option<u64>,
}
impl Hunting {
    pub fn snare(&self) -> Option<Snare> {
        self.snare
    }
    pub(crate) fn set_snare(&mut self, snare: Option<Snare>) {
        self.snare = snare;
    }
    pub(crate) fn tracking_lesson_day(&self) -> Option<u64> {
        self.tracking_lesson_day
    }
    pub(crate) fn tracked(&mut self, day: Option<u64>) {
        self.tracking_lesson_day = day;
    }
}
impl Wildlife {
    /// Avoid allocating a replacement pasture while this turn owns the animals.
    pub(crate) fn take_for_turn(&mut self) -> Self {
        std::mem::replace(
            self,
            Self {
                animals: Vec::new(),
                game_wariness: Default::default(),
                carcasses: Vec::new(),
                next_animal_id: 0,
                animal_census: Vec::new(),
                wild_gone_since: Default::default(),
                pasture: pasture::Pasture {
                    cropped: Vec::new(),
                    soil: Vec::new(),
                },
            },
        )
    }

    pub(crate) fn from_saved(
        animals: Vec<Animal>,
        game_wariness: FxHashMap<(i32, i32), f32>,
        carcasses: Vec<carcasses::Carcass>,
        next_animal_id: usize,
        pasture: pasture::Pasture,
        wild_gone_since: FxHashMap<AnimalKind, u64>,
    ) -> Self {
        Self {
            animals,
            game_wariness,
            carcasses,
            next_animal_id,
            pasture,
            wild_gone_since,
            ..Default::default()
        }
    }
    pub fn animals(&self) -> &[Animal] {
        &self.animals
    }
    pub(crate) fn animal_mut(&mut self, i: usize) -> &mut Animal {
        &mut self.animals[i]
    }
    pub fn animals_mut(&mut self) -> &mut [Animal] {
        &mut self.animals
    }
    pub fn release(&mut self, animal: Animal) {
        self.animals.push(animal);
    }
    pub fn clear_animals(&mut self) {
        self.animals.clear();
    }
    pub fn replace_animals(&mut self, animals: Vec<Animal>) {
        self.animals = animals;
    }
    pub fn retain_animals(&mut self, keep: impl FnMut(&Animal) -> bool) {
        self.animals.retain(keep);
    }
    pub fn next_id(&self) -> usize {
        self.next_animal_id
    }
    pub fn allocate_id(&mut self) -> usize {
        let id = self.next_animal_id;
        self.next_animal_id += 1;
        id
    }
    #[cfg(test)]
    pub(crate) fn start_ids_at(&mut self, n: usize) {
        self.next_animal_id = n;
    }
    #[cfg(test)]
    pub(crate) fn truncate_animals(&mut self, n: usize) {
        self.animals.truncate(n);
    }
    pub(crate) fn wariness(&self) -> &FxHashMap<(i32, i32), f32> {
        &self.game_wariness
    }
    #[cfg(test)]
    pub(crate) fn set_wariness(&mut self, patch: (i32, i32), level: f32) {
        self.game_wariness.insert(patch, level);
    }
    #[cfg(test)]
    pub(crate) fn calm_game(&mut self) {
        self.game_wariness.clear();
    }
    pub(crate) fn carcasses(&self) -> &[carcasses::Carcass] {
        &self.carcasses
    }
    pub(crate) fn missing_since(&self) -> &FxHashMap<AnimalKind, u64> {
        &self.wild_gone_since
    }
    pub(crate) fn saved_pasture(&self) -> Vec<(u32, f32, f32)> {
        self.pasture.to_save()
    }
}
