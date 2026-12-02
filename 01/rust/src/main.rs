use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

use counter::Counter;

const INPUT_PATH: &str = "../input.txt";
#[cfg(test)]
const TEST_INPUT_PATH: &str = "../test_input.txt";

fn parse_file(input_path: &Path) -> io::Result<Vec<u32>> {
    let file = File::open(input_path)?;
    let reader = BufReader::new(file);
    
    let mut inputs: Vec<u32> = Vec::new();

    for line in reader.lines() {
        let line_int: u32 = line?.parse().expect("Not a valid number");
        inputs.push(line_int);
    }

    Ok(inputs)
}

fn aoc01(input_path: &Path) -> (u32, u32) {
    let inputs: Vec<u32> = parse_file(input_path).unwrap();

    let ordered_counter_list = inputs.iter().collect::<Counter<_>>().most_common();

    let part1_output = ordered_counter_list[0].0 * ordered_counter_list[1].0 * ordered_counter_list[2].0;

    let part2_output = ordered_counter_list[ordered_counter_list.len()-1].0 * ordered_counter_list[ordered_counter_list.len()-2].0 * ordered_counter_list[ordered_counter_list.len()-3].0;

    (part1_output, part2_output)
}

fn main() {
    let (part1_output, part2_output) = aoc01(Path::new(INPUT_PATH));

    println!("Part 1 (Three Most Common Multiplied): {}", part1_output);
    println!("Part 2 (Three Least Common Multiplied): {}", part2_output);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_aoc01() {
        let (part1_output, part2_output) = aoc01(Path::new(TEST_INPUT_PATH));

        assert_eq!(part1_output, 30 * 40 * 50);
        assert_eq!(part2_output, 5 * 10 * 20);
    }
}