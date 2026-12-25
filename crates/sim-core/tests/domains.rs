//! Each domain keeps its own state (`sim.war`, `sim.economy`, ...) and names nothing outside its folder.
//! What it needs is a trait in its `ports.rs`, and `sim/adapters` answers it. Code outside a domain changes
//! its state through its methods. This fails when either rule is broken.

use std::path::{Path, PathBuf};

/// Domains that reach others only through ports.
const ON_PORTS: &[&str] = &[
    "economy",
    "health",
    "knowledge",
    "wildlife",
    "farming",
    "nature",
    "divine",
    "war",
    "culture",
    "settlements",
    "tribes",
    "people",
    "transport",
];

const KERNEL: &[&str] = &[
    "crate::hashing",
    "crate::intern::Sym",
    "crate::math",
    "crate::text",
    "crate::world::tiles::Tile",
    "crate::sim::beat",
    "crate::sim::calendar",
    "crate::sim::cosmos",
    "crate::sim::config",
    "crate::sim::par",
];

/// Direct changes allowed from outside each domain.
const FROM_OUTSIDE: &[(&str, usize)] = &[
    ("culture", 0),
    ("divine", 0),
    ("economy", 0),
    ("farming", 0),
    ("health", 0),
    ("nature", 0),
    ("pace", 6),
    ("people", 0),
    ("settlements", 0),
    ("transport", 0),
    ("tribes", 0),
    ("war", 0),
    ("wildlife", 0),
    ("wire", 10),
];

/// What follows a path to some state when that state is being changed.
const CHANGES: &[&str] = &[
    "push",
    "push_back",
    "push_front",
    "pop",
    "pop_front",
    "pop_back",
    "insert",
    "remove",
    "swap_remove",
    "entry",
    "retain",
    "clear",
    "extend",
    "drain",
    "truncate",
    "append",
    "get_mut",
    "iter_mut",
    "values_mut",
    "last_mut",
    "first_mut",
    "get_or_insert_with",
    "take",
    "replace",
    "sort",
    "sort_by",
    "sort_by_key",
    "sort_unstable",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// Whether the text after `sim.<domain>` goes on to change what it names.
fn changes(after: &str) -> bool {
    let mut rest = after;
    loop {
        rest = rest.trim_start();
        if let Some(inner) = rest.strip_prefix('[') {
            let mut depth = 1;
            let Some(end) = inner.char_indices().find_map(|(i, c)| {
                depth += i32::from(c == '[') - i32::from(c == ']');
                (depth == 0).then_some(i)
            }) else {
                return false;
            };
            rest = &inner[end + 1..];
        } else if let Some(inner) = rest.strip_prefix('.') {
            let inner = inner.trim_start();
            let len = inner
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(inner.len());
            if inner[len..].starts_with('(') {
                return CHANGES.contains(&&inner[..len]);
            }
            rest = &inner[len..];
        } else {
            let assigned = rest.starts_with('=') && !rest.starts_with("==") && !rest.starts_with("=>");
            let adjusted = ["+=", "-=", "*=", "/=", "|=", "&=", "^="]
                .iter()
                .any(|op| rest.starts_with(op));
            return assigned || adjusted;
        }
    }
}

fn count(text: &str, domain: &str) -> usize {
    let mut found = 0;
    for owner in ["self", "sim"] {
        let path = format!("{owner}.{domain}.");
        for (at, _) in text.match_indices(&path) {
            let before = &text[..at];
            if before.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.') {
                continue;
            }
            found += usize::from(before.ends_with("&mut ") || changes(&text[at + path.len() - 1..]));
        }
    }
    found
}

#[test]
fn domains_are_not_changed_from_outside_more_than_before() {
    let sim = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/sim");
    let mut files = Vec::new();
    sources(&sim, &mut files);
    let texts: Vec<(String, String)> = files
        .iter()
        .map(|path| {
            let name = path
                .strip_prefix(&sim)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let text = std::fs::read_to_string(path).unwrap();
            let end = text.find("#[cfg(test)]\nmod tests {").unwrap_or(text.len());
            (name, text[..end].to_string())
        })
        .filter(|(name, _)| !name.contains("test"))
        .collect();
    let now: Vec<(&str, usize)> = FROM_OUTSIDE
        .iter()
        .map(|&(domain, _)| {
            let outside = texts
                .iter()
                .filter(|(name, _)| !name.starts_with(&format!("{domain}/")));
            (domain, outside.map(|(_, text)| count(text, domain)).sum())
        })
        .collect();
    for (&(domain, allowed), &(_, found)) in FROM_OUTSIDE.iter().zip(&now) {
        assert!(
            found <= allowed,
            "code outside sim/{domain} changes its state in {found} places, {allowed} allowed: {now:?}"
        );
    }
}

#[test]
fn a_domain_on_ports_names_nothing_outside_itself() {
    let sim = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/sim");
    for domain in ON_PORTS {
        let own = format!("crate::sim::{domain}");
        let mut allowed = KERNEL.to_vec();
        allowed.push(&own);
        if *domain == "people" {
            // The person is this domain's own model.
            allowed.push("crate::organism");
        }
        let mut files = Vec::new();
        sources(&sim.join(domain), &mut files);
        assert!(!files.is_empty(), "no sim/{domain}");
        for path in files {
            if path.file_name().unwrap().to_string_lossy().contains("test") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for (n, line) in text.lines().enumerate() {
                let code = line.split("//").next().unwrap();
                assert!(
                    code.match_indices("crate::")
                        .all(|(at, _)| allowed
                            .iter()
                            .any(|path| code[at..].strip_prefix(path).is_some_and(
                                |rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
                            )))
                        && !code.contains("super::super"),
                    "{}:{} reaches outside sim/{domain}: {line}",
                    path.display(),
                    n + 1
                );
            }
        }
    }
}

#[test]
fn a_change_is_told_from_a_look() {
    assert_eq!(count("sim.war.battles.push(b);", "war"), 1);
    assert_eq!(
        count("self.war.next_battle_id += 1; f(&mut sim.war.treaties)", "war"),
        2
    );
    assert_eq!(count("sim.war.battles[i[0]].side = 2;", "war"), 1);
    assert_eq!(
        count("if sim.war.next_battle_id == 1 { sim.war.battles.len() }", "war"),
        0
    );
}
