use hashmap_rs::HashMap;

fn main() {
    let mut map = HashMap::new();
    map.insert("khalid", "Khalid");
    map.insert("khalid1", "Khalid");
    map.insert("khalid2", "Khalid");
    map.insert("khalid3", "Khalid");
    map.insert("khalid4", "Khalid");
    map.insert("khalid5", "Khalid");

    println!("{}", map)
}
