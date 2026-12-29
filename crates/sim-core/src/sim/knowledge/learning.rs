use super::{discoveries::Discoveries, lessons::Lessons};

#[derive(Clone, Debug, Default)]
pub struct Learning {
    discoveries: Discoveries,
    lessons: Lessons,
    literacy: f32,
    schooling_ticks: u32,
    university_ticks: u32,
    degrees: Vec<String>,
    last_experiment_tick: u64,
}
impl Learning {
    pub fn discoveries(&self) -> &Discoveries {
        &self.discoveries
    }
    pub fn discoveries_mut(&mut self) -> &mut Discoveries {
        &mut self.discoveries
    }
    pub fn lessons(&self) -> &Lessons {
        &self.lessons
    }
    pub(crate) fn lessons_mut(&mut self) -> &mut Lessons {
        &mut self.lessons
    }
    pub fn literacy(&self) -> f32 {
        self.literacy
    }
    pub fn set_literacy(&mut self, value: f32) {
        self.literacy = value;
    }
    pub(crate) fn practise_reading(&mut self, amount: f32, limit: f32) {
        self.literacy = (self.literacy + amount).min(limit);
    }
    pub fn schooling_ticks(&self) -> u32 {
        self.schooling_ticks
    }
    pub(crate) fn attend_school(&mut self, ticks: u32) {
        self.schooling_ticks = self.schooling_ticks.saturating_add(ticks);
    }
    pub(crate) fn university_ticks(&self) -> u32 {
        self.university_ticks
    }
    pub(crate) fn study(&mut self, ticks: u32) {
        self.university_ticks = self.university_ticks.saturating_add(ticks);
    }
    pub(crate) fn graduate(&mut self) {
        self.university_ticks = 0;
    }
    pub(crate) fn restore_education(
        &mut self,
        literacy: f32,
        school: u32,
        university: u32,
        degrees: Vec<String>,
    ) {
        self.literacy = literacy;
        self.schooling_ticks = school;
        self.university_ticks = university;
        self.degrees = degrees;
    }
    pub fn degrees(&self) -> &[String] {
        &self.degrees
    }
    /// What their degrees add to the search for new knowledge: the sciences most, but every study teaches method.
    pub(crate) fn scholarship(&self) -> f32 {
        let of = |d: &String| match d.as_str() {
            "science" | "mathematics" | "astronomy" | "engineering" | "medicine" => 1.0,
            _ => 0.5,
        };
        self.degrees.iter().map(of).sum()
    }
    /// What their degrees make of them as someone to follow: how states, peoples and beliefs work.
    pub(crate) fn statecraft(&self) -> f32 {
        let of = |d: &String| match d.as_str() {
            "law" => 0.4,
            "history" | "philosophy" | "economics" | "theology" | "literature" => 0.2,
            _ => 0.0,
        };
        self.degrees.iter().map(of).sum()
    }
    pub(crate) fn award(&mut self, degree: &str) {
        let d = degree.to_string();
        if !self.degrees.contains(&d) {
            self.degrees.push(d);
        }
    }
    pub(crate) fn last_experiment_tick(&self) -> u64 {
        self.last_experiment_tick
    }
    pub(crate) fn experimented(&mut self, tick: u64) {
        self.last_experiment_tick = tick;
    }
}
