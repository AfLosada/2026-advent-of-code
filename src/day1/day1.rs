use std::{collections::HashMap, fs, iter::Map};

fn read_input(file_path: &str) -> String {
    fs::read_to_string(file_path).expect("Should have been able to read the file")
}

#[derive(Clone, Copy)]
struct Pair<K, V> {
    first: K,
    second: V,
}

pub fn main() {
    let st = "src/day1/input/test.txt";
    let file_str = read_input(st);

    let mut set_map: HashMap<&str, u8> = HashMap::new();

    for line in file_str.lines() {
        let val = set_map.get(line);
        set_map.insert(line, val.map_or(0, |curr| -> u8 { curr + 1 }));
    }

    let mut list_of_pairs = set_map
        .iter()
        .map(|entry| -> Pair<&str, u8> {
            Pair {
                first: entry.0,
                second: *entry.1,
            }
        })
        .collect::<Vec<Pair<_, _>>>();
    list_of_pairs.sort_by(|a, b| b.second.cmp(&a.second));

    let last_three = list_of_pairs[0..3].to_vec();
    let first_three = list_of_pairs.last_chunk::<3>().unwrap();
    let most_common_multiplication = last_three
        .iter()
        .fold(1, |acc, next| acc * next.first.parse::<u32>().unwrap());
    let least_common_multiplication = first_three
        .iter()
        .fold(1, |acc, next| acc * next.first.parse::<u32>().unwrap());
    println!("Most Common Multiplication: {}", most_common_multiplication);
    println!("Least Common Multiplication: {}", least_common_multiplication);
}
