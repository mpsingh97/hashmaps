use std::hash::Hash;

use crate::hashmap::util::{CustomHasher, DefaultCustomHasher};

struct Entry<K, V> {
    key: K,
    value: V,
    hash: usize,
}

pub struct LinearSplitHashMap<K, V, H = DefaultCustomHasher<K>> {
    buckets: Vec<Vec<Entry<K, V>>>,
    len: usize,
    hasher: H,
    
    initial_capacity: usize,
    level: usize,
    split_pointer: usize,
    threshold: usize,
    next_threshold: usize,
    threshold_mask: usize,
    next_threshold_mask: usize,
}

impl <K, V, H> LinearSplitHashMap<K, V, H>
where
    K: Hash + Eq,
    H: CustomHasher<K>,
{
    pub fn new(capacity: Option<usize>, hasher: Option<H>) -> Self
    where
        H: Default,
    {
        let initial_capacity = capacity.unwrap_or(16).next_power_of_two();
        let hasher = hasher.unwrap_or_default();

        let mut buckets = Vec::with_capacity(initial_capacity);
        for _ in 0..initial_capacity {
            buckets.push(Vec::new());
        }
        Self {
            buckets,
            len: 0,
            hasher,
            initial_capacity,
            level: 0,
            split_pointer: 0,
            threshold: initial_capacity, // n * 2^L
            next_threshold: initial_capacity << 1, // n * 2^(L+1),
            threshold_mask: initial_capacity - 1,
            next_threshold_mask: (initial_capacity << 1) - 1,
        }
    }

    #[inline(always)]
    fn hash(&self, key: &K) -> usize {
        self.hasher.hash(key)
    }

    #[inline]
    fn get_bucket_index(&self, hash: usize) -> usize {
        let old_bucket_index = hash & self.threshold_mask;
        let new_bucket_index = hash & self.next_threshold_mask;
        let mask = (old_bucket_index < self.split_pointer) as usize;
        (1 - mask) * old_bucket_index + mask * new_bucket_index
    }

    fn load_factor(&self) -> f64 {
        self.len as f64 / self.buckets.len() as f64
    }

    fn split_bucket(&mut self) {
        self.buckets.push(Vec::new());

        let old_idx = self.split_pointer;
        let new_idx = self.buckets.len() - 1;
        
        let items: Vec<_> = std::mem::take(&mut self.buckets[old_idx]);
    
        let (stay, move_items): (Vec<_>, Vec<_>) = items
            .into_iter()
            .partition(|entry| {
                entry.hash & self.next_threshold_mask == old_idx
        });
        self.buckets[old_idx] = stay;
        self.buckets[new_idx] = move_items;

        self.split_pointer += 1;
        if self.split_pointer >= self.threshold {
            self.level += 1;
            self.threshold <<= 1;
            self.next_threshold <<= 1;
            self.threshold_mask = self.threshold - 1;
            self.next_threshold_mask = self.next_threshold - 1;
            self.split_pointer = 0;
        }
    }

    fn merge_bucket(&mut self) {
        if self.buckets.len() <= self.initial_capacity {
            return;
        }
        if self.split_pointer == 0 {
            if self.level == 0 {
                return;
            }
            self.level -= 1;
            self.threshold >>= 1;
            self.next_threshold >>= 1;
            self.threshold_mask = self.threshold - 1;
            self.next_threshold_mask = self.next_threshold - 1;
            self.split_pointer = self.threshold;
        }
        self.split_pointer -= 1;
        let bucket_to_merge = std::mem::take(&mut self.buckets.pop().unwrap());
        let target_bucket_index = self.split_pointer;
        self.buckets[target_bucket_index].extend(bucket_to_merge);
    }

    pub fn insert(&mut self, key: K, value: V) {
        let hash = self.hash(&key);
        let idx = self.get_bucket_index(hash);
        let bucket = &mut self.buckets[idx];

        for entry in bucket.iter_mut() {
            if entry.key == key {
                let _ = std::mem::replace(&mut entry.value, value);
                return;
            }
        }

        bucket.push(Entry { key, value, hash });
        self.len += 1;

        if self.load_factor() > 0.75 {
            self.split_bucket();
        }
    }

    #[inline]
    pub fn get(&self, key: &K) -> Option<&V> {
        let hash = self.hash(&key);
        let idx = self.get_bucket_index(hash);
        for entry in &self.buckets[idx] {
            if &entry.key == key {
                return Some(&entry.value);
            }
        }
        None
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let hash = self.hash(&key);
        let idx = self.get_bucket_index(hash);
        let bucket = &mut self.buckets[idx];
        if let Some(pos) = bucket.iter().position(|entry| &entry.key == key) {
            self.len -= 1;
            let ret = Some(bucket.swap_remove(pos).value);
            let load_factor = self.load_factor();
            if load_factor < 0.15 {
                self.full_rehash();
            } else if load_factor < 0.25 {
                self.merge_bucket();
            }
            ret
        } else {
            None
        }
    }

    fn full_rehash(&mut self) {
        self.level = 0;
        self.split_pointer = 0;
        self.threshold = self.initial_capacity;
        self.next_threshold = self.initial_capacity << 1;
        self.threshold_mask = self.initial_capacity - 1;
        self.next_threshold_mask = (self.initial_capacity << 1) - 1;
        let old_buckets = std::mem::take(&mut self.buckets);
        self.buckets = Vec::with_capacity(self.initial_capacity);
        for _ in 0..self.initial_capacity {
            self.buckets.push(Vec::new());
        }
        self.len = 0;
        for bucket in old_buckets {
            for entry in bucket {
                self.insert(entry.key, entry.value);
            }
        }
    }
}