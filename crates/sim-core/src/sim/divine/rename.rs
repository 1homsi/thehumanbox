//! The player names a tribe. A name they chose is theirs: every list, label
//! and headline already reads `lineage_names`, so one write renames the
//! tribe everywhere, and the save carries it.

use super::ports::*;
/// Longest tribe name, in characters.
pub const MAX_TRIBE_NAME: usize = 24;

/// A name fit to show: trimmed, one line, printable, at most 24 characters.
/// None when nothing usable is left.
pub fn clean_tribe_name(raw: &str) -> Option<String> {
    let collapsed: String = raw
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let name: String = collapsed.chars().take(MAX_TRIBE_NAME).collect();
    let name = name.trim().to_string();
    (!name.is_empty()).then_some(name)
}

pub(crate) trait RenameRules: World {
    /// Rename a living tribe. False when the name is unusable, the tribe
    /// has no one alive, or it already carries that name.
    fn rename_tribe(&mut self, lineage: &str, raw: &str) -> bool {
        let Some(name) = clean_tribe_name(raw) else {
            return false;
        };
        if !self
            .people()
            .iter()
            .any(|o| o.alive() && o.lineage_id() == lineage)
        {
            return false;
        }
        let old = self.name_of(lineage);
        if old.as_deref() == Some(name.as_str()) {
            return false;
        }
        self.rename(lineage.to_string(), name.clone());
        let was = old.unwrap_or_else(|| "a tribe".to_string());
        self.event(
            "milestone",
            &name,
            &format!("will be known as {name}, who were the {was}"),
        );
        true
    }
}

#[cfg(test)]
#[path = "rename_tests.rs"]
mod tests;
