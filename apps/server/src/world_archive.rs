use std::collections::HashMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::sim::simulation::Simulation;
use crate::transport::{encode_frame, now_ms};

const WORLDS_DIR: &str = "worlds";

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct WorldMeta {
    pub hash: String,
    pub started_at_ms: u64,
    pub ended_at_ms: u64,
    pub final_tick: u64,
    pub final_population: usize,
    pub peak_population: u64,
    pub top_era: String,
    pub lineage_count: usize,
    pub top_lineage: Option<String>,
    pub top_lineage_pop: usize,
}

pub fn worlds_dir() -> PathBuf {
    PathBuf::from(WORLDS_DIR)
}

pub fn ensure_worlds_dir() {
    let p = worlds_dir();
    if !p.exists() {
        if let Err(e) = std::fs::create_dir_all(&p) {
            tracing::warn!(target: "archive", "could not create worlds/: {}", e);
        }
    }
}

pub fn current_year_month_utc() -> (i32, u32) {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    ymd_from_unix(secs)
}

fn ymd_from_unix(secs: i64) -> (i32, u32) {
    let days = secs.div_euclid(86400);
    let mut year: i32 = 1970;
    let mut remaining = days;
    loop {
        let yd = year_days(year) as i64;
        if remaining < yd {
            break;
        }
        remaining -= yd;
        year += 1;
    }
    let mut month: u32 = 1;
    loop {
        let md = month_days(year, month) as i64;
        if remaining < md {
            break;
        }
        remaining -= md;
        month += 1;
    }
    (year, month)
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}
fn year_days(y: i32) -> u32 {
    if is_leap(y) {
        366
    } else {
        365
    }
}
fn month_days(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

fn short_hash(input: &str) -> String {
    let mut h: u128 = 0xcbf29ce484222325;
    for b in input.bytes() {
        h ^= b as u128;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:012x}", (h & 0xffff_ffff_ffff) as u64)
}

pub fn list_archived_worlds() -> Vec<WorldMeta> {
    let dir = worlds_dir();
    let mut out: Vec<WorldMeta> = Vec::new();
    let entries = match std::fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return out,
    };
    let live = crate::world_store::live_world_hash();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.starts_with('_') || name.starts_with('.') {
                continue;
            }
            if live.as_deref() == Some(name) {
                continue;
            }
            let meta_path = path.join("meta.json");
            if let Ok(bytes) = std::fs::read(&meta_path) {
                if let Ok(meta) = serde_json::from_slice::<WorldMeta>(&bytes) {
                    out.push(meta);
                }
            }
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) == Some("json")
            && path
                .file_name()
                .and_then(|s| s.to_str())
                .map(|n| n.ends_with(".meta.json"))
                .unwrap_or(false)
        {
            if let Ok(bytes) = std::fs::read(&path) {
                if let Ok(meta) = serde_json::from_slice::<WorldMeta>(&bytes) {
                    out.push(meta);
                }
            }
        }
    }
    out.sort_by_key(|w| std::cmp::Reverse(w.ended_at_ms));
    out
}

pub fn read_world_meta(hash: &str) -> Option<WorldMeta> {
    let folder_path = worlds_dir().join(hash).join("meta.json");
    if let Ok(bytes) = std::fs::read(&folder_path) {
        if let Ok(meta) = serde_json::from_slice(&bytes) {
            return Some(meta);
        }
    }
    let flat_path = worlds_dir().join(format!("{}.meta.json", hash));
    let bytes = std::fs::read(&flat_path).ok()?;
    serde_json::from_slice(&bytes).ok()
}

pub fn read_world_snapshot(hash: &str) -> Option<Vec<u8>> {
    let folder_path = worlds_dir().join(hash).join("snapshot");
    if let Ok(b) = std::fs::read(&folder_path) {
        return Some(b);
    }
    let flat_path = worlds_dir().join(format!("{}.snap", hash));
    std::fs::read(&flat_path).ok()
}

fn compute_summary(
    sim: &mut Simulation,
    _peak_pop: u64,
) -> (String, usize, String, Option<String>, usize, u64) {
    let final_tick = sim.tick_count;
    let final_pop: usize = sim.organisms.iter().filter(|o| o.alive).count();
    let top_era = sim.current_era.clone();
    let mut lineage_counts: HashMap<String, usize> = HashMap::new();
    for o in sim.organisms.iter().filter(|o| o.alive) {
        *lineage_counts.entry(o.lineage_id.to_string()).or_insert(0) += 1;
    }
    let lineage_count = lineage_counts.len();
    let (top_lid, top_pop) = lineage_counts
        .iter()
        .max_by_key(|(_, c)| *c)
        .map(|(k, v)| (Some(k.clone()), *v))
        .unwrap_or((None, 0));
    let top_lineage_name = top_lid.and_then(|id| sim.tribes.lineage_names.get(&id).cloned());
    (
        top_era,
        lineage_count,
        format!("{}", final_pop),
        top_lineage_name,
        top_pop,
        final_tick,
    )
}

pub async fn archive_and_reset(
    shared_sim: Arc<Mutex<Simulation>>,
    process_started_at_ms: u64,
    peak_pop: u64,
    save_path: &str,
    population_limit: Option<usize>,
    save_gate: crate::SaveGate,
    world_store: &crate::SharedWorldStore,
) -> Option<String> {
    ensure_worlds_dir();
    let _save_guard = save_gate.lock().await;
    let ended_at_ms = now_ms();
    let new_seed: u64 = {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        t.as_nanos() as u64 ^ (t.subsec_nanos() as u64).wrapping_mul(0x9e3779b97f4a7c15)
    };

    // Keep the simulation locked from the archive boundary through artifact
    // creation and replacement. Otherwise ticks and accepted player commands
    // can land after the snapshot and then be silently discarded by the reset.
    // Any artifact/marker failure returns before `sim` is replaced, preserving
    // the old live world in memory and on disk.
    let mut sim = shared_sim.lock().await;
    let final_tick = sim.tick_count;
    if final_tick < 600 {
        tracing::warn!(target: "archive",
            "skipping archive: world only ran {} ticks since boot - not worth saving",
            final_tick);
        return None;
    }
    let tick_ms_total: u64 = final_tick.saturating_mul(100);
    let derived_start = ended_at_ms.saturating_sub(tick_ms_total);
    let started_at_ms = if derived_start > 0 && derived_start < process_started_at_ms {
        derived_start
    } else {
        process_started_at_ms
    };
    let payload = sim.state_frame();
    let Some(snapshot_bytes) = encode_frame(payload, 0, ended_at_ms, "full") else {
        tracing::error!(target: "archive", "failed to encode the world snapshot; keeping the live world");
        return None;
    };
    let hash = archive_hash(
        crate::world_store::live_world_hash(),
        &format!("{}|{}|{}", started_at_ms, ended_at_ms, final_tick),
    );
    let (top_era, lineage_count, _, top_lineage, top_pop, _) = compute_summary(&mut sim, peak_pop);
    let final_pop: usize = sim.organisms.iter().filter(|o| o.alive).count();
    let meta = WorldMeta {
        hash: hash.clone(),
        started_at_ms,
        ended_at_ms,
        final_tick,
        final_population: final_pop,
        peak_population: peak_pop,
        top_era,
        lineage_count,
        top_lineage,
        top_lineage_pop: top_pop,
    };
    let save_state = sim.to_save_state();

    let world_folder = crate::world_store::world_dir(&hash);
    let archive_save_path = world_folder.join("world.save");
    let meta_bytes = match serde_json::to_vec_pretty(&meta) {
        Ok(b) => b,
        Err(e) => {
            tracing::error!(target: "archive", "meta encode: {}", e);
            return None;
        }
    };
    let written = tokio::task::spawn_blocking({
        let world_folder = world_folder.clone();
        let archive_save_path = archive_save_path.clone();
        move || {
            write_archive(
                &world_folder,
                &archive_save_path,
                &save_state,
                &snapshot_bytes,
                &meta_bytes,
            )
        }
    })
    .await;
    match written {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            tracing::error!(target: "archive", "failed to write the archive in {}: {}", world_folder.display(), e);
            return None;
        }
        Err(e) => {
            tracing::error!(target: "archive", "archive writer task failed: {}", e);
            return None;
        }
    }

    let mut next = Simulation::new(new_seed);
    if let Some(limit) = population_limit {
        next.set_population_limit(limit);
    }

    let new_hash = crate::world_store::mint_world_hash(new_seed, crate::transport::now_ms());
    if let Err(e) = crate::world_store::ensure_world_dir(&new_hash) {
        tracing::error!(target: "archive", "failed to create next live world folder: {}", e);
        return None;
    }
    if let Err(e) = crate::world_store::set_live_world_hash(&new_hash) {
        tracing::error!(target: "archive", "failed to write _live marker: {}", e);
        let _ = std::fs::remove_dir(crate::world_store::world_dir(&new_hash));
        return None;
    }
    *sim = next;

    // Dead-organism memories of the new world belong in its own folder, not the old live one. Swapped
    // under the sim lock, with the sim, so the tick loop never pairs a world with the other one's store.
    world_store.replace(match crate::world_store::WorldStore::open(&new_hash) {
        Ok(store) => Some(store),
        Err(e) => {
            tracing::warn!(target: "archive",
                "could not open worlds/{}/world.sqlite: {} - dead-org memory archive disabled", new_hash, e);
            None
        }
    });
    drop(sim);

    if Path::new(save_path) != archive_save_path {
        let _ = std::fs::remove_file(save_path);
    }
    tracing::warn!(target: "archive",
        "rolled live world -> {} (previous {} archived)", new_hash, hash);

    tracing::warn!(target: "archive",
        "archived world {} (ended tick={}, pop={}, era={}) and reset",
        hash, meta.final_tick, meta.final_population, meta.top_era);
    Some(hash)
}

fn archive_hash(live_hash: Option<String>, fallback_input: &str) -> String {
    live_hash
        .filter(|h| !h.starts_with('_'))
        .unwrap_or_else(|| short_hash(fallback_input))
}

fn write_archive(
    world_folder: &Path,
    save_path: &Path,
    save_state: &crate::sim::persistence::SaveState,
    snapshot: &[u8],
    meta: &[u8],
) -> std::io::Result<()> {
    std::fs::create_dir_all(world_folder)?;
    let snap_path = world_folder.join("snapshot");
    let meta_path = world_folder.join("meta.json");
    crate::sim::persistence::write_save_to_disk(save_state, &save_path.to_string_lossy())?;
    let rest = write_file_atomic(&snap_path, snapshot).and_then(|()| write_file_atomic(&meta_path, meta));
    if rest.is_err() {
        let _ = std::fs::remove_file(&snap_path);
        let _ = std::fs::remove_file(&meta_path);
    }
    rest
}

fn write_file_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A reset moves the live world to a new folder; the dead-organism memory store has to move with it,
    /// or the new world's memories are written into (and read back from) the archived world's database.
    #[test]
    fn reset_points_the_memory_store_at_the_new_live_world() {
        let _cwd = crate::world_store::CWD_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let root = std::env::temp_dir().join(format!("thb_reset_store_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let previous = std::env::current_dir().unwrap();
        std::env::set_current_dir(&root).unwrap();

        let old_hash = "0123456789ab";
        crate::world_store::set_live_world_hash(old_hash).unwrap();
        let store =
            crate::SharedWorldStore::new(Some(crate::world_store::WorldStore::open(old_hash).unwrap()));
        let mut world = Simulation::new(7);
        world.tick_count = 600;
        let sim = Arc::new(tokio::sync::Mutex::new(world));

        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let archived = runtime.block_on(archive_and_reset(
            sim,
            0,
            0,
            "worlds/0123456789ab/world.save",
            None,
            Arc::new(tokio::sync::Mutex::new(())),
            &store,
        ));
        let new_hash = crate::world_store::live_world_hash();
        let store_hash = store.get().map(|s| s.hash().to_string());
        std::env::set_current_dir(previous).unwrap();
        let _ = std::fs::remove_dir_all(&root);

        assert!(archived.is_some(), "the world was archived");
        assert_ne!(new_hash.as_deref(), Some(old_hash), "a new live world was minted");
        assert_eq!(store_hash, new_hash, "the memory store follows the live world");
    }

    #[test]
    fn reset_archives_into_the_live_folder_with_its_memories() {
        let _cwd = crate::world_store::CWD_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let root = std::env::temp_dir().join(format!("thb_reset_folder_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let previous = std::env::current_dir().unwrap();
        std::env::set_current_dir(&root).unwrap();

        let old_hash = "00aa11bb22cc";
        crate::world_store::set_live_world_hash(old_hash).unwrap();
        let store =
            crate::SharedWorldStore::new(Some(crate::world_store::WorldStore::open(old_hash).unwrap()));
        let live_save = crate::world_store::world_save_path(old_hash);
        std::fs::write(&live_save, b"{}").unwrap();
        let mut world = Simulation::new(7);
        world.tick_count = 600;
        let sim = Arc::new(tokio::sync::Mutex::new(world));

        let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
        let archived = runtime.block_on(archive_and_reset(
            sim,
            0,
            0,
            &live_save.to_string_lossy(),
            None,
            Arc::new(tokio::sync::Mutex::new(())),
            &store,
        ));
        let folder = crate::world_store::world_dir(old_hash);
        let has_sqlite = crate::world_store::world_sqlite_path(old_hash).exists();
        let has_meta = folder.join("meta.json").exists();
        let has_snapshot = folder.join("snapshot").exists();
        let saved = std::fs::read(&live_save).unwrap_or_default();
        let listed: Vec<String> = list_archived_worlds().into_iter().map(|m| m.hash).collect();
        let folders = std::fs::read_dir(worlds_dir())
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_dir())
            .count();
        std::env::set_current_dir(previous).unwrap();
        let _ = std::fs::remove_dir_all(&root);

        assert_eq!(
            archived.as_deref(),
            Some(old_hash),
            "archived under the live world's own hash"
        );
        assert!(
            has_sqlite && has_meta && has_snapshot,
            "the folder keeps its memories and is complete"
        );
        assert!(
            saved.len() > 2,
            "the archive save is the world at reset, not removed"
        );
        assert_eq!(listed, vec![old_hash.to_string()]);
        assert_eq!(
            folders, 2,
            "the archived world and the new live one, nothing orphaned"
        );
    }
}
