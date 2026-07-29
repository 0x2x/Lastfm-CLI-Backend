use std::collections::HashMap;


pub struct cache {
    cache: HashMap::new()
}

impl cache {
    pub fn insert(key: String, value: T) -> Bool {
        cache.insert(key, value);
        Ok(True)
    }

    pub fn get(key: String) -> T {
        match cache.get(&key) {
            Some(&key) => {
                return key
            }
            _ => {
                return None
            }
        }
    }
}