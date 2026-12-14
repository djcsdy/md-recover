use std::collections::HashMap;
use std::hash::Hash;

pub trait HashMapExt<K, V> {
    fn insert_all(&mut self, iterator: impl IntoIterator<Item = (K, V)>);
    fn insert_all_unique(&mut self, iterator: impl IntoIterator<Item = (K, V)>);
}

impl<K: Hash + Eq, V> HashMapExt<K, V> for HashMap<K, V> {
    fn insert_all(&mut self, iterator: impl IntoIterator<Item = (K, V)>) {
        for (key, value) in iterator {
            self.insert(key, value);
        }
    }

    fn insert_all_unique(&mut self, iterator: impl IntoIterator<Item = (K, V)>) {
        for (key, value) in iterator {
            self.entry(key).or_insert(value);
        }
    }
}
