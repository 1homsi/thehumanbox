use super::vocabulary::Vocabulary;
use crate::intern::Sym;
use std::collections::BTreeMap;

#[derive(Clone)]
pub struct Heritage {
    piety: f32,
    religion_id: Option<String>,
    vocabulary: Vocabulary,
    /// Newcomers also track their fluency in the local language until they speak it.
    tongues: BTreeMap<Sym, f32>,
    /// Preserve a deceased parent's words for the child's family history even in a slim save.
    remember_speech: bool,
}
impl Default for Heritage {
    fn default() -> Self {
        Self {
            piety: 0.0,
            religion_id: None,
            vocabulary: Vocabulary::from_hashmap(&Default::default()),
            tongues: Default::default(),
            remember_speech: false,
        }
    }
}
impl Heritage {
    pub fn piety(&self) -> f32 {
        self.piety
    }
    pub fn faith(&self) -> Option<&str> {
        self.religion_id.as_deref()
    }
    pub fn follow(&mut self, faith: Option<String>) {
        self.religion_id = faith;
    }
    pub fn devotion(&mut self, level: f32) {
        self.piety = level;
    }
    pub fn vocabulary(&self) -> &Vocabulary {
        &self.vocabulary
    }
    pub fn speech(&mut self) -> &mut Vocabulary {
        &mut self.vocabulary
    }
    pub fn adopt_words(&mut self, words: Vocabulary) {
        self.vocabulary = words;
    }
    pub fn tongues(&self) -> &BTreeMap<Sym, f32> {
        &self.tongues
    }
    #[cfg(test)]
    pub(crate) fn learn_tongue(&mut self, language: Sym, level: f32) {
        self.tongues.insert(language, level);
    }
    pub(super) fn languages(&mut self) -> &mut BTreeMap<Sym, f32> {
        &mut self.tongues
    }
    pub(crate) fn remember_speech(&self) -> bool {
        self.remember_speech
    }
    pub(crate) fn preserve_speech(&mut self) {
        self.remember_speech = true;
    }
    pub(crate) fn restore_speech(&mut self, tongues: BTreeMap<Sym, f32>, remember: bool) {
        self.tongues = tongues;
        self.remember_speech = remember;
    }
}
