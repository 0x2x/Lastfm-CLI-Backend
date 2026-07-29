use std::mem;
use std::collections::HashMap;

#[cfg(test)]
fn test_cache() {
}


fn insert(map: &HashMap<String,String>, key: String) {
    // match map.get(key) 
}


fn remove(map: &HashMap<String,String>, key: String) {
    // match map.get(key) 
    mem::drop(key);
}
