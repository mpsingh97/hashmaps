use std::hash::Hash;

use crate::hashmap::util::{CustomHasher, DefaultCustomHasher};

pub struct BasicHashMap<K, V, H = DefaultCustomHasher<K>> {
    buckets: Vec<Vec<(K, V)>>,
    len: usize,
    hasher: H,
}

impl<K, V, H> BasicHashMap<K, V, H>
where
    K: Hash + Eq,
    H: CustomHasher<K>,
{
    pub fn new(capacity: Option<usize>, hasher: Option<H>) -> Self
    where
        H: Default,
    {
        let capacity = capacity.unwrap_or(16);
        let hasher = hasher.unwrap_or_default();

        let mut buckets = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buckets.push(Vec::new());
        }
        Self {
            buckets,
            len: 0,
            hasher,
        }
    }

    #[inline(always)]
    fn hash(&self, key: &K) -> usize {
        self.hasher.hash(key) % self.buckets.len()
    }

    fn check_and_resize(&mut self) {
        let load_factor = self.len as f64 / self.buckets.len() as f64;
        if load_factor > 0.75 {
            let new_capacity = 2 * self.buckets.len();
            self.resize(new_capacity);
        } else if load_factor < 0.25 && self.buckets.len() > 16 {
            let new_capacity = self.buckets.len() / 2;
            self.resize(new_capacity);
        }
    }

    fn resize(&mut self, new_capacity: usize) {
        let mut new_buckets = Vec::with_capacity(new_capacity);
        for _ in 0..new_capacity {
            new_buckets.push(Vec::new());
        }

        for bucket in self.buckets.drain(..) {
            for (k, v) in bucket {
                let idx = self.hasher.hash(&k) % new_capacity;
                new_buckets[idx].push((k, v));
            }
        }

        self.buckets = new_buckets;
    }

    pub fn insert(&mut self, key: K, value: V) {
        let idx = self.hash(&key);
        let bucket = &mut self.buckets[idx];

        for (k, v) in bucket.iter_mut() {
            if *k == key {
                let _ = std::mem::replace(v, value);
                return;
            }
        }

        bucket.push((key, value));
        self.check_and_resize();
        self.len += 1;
    }

    #[inline]
    pub fn get(&self, key: &K) -> Option<&V> {
        let idx = self.hash(key);
        self.buckets[idx]
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let idx = self.hash(key);
        let bucket = &mut self.buckets[idx];

        if let Some(pos) = bucket.iter().position(|(k, _)| k == key) {
            self.len -= 1;
            let ret = Some(bucket.swap_remove(pos).1);
            self.check_and_resize();
            ret
        } else {
            None
        }
    }
}
