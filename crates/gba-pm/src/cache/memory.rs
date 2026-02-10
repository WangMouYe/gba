//! In-memory template cache with optional TTL and stats

use crate::error::Result;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tracing::debug;

/// Cache entry with optional expiry
#[derive(Debug, Clone)]
struct Entry {
    source: String,
    name: String,
    inserted_at: Instant,
    ttl_secs: Option<u64>,
}

/// In-memory cache for loaded templates
#[derive(Debug, Default)]
pub struct MemoryCache {
    entries: HashMap<String, Entry>,
    hits: u64,
    misses: u64,
}

impl MemoryCache {
    /// Create a new empty cache
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Get template source by name; returns None if missing or expired
    #[must_use]
    pub fn get(&mut self, name: &str) -> Option<String> {
        let entry = self.entries.get(name)?;
        if let Some(ttl) = entry.ttl_secs {
            if entry.inserted_at.elapsed() > Duration::from_secs(ttl) {
                self.entries.remove(name);
                self.misses += 1;
                return None;
            }
        }
        self.hits += 1;
        Some(entry.source.clone())
    }

    /// Insert or replace a template
    pub fn insert(&mut self, name: &str, source: &str, ttl_secs: Option<u64>) {
        debug!("Cache insert: {}", name);
        self.entries.insert(
            name.to_string(),
            Entry {
                source: source.to_string(),
                name: name.to_string(),
                inserted_at: Instant::now(),
                ttl_secs,
            },
        );
    }

    /// Remove a single entry (invalidation)
    pub fn invalidate(&mut self, name: &str) {
        self.entries.remove(name);
    }

    /// Clear all entries
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Number of entries
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Cache is empty
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Cache statistics
    #[must_use]
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            entries: self.entries.len(),
            hits: self.hits,
            misses: self.misses,
        }
    }
}

/// Cache statistics
#[derive(Debug, Clone, Copy)]
pub struct CacheStats {
    /// Number of entries
    pub entries: usize,
    /// Total cache hits
    pub hits: u64,
    /// Total cache misses
    pub misses: u64,
}

impl CacheStats {
    /// Hit rate in [0.0, 1.0] or 0 if no requests
    #[must_use]
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            f64::from(self.hits as u32) / f64::from(total as u32)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_insert_get() {
        let mut c = MemoryCache::new();
        c.insert("a", "source A", None);
        assert_eq!(c.get("a"), Some("source A".to_string()));
        assert_eq!(c.stats().hits, 1);
    }

    #[test]
    fn cache_miss() {
        let mut c = MemoryCache::new();
        assert!(c.get("missing").is_none());
        assert_eq!(c.stats().misses, 1);
    }

    #[test]
    fn cache_invalidate() {
        let mut c = MemoryCache::new();
        c.insert("x", "content", None);
        c.invalidate("x");
        assert!(c.get("x").is_none());
    }

    #[test]
    fn cache_stats() {
        let mut c = MemoryCache::new();
        c.insert("a", "1", None);
        c.get("a");
        c.get("a");
        c.get("b");
        let s = c.stats();
        assert_eq!(s.entries, 1);
        assert_eq!(s.hits, 2);
        assert_eq!(s.misses, 1);
        assert!((s.hit_rate() - 2.0 / 3.0).abs() < 1e-9);
    }
}
