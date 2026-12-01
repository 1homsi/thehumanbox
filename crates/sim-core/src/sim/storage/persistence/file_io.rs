use super::*;

fn read_save(path: &str) -> io::Result<Vec<u8>> {
    const MAX_RETRIES: u32 = 3;

    for attempt in 0..=MAX_RETRIES {
        match std::fs::read(path) {
            Err(error) if is_transient_read_error(&error) && attempt < MAX_RETRIES => {
                std::thread::sleep(std::time::Duration::from_millis(10 << attempt));
            }
            result => return result.and_then(super::container::unpack),
        }
    }

    unreachable!("save read loop always returns after the final attempt")
}

fn is_transient_read_error(error: &io::Error) -> bool {
    let kind_is_transient = matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    );
    #[cfg(unix)]
    let os_error_is_transient = error.raw_os_error() == Some(16);
    #[cfg(windows)]
    let os_error_is_transient = matches!(error.raw_os_error(), Some(32 | 33));
    #[cfg(not(any(unix, windows)))]
    let os_error_is_transient = false;

    kind_is_transient || os_error_is_transient
}

fn backup_timestamp() -> u128 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0)
}

fn backup_path(path: &str, reason: &str) -> String {
    let base = format!("{path}.{reason}-{}", backup_timestamp());
    let mut candidate = base.clone();
    let mut suffix = 1;
    while std::path::Path::new(&candidate).exists() {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    candidate
}

pub fn write_save_to_disk(state: &SaveState, path: &str) -> io::Result<()> {
    write_payload_to_disk(&state.to_bytes(), path)
}

fn stored_as_container(path: &str) -> bool {
    let mut head = [0u8; 4];
    std::fs::File::open(path)
        .and_then(|mut file| io::Read::read_exact(&mut file, &mut head))
        .is_ok_and(|()| head == super::container::SAVE_MAGIC)
}

pub fn write_payload_to_disk(payload: &[u8], path: &str) -> io::Result<()> {
    let tmp_path = format!("{}.tmp", path);
    let migrating = std::path::Path::new(path).exists() && !stored_as_container(path);
    let written = (|| -> io::Result<()> {
        let file = std::fs::File::create(&tmp_path)?;
        let out = io::BufWriter::with_capacity(1 << 20, file);
        let out = super::container::write_packed(out, payload)?;
        let file = out.into_inner().map_err(|e| e.into_error())?;
        file.sync_all()?;
        if migrating {
            let back = super::container::unpack(std::fs::read(&tmp_path)?)?;
            if back != payload {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "the packed save read back differently; the old save is kept",
                ));
            }
        }
        Ok(())
    })();
    if let Err(error) = written {
        let _ = std::fs::remove_file(&tmp_path);
        return Err(error);
    }
    std::fs::rename(&tmp_path, path)?;
    if let Some(parent) = std::path::Path::new(path).parent() {
        let dir = if parent.as_os_str().is_empty() {
            std::path::Path::new(".")
        } else {
            parent
        };
        if let Ok(d) = std::fs::File::open(dir) {
            let _ = d.sync_all();
        }
    }
    Ok(())
}

fn grid_size_problem(cells: usize) -> Option<String> {
    (cells != WIDTH * HEIGHT && cells != resize::OLD_WIDTH * resize::OLD_HEIGHT).then(|| {
        format!(
            "its map has {cells} cells; this build reads {WIDTH}x{HEIGHT} or the older {}x{}",
            resize::OLD_WIDTH,
            resize::OLD_HEIGHT
        )
    })
}

impl Simulation {
    /// A saved world, read without touching the file, or why it cannot be. Unlike [`Self::load_or_new`], an
    /// unreadable or newer save is an error rather than moved aside for a fresh world: for tools such as
    /// headless `--load`, where the file is an input and must stay where it is.
    pub fn load_strict(seed: u64, path: &str) -> Result<Self, String> {
        let data = read_save(path).map_err(|err| err.to_string())?;
        let state: SaveState =
            SaveState::from_bytes(&data).map_err(|err| format!("not a saved world: {err}"))?;
        if state.version > SAVE_SCHEMA_VERSION {
            return Err(format!(
                "saved by a newer build (schema v{}, this build reads up to v{})",
                state.version, SAVE_SCHEMA_VERSION
            ));
        }
        // `from_save` grows a fresh grid for any size it does not know, which would quietly run a different world.
        if let Some(problem) = grid_size_problem(state.grid.tiles.len()) {
            return Err(problem);
        }
        let world_seed = if state.world_seed > 0 {
            state.world_seed
        } else {
            seed
        };
        Ok(Self::from_save(world_seed, state))
    }

    pub fn load_or_new(seed: u64, path: &str) -> Self {
        match read_save(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                tracing::info!("No save at {} - starting fresh world", path);
                Self::new(seed)
            }
            Err(e) => {
                let backup = backup_path(path, "unreadable");
                std::fs::rename(path, &backup).unwrap_or_else(|backup_error| {
                    panic!(
                        "Save at {} is unreadable ({}), and could not be preserved at {} ({}); refusing to start a fresh world",
                        path, e, backup, backup_error
                    )
                });
                tracing::warn!(
                    "Backed up unreadable save at {} to {} ({}) - starting fresh world",
                    path,
                    backup,
                    e
                );
                Self::new(seed)
            }
            Ok(data) => match SaveState::from_bytes(&data) {
                Ok(state) => {
                    if state.version != 0 && state.version > SAVE_SCHEMA_VERSION {
                        // Newer schema than this binary supports - back up and
                        // start fresh rather than silently filling with defaults.
                        let backup = backup_path(path, &format!("future-v{}", state.version));
                        std::fs::rename(path, &backup).unwrap_or_else(|backup_error| {
                            panic!(
                                "Save at {} uses unsupported schema v{} ({}), and could not be preserved at {} ({}); refusing to start a fresh world",
                                path, state.version, SAVE_SCHEMA_VERSION, backup, backup_error
                            )
                        });
                        tracing::warn!(
                            "Save at {} is schema v{} but this binary only supports v{}. \
                             Backed up to {} and starting fresh world.",
                            path,
                            state.version,
                            SAVE_SCHEMA_VERSION,
                            backup
                        );
                        return Self::new(seed);
                    }
                    let cells = state.grid.tiles.len();
                    if let Some(problem) = (cells != 0).then(|| grid_size_problem(cells)).flatten() {
                        let backup = backup_path(path, "grid-mismatch");
                        std::fs::rename(path, &backup).unwrap_or_else(|backup_error| {
                            panic!(
                                "Save at {} cannot be loaded ({}), and could not be preserved at {} ({}); refusing to start a fresh world",
                                path, problem, backup, backup_error
                            )
                        });
                        tracing::warn!(
                            "Save at {} cannot be loaded ({}). Backed up to {} and starting fresh world.",
                            path,
                            problem,
                            backup
                        );
                        return Self::new(seed);
                    }
                    if state.written_in_older_form(&data) {
                        // The next save replaces this one in the new form: keep the original beside it first, as
                        // it was on disk, so a migration that went wrong can be undone.
                        let backup = backup_path(path, "before-update");
                        std::fs::copy(path, &backup).unwrap_or_else(|backup_error| {
                            panic!(
                                "Save at {} is from an older build, and could not be preserved at {} ({}); refusing to migrate it",
                                path, backup, backup_error
                            )
                        });
                        tracing::info!("Kept the save at {} as it was, at {}", path, backup);
                    }
                    if state.version != 0 && state.version < SAVE_SCHEMA_VERSION {
                        tracing::info!(
                            "Loaded world from {} (tick {}, migrating schema v{} → v{})",
                            path,
                            state.tick_count,
                            state.version,
                            SAVE_SCHEMA_VERSION
                        );
                    } else {
                        tracing::info!("Loaded world from {} (tick {})", path, state.tick_count);
                    }
                    let terrain_seed = if state.world_seed > 0 {
                        state.world_seed
                    } else {
                        seed
                    };
                    Self::from_save(terrain_seed, state)
                }
                Err(e) => {
                    // Don't overwrite a possibly-recoverable save on the next
                    // `save()`. Back it up with a timestamp so the operator
                    // can inspect it.
                    let backup = backup_path(path, "corrupt");
                    std::fs::rename(path, &backup).unwrap_or_else(|backup_error| {
                        panic!(
                            "Save at {} is corrupt ({}), and could not be preserved at {} ({}); refusing to start a fresh world",
                            path, e, backup, backup_error
                        )
                    });
                    tracing::warn!("Backed up corrupt save to {}", backup);
                    tracing::warn!(
                        "Save at {} could not be deserialized ({}) - starting fresh world.",
                        path,
                        e
                    );
                    Self::new(seed)
                }
            },
        }
    }
}
