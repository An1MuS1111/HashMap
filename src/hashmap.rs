use std::borrow::Borrow;
use std::fmt;
use std::hash::{DefaultHasher, Hash, Hasher};

const DEFAULT_CAPACITY: usize = 16;
const LOAD_FACTOR: f64 = 0.75;

#[derive(Debug, Clone)]
struct Bucket<K, V> {
    entries: Vec<(K, V)>,
}

#[derive(Debug)]
pub struct HashMap<K, V> {
    buckets: Vec<Bucket<K, V>>,
    len: usize,
}

impl<K, V> HashMap<K, V>
where
    K: Hash + Eq,
{
    /// Creates a new `HashMap` with default capacity
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    /// Creates a new `HashMap` with specified capacity
    pub fn with_capacity(capacity: usize) -> Self {
        let mut buckets = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buckets.push(Bucket {
                entries: Vec::new(),
            });
        }
        Self { buckets, len: 0 }
    }

    /// Returns the number of elements in the map
    pub fn len(&self) -> usize {
        self.len
    }

    /// Returns true if the map is empty
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Calculates the hash for a key
    fn hash<Q>(&self, key: &Q) -> usize
    where
        K: Borrow<Q>,
        Q: Hash + ?Sized,
    {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) % self.buckets.len()
    }

    /// Inserts a key-value pair into the map
    /// Returns the old value if the key was already present
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if self.should_resize() {
            self.resize();
        }

        let bucket_index = self.hash(&key);
        let bucket = &mut self.buckets[bucket_index];

        // Check if key already exists
        for (existing_key, existing_value) in &mut bucket.entries {
            if existing_key == &key {
                return Some(std::mem::replace(existing_value, value));
            }
        }

        // Key doesn't exist, insert new entry
        bucket.entries.push((key, value));
        self.len += 1;
        None
    }

    /// Gets a reference to the value associated with the key
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let bucket_index = self.hash(key);
        let bucket = &self.buckets[bucket_index];

        bucket
            .entries
            .iter()
            .find(|(k, _)| k.borrow() == key)
            .map(|(_, v)| v)
    }

    /// Gets a mutable reference to the value associated with the key
    pub fn get_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let bucket_index = self.hash(key);
        let bucket = &mut self.buckets[bucket_index];

        bucket
            .entries
            .iter_mut()
            .find(|(k, _)| k.borrow() == key)
            .map(|(_, v)| v)
    }

    /// Removes a key-value pair from the map
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let bucket_index = self.hash(key);
        let bucket = &mut self.buckets[bucket_index];

        if let Some(pos) = bucket.entries.iter().position(|(k, _)| k.borrow() == key) {
            self.len -= 1;
            Some(bucket.entries.remove(pos).1)
        } else {
            None
        }
    }

    /// Checks if the key exists in the map
    pub fn contains_key<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.get(key).is_some()
    }

    /// Checks if resizing is needed
    fn should_resize(&self) -> bool {
        self.len as f64 / self.buckets.len() as f64 > LOAD_FACTOR
    }

    /// Resizes the hash map by doubling capacity
    fn resize(&mut self) {
        let new_capacity = self.buckets.len() * 2;
        let mut new_map = HashMap::with_capacity(new_capacity);

        for bucket in &mut self.buckets {
            for (key, value) in bucket.entries.drain(..) {
                new_map.insert(key, value);
            }
        }

        *self = new_map;
    }

    /// Returns an iterator over key-value pairs
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.buckets
            .iter()
            .flat_map(|bucket| bucket.entries.iter())
            .map(|(k, v)| (k, v))
    }

    /// Clears all entries from the map
    pub fn clear(&mut self) {
        for bucket in &mut self.buckets {
            bucket.entries.clear();
        }
        self.len = 0;
    }
}

impl<K, V> Default for HashMap<K, V>
where
    K: Hash + Eq,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> fmt::Display for HashMap<K, V>
where
    K: Hash + Eq + fmt::Display,
    V: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "HashMap: {{")?;

        let mut first = true;
        for bucket in &self.buckets {
            for (key, value) in &bucket.entries {
                if !first {
                    write!(f, ", ")?;
                }
                write!(f, "{}: {}", key, value)?;
                first = false;
            }
        }

        write!(f, "}}")
    }
}
