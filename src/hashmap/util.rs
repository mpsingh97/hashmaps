use std::hash::{DefaultHasher, Hash, Hasher};

pub trait CustomHasher<K> {
    fn hash(&self, key: &K) -> usize;
}

pub struct DefaultCustomHasher<K> {
    _marker: std::marker::PhantomData<K>,
}

impl<K> DefaultCustomHasher<K> {
    pub fn new() -> Self {
        Self { _marker: std::marker::PhantomData }
    }
}

impl<K> CustomHasher<K> for DefaultCustomHasher<K>
where
    K: Hash,
{
    fn hash(&self, key: &K) -> usize {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        hasher.finish() as usize
    }
}

impl<K> Default for DefaultCustomHasher<K> {
    fn default() -> Self {
        Self::new()
    }
}