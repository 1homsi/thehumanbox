use super::Learning;
use crate::intern::Sym;

pub(crate) trait ActionMask {
    fn action_bit(name: &str) -> Option<usize>;
}
pub(crate) trait Chance {
    fn roll(&mut self) -> f32;
    fn pick(&mut self, n: usize) -> usize;
    fn draw(&mut self, n: u32) -> u32;
}
pub(crate) trait News {
    fn event(&mut self, tick: u64, kind: &str, person: &str, detail: &str);
}
pub(crate) trait Neighbours {
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>);
}
pub(crate) trait Library {
    fn is_knowledge(&self, name: &str) -> bool;
    fn lost(&mut self, name: &str);
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Skill {
    Healing,
    Farming,
    Quarrying,
    Hunting,
    Fishing,
    Woodcutting,
    Building,
    Crafting,
    Foraging,
}
#[derive(Clone, Copy)]
pub(crate) enum SiteKind {
    Hut,
    House,
    Longhouse,
    School,
    Library,
    University,
    Observatory,
    ResearchLab,
    Datacenter,
    NeuralHub,
    AiCore,
    Other,
}
pub(crate) trait Site {
    fn operational(&self) -> bool;
    fn kind(&self) -> SiteKind;
    /// Whether it makes electricity.
    fn makes_power(&self) -> bool;
    fn owner(&self) -> Option<&str>;
    fn position(&self) -> (i32, i32);
}
pub(crate) trait Support {
    fn treasury(&self) -> u64;
    fn education(&self) -> bool;
    fn free_speech(&self) -> bool;
    fn digital_rights(&self) -> bool;
}
pub(crate) trait Learner {
    fn learning(&self) -> &Learning;
    fn learning_mut(&mut self) -> &mut Learning;
    fn alive(&self) -> bool;
    fn age(&self) -> u32;
    fn tribe(&self) -> Sym;
    fn name(&self) -> &str;
    fn curiosity(&self) -> f32;
    /// How much more their people get out of study, against 1 for most.
    fn studious(&self) -> f32;
    fn specialty(&self) -> Option<&str>;
    fn wealth(&self) -> u32;
    fn level(&self, skill: Skill) -> f32;
    fn handy(&self, skill: Skill) -> bool;
    fn skilled(&self, skill: Skill) -> bool;
    fn skill_name(skill: Skill) -> &'static str;
    fn milestone(&mut self, tick: u64, text: String);
}
pub(crate) trait Contact: Learner {
    fn id(&self) -> Sym;
    fn position(&self) -> (f32, f32);
    fn sociability(&self) -> f32;
    fn memory(&self) -> f32;
    fn attitude(&self, tribe: Sym) -> f32;
    fn trust(&self, who: Sym) -> f32;
    fn understanding(&self, teacher: &Self) -> f32;
    fn language(&self) -> Sym;
    fn practise(&mut self, language: Sym, by: f32);
    fn build_trust(&mut self, teacher: Sym, by: f32);
    fn think(&mut self, text: &str, tick: u64);
    fn warm_to(&mut self, tribe: Sym, by: f32);
}
