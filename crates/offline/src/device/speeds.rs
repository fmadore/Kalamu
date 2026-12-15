//! How long a page took on this computer, per device and model.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::Placement;

/// Seconds a page took on this computer, per device and model, kept in the models' folder, each
/// a running average weighted to the latest pages.
pub(crate) struct Speeds {
    path: PathBuf,
    by_device: BTreeMap<String, BTreeMap<String, f32>>,
}

impl Speeds {
    /// Reads the file, which before the Vulkan build held one map of models for the only
    /// device there was (the processor, or Metal on a Mac).
    pub(crate) fn load(path: PathBuf) -> Self {
        let by_device = std::fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .map(|value| {
                let flat = value
                    .as_object()
                    .is_some_and(|map| map.values().all(serde_json::Value::is_number));
                if flat {
                    let models = serde_json::from_value(value).unwrap_or_default();
                    BTreeMap::from([(Placement::built_in().speed_key(), models)])
                } else {
                    serde_json::from_value(value).unwrap_or_default()
                }
            })
            .unwrap_or_default();
        Self { path, by_device }
    }

    pub(crate) fn record(&mut self, placement: &Placement, model: &str, seconds: f32) {
        let models = self.by_device.entry(placement.speed_key()).or_default();
        let average = models
            .get(model)
            .map_or(seconds, |previous| previous * 0.7 + seconds * 0.3);
        models.insert(model.to_owned(), average);
        if let Ok(text) = serde_json::to_string(&self.by_device) {
            let _ = std::fs::write(&self.path, text);
        }
    }

    pub(crate) fn on(&self, placement: &Placement) -> BTreeMap<String, f32> {
        self.by_device
            .get(&placement.speed_key())
            .cloned()
            .unwrap_or_default()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::device::testing::device;

    #[test]
    fn speeds_are_kept_per_device_and_earlier_files_still_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("speeds.json");
        std::fs::write(&path, r#"{"glm-ocr": 40.0}"#).unwrap();
        let mut speeds = Speeds::load(path.clone());
        let built_in = Placement::built_in();
        assert_eq!(speeds.on(&built_in).get("glm-ocr"), Some(&40.0));
        let gpu = Placement::Vulkan(device("Vulkan0", "NVIDIA GeForce RTX 3060", 12288));
        assert!(speeds.on(&gpu).is_empty());
        speeds.record(&gpu, "glm-ocr", 5.0);
        speeds.record(&built_in, "glm-ocr", 50.0);
        let again = Speeds::load(path);
        assert_eq!(again.on(&gpu).get("glm-ocr"), Some(&5.0));
        assert_eq!(again.on(&built_in).get("glm-ocr"), Some(&43.0));
    }
}
