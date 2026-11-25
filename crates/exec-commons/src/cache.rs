use std::{
    collections::{HashMap, VecDeque},
    sync::Arc,
};

/// Loaded programs keyed by the SHA-256 of their source bytes, oldest insertion evicted first.
/// Hits and duplicate inserts do not refresh the insertion order.
pub struct ProgramCache<P> {
    capacity: usize,
    entries: HashMap<[u8; 32], Arc<P>>,
    order: VecDeque<[u8; 32]>,
}

impl<P> ProgramCache<P> {
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            entries: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    #[must_use]
    pub fn get(&self, digest: &[u8; 32]) -> Option<Arc<P>> {
        self.entries.get(digest).cloned()
    }

    pub fn insert(&mut self, digest: [u8; 32], program: Arc<P>) {
        if self.capacity == 0 || self.entries.contains_key(&digest) {
            return;
        }
        while self.entries.len() >= self.capacity {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            self.entries.remove(&oldest);
        }
        self.order.push_back(digest);
        self.entries.insert(digest, program);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_the_oldest_insert_without_refreshing_hits_or_duplicates() {
        let mut cache = ProgramCache::new(2);
        cache.insert([0; 32], Arc::new(0));
        cache.insert([1; 32], Arc::new(1));
        assert_eq!(*cache.get(&[0; 32]).unwrap(), 0);
        cache.insert([0; 32], Arc::new(9));
        assert_eq!(*cache.get(&[0; 32]).unwrap(), 0);
        cache.insert([2; 32], Arc::new(2));
        assert!(cache.get(&[0; 32]).is_none());
        assert!(cache.get(&[1; 32]).is_some() && cache.get(&[2; 32]).is_some());
    }
}
