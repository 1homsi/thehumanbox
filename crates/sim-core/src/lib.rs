#![allow(clippy::needless_range_loop)]
pub mod hashing;
pub mod intern;
pub mod math;
pub mod organism;
pub mod physics;
pub mod sim;
pub mod simd;
pub mod text;
pub mod world;

// The browser's worker pool for the threaded build. The page calls it once, right after the module starts.
#[cfg(all(target_arch = "wasm32", feature = "wasm-threads"))]
pub use wasm_bindgen_rayon::init_thread_pool;

#[cfg(all(target_arch = "wasm32", feature = "wasm-threads"))]
#[wasm_bindgen::prelude::wasm_bindgen(js_name = reserveHeap)]
pub fn reserve_heap(megabytes: u32) -> bool {
    let count = megabytes as usize * 16;
    let mut blocks: Vec<Vec<u8>> = Vec::new();
    if blocks.try_reserve_exact(count).is_err() {
        return false;
    }
    for _ in 0..count {
        let mut block: Vec<u8> = Vec::new();
        if block.try_reserve_exact(64 * 1024).is_err() {
            return false;
        }
        blocks.push(block);
    }
    true
}

#[cfg(any(target_arch = "wasm32", test))]
use crate::sim::serialize::FramePayload;

#[cfg(any(target_arch = "wasm32", test))]
fn frame_is_complete(frame: &mut FramePayload) -> bool {
    frame
        .as_object_mut()
        .and_then(|object| object.get("organisms_complete"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false)
}

#[cfg(any(target_arch = "wasm32", test))]
fn stamp_frame(frame: &mut FramePayload, frame_id: u32, now_ms: f64, full: bool) {
    frame.insert("frame_id", serde_json::json!(frame_id));
    frame.insert("server_sent_at_ms", serde_json::json!(now_ms));
    frame.insert(
        "frame_kind",
        serde_json::json!(if full { "full" } else { "delta" }),
    );
}

#[cfg(target_arch = "wasm32")]
mod wasm_facade {
    use super::{frame_is_complete, stamp_frame};
    use crate::sim::persistence::{SaveState, SaveWriter};
    use crate::sim::simulation::{Simulation, SAVE_SCHEMA_VERSION};
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = Date)]
        fn now() -> f64;
    }

    fn browser_world(mut world: Simulation) -> Simulation {
        world.use_adaptive_population();
        world
    }

    #[wasm_bindgen]
    pub struct Sim {
        inner: Simulation,
        save: Option<SaveWriter>,
        /// The world was read from a save in an older form, and migrated on the way in.
        migrated: bool,
    }

    #[wasm_bindgen]
    impl Sim {
        #[wasm_bindgen(constructor)]
        pub fn new(seed: u64) -> Sim {
            Sim {
                inner: browser_world(Simulation::new(seed)),
                save: None,
                migrated: false,
            }
        }

        #[wasm_bindgen(js_name = setPopulationLimit)]
        pub fn set_population_limit(&mut self, limit: u32) {
            if limit == 0 {
                self.inner.use_adaptive_population();
            } else {
                self.inner.set_population_limit(limit as usize);
            }
        }

        pub fn blank(seed: u64) -> Sim {
            Sim {
                inner: browser_world(Simulation::new_blank(seed)),
                save: None,
                migrated: false,
            }
        }

        /// Year one, with neighbouring tribes that already say different words.
        #[wasm_bindgen(js_name = headStart)]
        pub fn head_start(seed: u64) -> Sim {
            Sim {
                inner: browser_world(Simulation::new_head_start(seed)),
                save: None,
                migrated: false,
            }
        }

        #[wasm_bindgen(js_name = fromSerialized)]
        pub fn from_serialized(seed: u64, bytes: &[u8]) -> Result<Sim, JsValue> {
            let state = SaveState::from_bytes(bytes)
                .map_err(|error| JsValue::from_str(&format!("invalid world save: {error}")))?;
            if state.version != 0 && state.version > SAVE_SCHEMA_VERSION {
                return Err(JsValue::from_str(&format!(
                    "world save schema v{} is newer than supported v{}",
                    state.version, SAVE_SCHEMA_VERSION
                )));
            }
            let migrated = state.written_in_older_form(bytes);
            let terrain_seed = if state.world_seed > 0 {
                state.world_seed
            } else {
                seed
            };
            Ok(Sim {
                inner: browser_world(Simulation::from_save(terrain_seed, state)),
                save: None,
                migrated,
            })
        }

        /// Whether the save this world was read from was in an older form than this build writes (an earlier
        /// schema, or an older encoding), so reading it migrated it. Every save carries its own schema inside it,
        /// apart from the app's version. The next save replaces it in the new form, so the page keeps the original
        /// first. Always false for a world made fresh.
        #[wasm_bindgen(js_name = migratedOnLoad)]
        pub fn migrated_on_load(&self) -> bool {
            self.migrated
        }

        pub fn tick(&mut self) {
            self.inner.tick();
        }

        #[wasm_bindgen(js_name = setStride)]
        pub fn set_stride(&mut self, ticks: u32) {
            self.inner.pace.set_stride(u64::from(ticks.max(1)));
        }

        #[wasm_bindgen(js_name = tickN)]
        pub fn tick_n(&mut self, n: u32) {
            for _ in 0..n {
                self.inner.tick();
            }
        }

        #[wasm_bindgen(js_name = fullFrame)]
        pub fn full_frame(&mut self, frame_id: u32, now_ms: f64) -> String {
            let mut frame = self.inner.state_frame();
            stamp_frame(&mut frame, frame_id, now_ms, true);
            serde_json::to_string(&frame).expect("frame payload serialization cannot fail")
        }

        #[wasm_bindgen(js_name = fullFrameBytes)]
        pub fn full_frame_bytes(&mut self, frame_id: u32, now_ms: f64) -> Vec<u8> {
            let mut frame = self.inner.state_frame();
            stamp_frame(&mut frame, frame_id, now_ms, true);
            crate::sim::serialize::frame_codec::encode(&frame)
                .expect("frame payload msgpack serialization cannot fail")
        }

        #[wasm_bindgen(js_name = deltaFrame)]
        pub fn delta_frame(&mut self, frame_id: u32, now_ms: f64) -> String {
            let mut frame = self.inner.state_frame_incremental();
            let full = frame_is_complete(&mut frame);
            stamp_frame(&mut frame, frame_id, now_ms, full);
            serde_json::to_string(&frame).expect("frame payload serialization cannot fail")
        }

        #[wasm_bindgen(js_name = deltaFrameBytes)]
        pub fn delta_frame_bytes(&mut self, frame_id: u32, now_ms: f64) -> Vec<u8> {
            let mut frame = self.inner.state_frame_incremental();
            let full = frame_is_complete(&mut frame);
            stamp_frame(&mut frame, frame_id, now_ms, full);
            crate::sim::serialize::frame_codec::encode(&frame)
                .expect("frame payload msgpack serialization cannot fail")
        }

        pub fn serialize(&mut self) -> Vec<u8> {
            self.save = None;
            self.inner.to_save_state().to_bytes()
        }

        #[wasm_bindgen(js_name = serializeBegin)]
        pub fn serialize_begin(&mut self) {
            self.save = Some(self.inner.to_save_state().into_writer());
        }

        #[wasm_bindgen(js_name = serializeChunk)]
        pub fn serialize_chunk(&mut self, budget_ms: f64) -> Option<Vec<u8>> {
            let Some(writer) = self.save.as_mut() else {
                return Some(Vec::new());
            };
            let started = now();
            while !writer.write(4) {
                if now() - started >= budget_ms {
                    return None;
                }
            }
            self.save.take().map(SaveWriter::finish)
        }

        /// Runs a player command and returns its outcome as JSON: `{"applied", "code", "count", "name"}`.
        pub fn command(&mut self, json: &str) -> String {
            let outcome = self.inner.apply_command_json_reported(json);
            serde_json::to_string(&outcome).expect("command outcome serialization cannot fail")
        }

        #[wasm_bindgen(js_name = orgDetail)]
        pub fn org_detail(&self, id: &str) -> String {
            let organisms = &self.inner.organisms;
            organisms
                .iter()
                .find(|org| org.id == id)
                .and_then(|org| {
                    let mut detail = org.to_detail_json();
                    detail.family_words = crate::organism::family_words::family_words(org, organisms);
                    detail.mourns = self.inner.mourned_by(org.id);
                    detail.immune_to = org.sickness.immune_now(self.inner.tick_count);
                    serde_json::to_string(&detail).ok()
                })
                .unwrap_or_default()
        }

        #[wasm_bindgen(js_name = orgLife)]
        pub fn org_life(&self, id: &str) -> String {
            self.inner
                .organisms
                .iter()
                .find(|org| org.id == id)
                .and_then(|org| serde_json::to_string(&org.to_life_json()).ok())
                .unwrap_or_default()
        }

        /// Small save preview without producing a second full frame.
        #[wasm_bindgen(js_name = livingPopulation)]
        pub fn living_population(&self) -> usize {
            self.inner.organisms.iter().filter(|org| org.alive).count()
        }

        #[wasm_bindgen(js_name = tickCount)]
        pub fn tick_count(&self) -> u64 {
            self.inner.tick_count
        }
    }

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = console, js_name = error)]
        fn console_error(message: &str);
    }

    #[wasm_bindgen(start)]
    pub fn __start() {
        std::panic::set_hook(Box::new(|info| console_error(&info.to_string())));
    }
}

#[cfg(test)]
mod wasm_frame_tests {
    use super::{frame_is_complete, stamp_frame};
    use crate::sim::simulation::Simulation;

    #[test]
    fn stamped_typed_wasm_frames_match_value_frames() {
        let mut typed_world = Simulation::new(17);
        let mut value_world = Simulation::new(17);
        for _ in 0..400 {
            typed_world.tick();
            value_world.tick();
        }

        let mut typed_deep = typed_world.state_frame();
        let mut value_deep = value_world.state_json();
        assert_stamped_equal(&mut typed_deep, &mut value_deep, 1, true);

        let mut typed_periodic = typed_world.state_frame_periodic_full();
        let mut value_periodic = value_world.state_json_periodic_full();
        assert_stamped_equal(&mut typed_periodic, &mut value_periodic, 2, true);

        for _ in 0..3 {
            typed_world.tick();
            value_world.tick();
        }
        let mut typed_delta = typed_world.state_frame_incremental();
        let mut value_delta = value_world.state_json_incremental();
        assert!(!frame_is_complete(&mut typed_delta));
        assert!(value_delta["organisms_hot"].is_object());
        assert_stamped_equal(&mut typed_delta, &mut value_delta, 3, false);
    }

    fn assert_stamped_equal(
        typed: &mut crate::sim::serialize::FramePayload,
        value: &mut serde_json::Value,
        frame_id: u32,
        expected_full: bool,
    ) {
        let full = frame_is_complete(typed);
        assert_eq!(full, expected_full);
        assert_eq!(
            value["organisms_complete"].as_bool().unwrap_or(false),
            expected_full
        );
        stamp_frame(typed, frame_id, 1_700_000_000_000.0, full);
        let object = value.as_object_mut().unwrap();
        object.insert("frame_id".into(), serde_json::json!(frame_id));
        object.insert("server_sent_at_ms".into(), serde_json::json!(1_700_000_000_000.0));
        object.insert(
            "frame_kind".into(),
            serde_json::json!(if full { "full" } else { "delta" }),
        );
        assert_eq!(
            serde_json::to_string(typed).unwrap(),
            value.to_string(),
            "stamped frame id {frame_id}"
        );
    }
}
