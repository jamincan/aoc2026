const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

/// return the index position of the colour in the series of waypoints
fn colour_index(colour: char) -> u64 {
    WAYPOINTS
        .iter()
        .position(|&c| c == colour)
        .expect("invalid colour") as u64
}

/// return the distance between two waypoints; the result is always between
/// 1 to 6 with 6 being for situations where `from` and `to` are the same.
fn distance_to_next(from: u64, to: u64) -> u64 {
    (to + 5 - from) % 6 + 1
}

pub fn part1(input: &str) -> u64 {
    let mut position = 0; // start on red
    for target in input.trim().chars().map(colour_index) {
        position += distance_to_next(position % 6, target);
    }
    position
}

pub fn part2(input: &str) -> u64 {
    let mut program: Vec<_> = input.trim().chars().map(colour_index).collect();
    // we always want to pick the furthest move - from red, that's always r, and then v after
    // from v it's always v and then b after, and so on. We therefore can simply sort by distance
    program.sort_unstable_by_key(|colour| std::cmp::Reverse(distance_to_next(0, *colour)));

    let mut position = 0; // start on red
    for target in program {
        position += distance_to_next(position % 6, target);
    }
    position
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};

    #[test]
    fn solution1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn solution2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
