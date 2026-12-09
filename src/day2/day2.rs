use std::{fs, io::ErrorKind::ResourceBusy};

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
enum ColorValues {
    UNKNOWN = 0,
    R = 1,
    O = 2,
    Y = 3,
    G = 4,
    B = 5,
    V = 6,
}

#[derive(Clone, Copy)]
struct Pair<K, V> {
    first: K,
    second: V,
}

fn read_input(file_path: &str) -> String {
    fs::read_to_string(file_path).expect("Should have been able to read the file")
}

pub fn main() {
    let line = read_input("src/day2/input/test.txt");
    let base = Pair {
        first: 0,
        second: ColorValues::R,
    };
    let result = line.chars().fold(base, |acc, next| {
        let curr = acc.second;
        let next_color = match next {
            'r' => ColorValues::R,
            'o' => ColorValues::O,
            'y' => ColorValues::Y,
            'g' => ColorValues::G,
            'b' => ColorValues::B,
            'v' => ColorValues::V,
            _ => ColorValues::UNKNOWN,
        };

        let distance_to_next = calculate_distance_to_next(curr, next_color);
        println!(
            "first: {:?}, second: {:?}, distance to next: {:?}",
            acc.second, next_color, distance_to_next
        );
        Pair {
            first: distance_to_next + acc.first,
            second: next_color,
        }
    });
    println!("Would travel a total distance of {}", result.first)
}

fn calculate_distance_to_next(current: ColorValues, next: ColorValues) -> i32 {
    let diff = (current as i32) - (next as i32);

    return match diff {
        ..=-1 => diff.abs(),
        _ => (-diff) + 6,
    };
}
