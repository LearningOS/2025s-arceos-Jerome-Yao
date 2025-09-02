extern crate alloc;
use alloc::vec::Vec;
use arceos_api::modules::axhal::misc;
use core::hash::BuildHasher;
use core::hash::Hash;
use core::hash::Hasher;

pub struct RandomState {
    seed: u64,
}

impl RandomState {
    pub fn new() -> Self {
        Self {
            seed: misc::random() as u64,
        }
    }
}

pub struct MyHasher {
    key: u64,
}

impl BuildHasher for RandomState {
    type Hasher = MyHasher;
    fn build_hasher(&self) -> Self::Hasher {
        MyHasher { key: self.seed }
    }
}

impl Hasher for MyHasher {
    fn finish(&self) -> u64 {
        self.key as u64
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.key = self.key ^ u64::from(byte);
        }
    }
}

#[derive(Debug, Clone)]
pub struct HashMap<K, V, S = RandomState> {
    /// storage
    storage: Vec<Option<(K, V)>>,
    /// capacity
    capacity: usize,
    /// hasher
    hasher: S,
}

impl<K, V> HashMap<K, V, RandomState> {
    pub fn new() -> Self {
        let mut storage = Vec::with_capacity(8);
        for _ in 0..8 {
            storage.push(None);
        }
        let hasher = RandomState::new();
        Self {
            storage,
            capacity: 0,
            hasher,
        }
    }
}

impl<K, V, S> HashMap<K, V, S>
where
    K: Eq + Hash,
    S: BuildHasher,
{
    pub fn find_slot_linear(&self, key: &K) -> &Option<(K, V)> {
        let mut hasher = self.hasher.build_hasher();
        key.hash(&mut hasher);
        let start_idx = hasher.finish() as usize;
        let mut iter_idx = 0;
        let len: usize = self.storage.len();
        let stop_idx: usize = loop {
            let idx_mod: usize = (start_idx + iter_idx) % len;
            match &self.storage[idx_mod] {
                Some((k, _)) => {
                    if k.eq(key) {
                        break idx_mod;
                    } else {
                        iter_idx += 1;
                        assert!(
                            iter_idx <= len,
                            "find_called without a matching key and full storage!"
                        );
                    }
                }
                None => {
                    break idx_mod;
                }
            }
        };

        &self.storage[stop_idx]
    }

    pub fn find_slot_linear_mut(&mut self, key: &K) -> &mut Option<(K, V)> {
        let mut hasher = self.hasher.build_hasher();
        key.hash(&mut hasher);
        let start_idx = hasher.finish() as usize;
        let mut iter_idx = 0;
        let len: usize = self.storage.len();
        let stop_idx: usize = loop {
            let idx_mod: usize = (start_idx + iter_idx) % len;
            match &self.storage[idx_mod] {
                Some((k, _)) => {
                    if k.eq(key) {
                        break idx_mod;
                    } else {
                        iter_idx += 1;
                        assert!(
                            iter_idx <= len,
                            "find_called without a matching key and full storage!"
                        );
                    }
                }
                None => {
                    break idx_mod;
                }
            }
        };

        &mut self.storage[stop_idx]
    }

    fn should_resize(&self) -> bool {
        (self.capacity as f64) / (self.storage.len() as f64) > 0.7
    }

    fn resize(&mut self) {
        let old_capacity = self.storage.len();
        let new_capacity = old_capacity * 2;
        let mut new_storage = Vec::with_capacity(new_capacity);
        for _ in 0..new_capacity {
            new_storage.push(None);
        }
        let old_storage = core::mem::replace(&mut self.storage, new_storage);
        self.capacity = 0;
        for slot in old_storage.into_iter() {
            match slot {
                Some((k, v)) => self.insert(k, v),
                None => {
                    continue;
                }
            };
        }
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.should_resize() {
            self.resize();
        }
        let slot = self.find_slot_linear_mut(&key);
        let new_slot = Some((key, value));
        let old_slot = core::mem::replace(slot, new_slot).map(|kv| kv.1);
        if old_slot.is_none() {
            self.capacity += 1;
        }
        old_slot
    }

    pub fn get(&self, key: K) -> Option<&V> {
        let slot = self.find_slot_linear(&key);
        slot.as_ref().map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, key: K) -> Option<&mut V> {
        let slot = self.find_slot_linear_mut(&key);
        slot.as_mut().map(|(_, v)| v)
    }

    pub fn iter(&self) -> Iter<K, V> {
        Iter {
            storage: &self.storage,
            pos: 0,
        }
    }
}

pub struct Iter<'a, K, V> {
    storage: &'a Vec<Option<(K, V)>>,
    pos: usize,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        for i in self.pos..self.storage.len() {
            if let Some((k, v)) = &self.storage[i] {
                self.pos = i + 1;
                return Some((k, v));
            }
        }
        None
    }
}
