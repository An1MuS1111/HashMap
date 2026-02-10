use crate::HashMap;

#[test]
fn test_insert_and_get() {
    let mut map = HashMap::new();
    assert_eq!(map.insert("key1", 42), None);
    assert_eq!(map.get("key1"), Some(&42));
    assert_eq!(map.insert("key1", 100), Some(42));
    assert_eq!(map.get("key1"), Some(&100));
}

#[test]
fn test_remove() {
    let mut map = HashMap::new();
    map.insert("key1", 42);
    assert_eq!(map.remove("key1"), Some(42));
    assert_eq!(map.get("key1"), None);
}
#[test]
fn test_contains_key() {
    let mut map = HashMap::new();
    map.insert("key1", 42);
    assert!(map.contains_key("key1"));
    assert!(!map.contains_key("key2"));
}

#[test]
fn test_len_and_clear() {
    let mut map = HashMap::new();
    map.insert("a", 1);
    map.insert("b", 2);
    assert_eq!(map.len(), 2);
    map.clear();
    assert_eq!(map.len(), 0);
    assert!(map.is_empty());
}
