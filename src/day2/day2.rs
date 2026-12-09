use std::{fs, num::FpCategory::Infinite};

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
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
    println!("Part 1: ==========================================");
    part_1();
    println!("Part 2: ==========================================");
    part_2();
}

fn part_1() {
    let line = read_input("src/day2/input/test.txt");
    let list_of_color_values = line
        .chars()
        .map(|letter| char_to_color_values(letter))
        .collect::<Vec<ColorValues>>();

    let result = calculate_robot_distance(list_of_color_values);
    println!("Would travel a total distance of {}", result.first);
}

fn char_to_color_values(letter: char) -> ColorValues {
    return match letter {
        'r' => ColorValues::R,
        'o' => ColorValues::O,
        'y' => ColorValues::Y,
        'g' => ColorValues::G,
        'b' => ColorValues::B,
        'v' => ColorValues::V,
        _ => ColorValues::UNKNOWN,
    };
}

fn calculate_robot_distance(program: Vec<ColorValues>) -> Pair<i32, ColorValues> {
    let base = Pair {
        first: 0,
        second: ColorValues::R,
    };
    program.into_iter().fold(base, |acc, next_color| {
        let curr = acc.second;

        let distance_to_next = calculate_distance_to_next(curr, next_color);
        Pair {
            first: distance_to_next + acc.first,
            second: next_color,
        }
    })
}

fn part_2() {
    let line = read_input("src/day2/input/real.txt");
    let mut list_of_color_values = line
        .chars()
        .map(|letter| char_to_color_values(letter))
        .collect::<Vec<ColorValues>>();

    let sorter = |a: &ColorValues, b: &ColorValues| (*b as i32).cmp(&(*a as i32));
    let last_sorter = |a: &ColorValues, b: &ColorValues| match [*a, *b] {
        [ColorValues::R, ColorValues::R] | [_, ColorValues::R] | [ColorValues::R, _] => {
            std::cmp::Ordering::Less
        }
        _ => std::cmp::Ordering::Equal,
    };
    // sorting works if we do it with a list of color values
    list_of_color_values.sort_by(sorter);
    list_of_color_values.sort_by(last_sorter);
    let result = calculate_robot_distance(list_of_color_values.clone());
    println!(
        "Would travel a total distance of {} sorted {:?}",
        result.first,
        list_of_color_values
            .iter()
            .map(|color| { (color.to_owned() as i32).to_string() })
            .collect::<String>()
    );
}

fn calculate_distance_to_next(current: ColorValues, next: ColorValues) -> i32 {
    let diff = (current as i32) - (next as i32);

    return match diff {
        ..=-1 => diff.abs(),
        _ => (-diff) + 6,
    };
}
