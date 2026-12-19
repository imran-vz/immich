use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::config::Settings;
use crate::model::Model;
use crate::schemas::{InferenceEntry, ModelKey};

#[derive(Debug)]
struct Cached {
    model: Arc<Model>,
    expiry: Option<u64>,
}

#[derive(Debug, Default)]
struct Inner {
    models: HashMap<ModelKey, Cached>,
    generation: u64,
}

#[derive(Debug, Clone)]
pub struct ModelCache {
    settings: Arc<Settings>,
    inner: Arc<Mutex<Inner>>,
}

impl ModelCache {
    pub fn new(settings: Arc<Settings>) -> Self {
        Self {
            settings,
            inner: Arc::new(Mutex::new(Inner::default())),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn get(&self, entry: &InferenceEntry, ttl: Option<u64>) -> Arc<Model> {
        let key = entry.key();
        let mut inner = self.lock();
        let mut ttl = ttl.filter(|&seconds| seconds > 0);
        match inner.models.get(&key) {
            None => {
                let model = Arc::new(Model::create(entry, Arc::clone(&self.settings)));
                inner.models.insert(
                    key.clone(),
                    Cached {
                        model,
                        expiry: None,
                    },
                );
            }
            Some(cached) if cached.expiry.is_none() => ttl = None,
            Some(_) => {}
        }
        if let Some(seconds) = ttl {
            inner.generation += 1;
            let generation = inner.generation;
            if let Some(cached) = inner.models.get_mut(&key) {
                cached.expiry = Some(generation);
            }
            self.schedule_eviction(key.clone(), generation, Duration::from_secs(seconds));
        }
        inner
            .models
            .get(&key)
            .map(|cached| Arc::clone(&cached.model))
            .unwrap_or_else(|| Arc::new(Model::create(entry, Arc::clone(&self.settings))))
    }

    fn schedule_eviction(&self, key: ModelKey, generation: u64, delay: Duration) {
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let inner = Arc::clone(&self.inner);
        handle.spawn(async move {
            tokio::time::sleep(delay).await;
            let evicted = {
                let mut inner = inner.lock().unwrap_or_else(PoisonError::into_inner);
                let current = inner.models.get(&key).and_then(|cached| cached.expiry);
                if current == Some(generation) {
                    inner.models.remove(&key)
                } else {
                    None
                }
            };
            if let Some(cached) = evicted {
                tracing::debug!(target: "MachineLearning", "Evicted {} model '{}' from cache", cached.model.model_type(), cached.model.name);
                drop(cached);
            }
        });
    }

    pub fn len(&self) -> usize {
        self.lock().models.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn clear(&self) {
        self.lock().models.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schemas::{ModelKind, Options};

    fn settings() -> Arc<Settings> {
        Arc::new(
            Settings::from_vars([("MACHINE_LEARNING_CACHE_FOLDER", "/tmp/immich-ml-cache-test")])
                .expect("settings"),
        )
    }

    fn entry(name: &str, max_resolution: i64) -> InferenceEntry {
        InferenceEntry::new(
            ModelKind::TextDetector,
            name,
            Options::TextDetection {
                max_resolution,
                min_score: 0.5,
            },
        )
        .expect("entry")
    }

    #[tokio::test]
    async fn shares_models_by_clean_name_and_graph() {
        let cache = ModelCache::new(settings());
        let first = cache.get(&entry("PP-OCRv5_mobile", 736), Some(300));
        let second = cache.get(&entry("immich-app/PP-OCRv5_mobile", 730), Some(300));
        let third = cache.get(&entry("PP-OCRv5_mobile", 1440), Some(300));
        assert!(Arc::ptr_eq(&first, &second));
        assert!(!Arc::ptr_eq(&first, &third));
        assert_eq!(cache.len(), 2);
    }

    #[tokio::test(start_paused = true)]
    async fn evicts_after_ttl_and_resets_on_use() {
        let cache = ModelCache::new(settings());
        let model = entry("PP-OCRv5_mobile", 736);
        cache.get(&model, Some(10));
        tokio::time::sleep(Duration::from_secs(6)).await;
        cache.get(&model, Some(10));
        tokio::time::sleep(Duration::from_secs(6)).await;
        assert_eq!(cache.len(), 1);
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert!(cache.is_empty());
    }

    #[tokio::test(start_paused = true)]
    async fn keeps_preloaded_models() {
        let cache = ModelCache::new(settings());
        let model = entry("PP-OCRv5_mobile", 736);
        cache.get(&model, None);
        cache.get(&model, Some(1));
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(cache.len(), 1);
    }
}
