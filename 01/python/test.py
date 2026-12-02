import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from main import main

INPUT_PATH = Path("../test_input.txt")


def test_aoc01():
    part1_output, part2_output = main(INPUT_PATH)

    assert part1_output == 30 * 40 * 50
    assert part2_output == 5 * 10 * 20