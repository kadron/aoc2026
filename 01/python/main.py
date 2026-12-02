from collections import defaultdict
from pathlib import Path

INPUT_PATH: Path = Path("../input.txt")

def most_three_common_mult(counter: dict[int, int]) -> int:
    keys_by_value = sorted(counter, key=lambda k: counter[k], reverse=True)
    return keys_by_value[0] * keys_by_value[1] * keys_by_value[2]

def least_three_common_mult(counter: dict[int, int]) -> int:
    keys_by_value = sorted(counter, key=lambda k: counter[k])
    return keys_by_value[0] * keys_by_value[1] * keys_by_value[2]

def parse_input(file_path: Path) -> dict[int, int]:
    with open(file_path) as fp:
        lines = fp.readlines()

    inputs = [int(line) for line in lines if len(line) > 0]

    counter: dict[int, int] = defaultdict(int)
    for input in inputs:
        counter[input] += 1

    return counter

def main(input_path: Path) -> tuple[int, int]:
    counter: dict[int, int] = parse_input(input_path)

    part1_output = most_three_common_mult(counter)
    part2_output = least_three_common_mult(counter)

    print(f"Part 1 (Most Three Common Multiplied): {part1_output}")
    print(f"Part 2 (Least Three Common Multiplied): {part2_output}")

    return part1_output, part2_output

if __name__ == "__main__":
    main(INPUT_PATH)