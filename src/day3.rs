struct Forest {
    trees: Vec<bool>,
    width: usize,
    height: usize,
}

impl std::str::FromStr for Forest {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut trees = Vec::with_capacity(input.len());
        let mut width = None;
        let mut height = 0;
        for line in input.lines() {
            height += 1;
            let mut line_width = 0;
            for ch in line.chars() {
                line_width += 1;
                trees.push(ch == '#');
            }
            if *width.get_or_insert(line_width) != line_width {
                return Err("malformed grid widths");
            }
        }
        Ok(Forest {
            trees,
            width: width.unwrap_or(0),
            height,
        })
    }
}

impl std::ops::Index<(usize, usize)> for Forest {
    type Output = bool;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.trees[row * self.width + col]
    }
}

pub fn part1(input: &str) -> u64 {
    let forest: Forest = input.parse().expect("puzzle input should be good");

    let mut squares = 0;
    // Check all trees as top-left's of squares
    for tl_row in 0..forest.height {
        for tl_col in 0..forest.width {
            if !forest[(tl_row, tl_col)] {
                continue;
            }
            // Now find bottom-right by looking at diagonals down and to right
            let max_offset = usize::min(forest.height - tl_row, forest.width - tl_col);
            for offset in 1..max_offset {
                let br = (tl_row + offset, tl_col + offset);
                let bl = (br.0, tl_col);
                let tr = (tl_row, br.1);
                if forest[br] && forest[tr] && forest[bl] {
                    squares += 1;
                }
            }
        }
    }
    squares
}

pub fn part2(input: &str) -> u64 {
    let forest: Forest = input.parse().expect("puzzle input should be good");

    let mut squares = 0;
    // Check all trees as top-left's of squares
    for tl_row in 0..forest.height {
        for tl_col in 0..forest.width {
            if !forest[(tl_row, tl_col)] {
                continue;
            }
            // Now find side vector by searching top-right quadrant which is <= tl_row and > tl_col
            let max_v_row = usize::min(tl_row, forest.width - tl_col - 1);
            for v_row in 0..=max_v_row {
                let max_v_col = usize::min(forest.height - tl_row, forest.width - tl_col - v_row);
                for v_col in 1..max_v_col {
                    let tr = (tl_row - v_row, tl_col + v_col);
                    let bl = (tl_row + v_col, tl_col + v_row);
                    let br = (tr.0 + v_col, tr.1 + v_row);
                    if forest[br] && forest[tr] && forest[bl] {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use indoc::indoc;

    // Examples from the puzzle text.

    #[test]
    fn part1_examples_with_one_square() {
        let maps = [
            indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "},
            indoc! {"
                .#..#
                .....
                .....
                .#..#
                .....
            "},
            indoc! {"
                .....
                .....
                .##..
                .##..
                .....
            "},
            indoc! {"
                #.###
                .##.#
                ##.##
                .#.#.
                .##.#
            "},
        ];
        for map in maps {
            assert_eq!(part1(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn part1_examples_with_two_squares() {
        let maps = [
            indoc! {"
                #..#
                .##.
                .##.
                #..#
            "},
            indoc! {"
                #...#
                .....
                ..#.#
                .....
                #.#.#
            "},
            indoc! {"
                #...#..
                .......
                ..#...#
                .......
                #...#..
                .......
                ..#...#
            "},
            indoc! {"
                .##..
                .##.#
                .....
                #.##.
                ..##.
            "},
        ];
        for map in maps {
            assert_eq!(part1(map), 2, "map:\n{map}");
        }
    }

    #[test]
    fn part1_example_nested_squares() {
        let map = indoc! {"
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        "};
        assert_eq!(part1(map), 5);
    }

    #[test]
    fn part1_example_full_grid() {
        let map = indoc! {"
            #####
            #####
            #####
            #####
            #####
        "};
        assert_eq!(part1(map), 30);
    }

    // Edge cases not in the puzzle text.

    #[test]
    fn part1_no_trees() {
        assert_eq!(part1(""), 0);
        assert_eq!(part1("...\n...\n...\n"), 0);
    }

    #[test]
    fn part1_single_tree_is_not_a_square() {
        assert_eq!(part1("#\n"), 0);
        assert_eq!(part1("...\n.#.\n...\n"), 0);
    }

    #[test]
    fn part1_down_left_diagonal_alone_is_not_a_square() {
        // is_square((0, 1), (1, 0)) is true, but there are no other corners.
        assert_eq!(part1(".#\n#.\n"), 0);
    }

    #[test]
    fn part1_rectangle_is_not_a_square() {
        let map = indoc! {"
            #..#
            ....
            #..#
        "};
        assert_eq!(part1(map), 0);
    }

    #[test]
    fn part1_three_corners_is_not_a_square() {
        let map = indoc! {"
            #.#
            ...
            #..
        "};
        assert_eq!(part1(map), 0);
    }

    // Part 2 examples from the puzzle text.

    #[test]
    fn part2_examples_with_one_square() {
        let maps = [
            indoc! {"
                #...#
                .....
                .....
                .....
                #...#
            "},
            // Side vector (1, 3).
            indoc! {"
                .#...
                ....#
                .....
                #....
                ...#.
            "},
            // Diamond, side vector (2, 2).
            indoc! {"
                ..#..
                .....
                #...#
                .....
                ..#..
            "},
            // Side vector (-2, 4).
            indoc! {"
                ....#..
                .......
                #......
                .......
                ......#
                .......
                ..#....
            "},
        ];
        for map in maps {
            assert_eq!(part2(map), 1, "map:\n{map}");
        }
    }

    #[test]
    fn part2_examples_with_six_squares() {
        let maps = [
            // Four small, the medium diamond, and the large outer square.
            indoc! {"
                #..#..#
                .......
                .......
                #..#..#
                .......
                .......
                #..#..#
            "},
            // The same arrangement, tilted.
            indoc! {"
                ..#....
                ....#..
                .#....#
                ...#...
                #....#.
                ..#....
                ....#..
            "},
        ];
        for map in maps {
            assert_eq!(part2(map), 6, "map:\n{map}");
        }
    }

    #[test]
    fn part2_example_five_squares() {
        // Part 1 counts only 1 square in this map.
        let map = indoc! {"
            #.###
            .##.#
            ##.##
            .#.#.
            .##.#
        "};
        assert_eq!(part2(map), 5);
    }

    #[test]
    fn part2_example_full_grid() {
        let map = indoc! {"
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        "};
        assert_eq!(part2(map), 196);
    }

    // Part 2 edge cases not in the puzzle text.

    #[test]
    fn part2_no_trees() {
        assert_eq!(part2(""), 0);
        assert_eq!(part2("...\n...\n...\n"), 0);
    }

    #[test]
    fn part2_single_tree_is_not_a_square() {
        assert_eq!(part2("#\n"), 0);
    }

    #[test]
    fn part2_smallest_tilted_square() {
        // Side vector (1, 1). Part 1 counts 0 here.
        let map = indoc! {"
            .#.
            #.#
            .#.
        "};
        assert_eq!(part2(map), 1);
    }

    #[test]
    fn part2_rhombus_is_not_a_square() {
        // Sides (0, 5) and (3, 4) are both length 5, but not perpendicular.
        let map = indoc! {"
            #....#....
            ..........
            ..........
            ....#....#
        "};
        assert_eq!(part2(map), 0);
    }

    #[test]
    fn part2_tilted_rectangle_is_not_a_square() {
        // Sides (1, 1) and (2, -2) are perpendicular, but not the same length.
        let map = indoc! {"
            ..#.
            ...#
            #...
            .#..
        "};
        assert_eq!(part2(map), 0);
    }
}
