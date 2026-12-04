use std::collections::HashMap;

fn parse_input(input: &str) -> impl Iterator<Item = u16> {
    input
        .lines()
        .map(|line| line.parse().expect("puzzle input shouldn't be malformed"))
}

pub fn part1(input: &str) -> u64 {
    product_of_ids(ids_by_count(input).into_iter().rev(), 3)
}

pub fn part2(input: &str) -> u64 {
    product_of_ids(ids_by_count(input).into_iter(), 3)
}

/// return the ids ordered by frequency ascended
fn ids_by_count(input: &str) -> Vec<(u16, u64)> {
    let mut counts: HashMap<u16, u64> = HashMap::new();
    for id in parse_input(input) {
        *counts.entry(id).or_default() += 1;
    }
    let mut ids: Vec<_> = counts.into_iter().collect();
    ids.sort_unstable_by_key(|(_, count)| *count);
    ids
}

fn product_of_ids(entries: impl Iterator<Item = (u16, u64)>, count: usize) -> u64 {
    entries
        .into_iter()
        .map(|(id, _)| u64::from(id))
        .take(count)
        .product()
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use indoc::indoc;

    const INPUT: &str = indoc! {"
        57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76
    "};

    #[test]
    fn part1_solution() {
        assert_eq!(part1(INPUT), 186276);
    }

    #[test]
    fn part2_solution() {
        assert_eq!(part2(INPUT), 193050);
    }
}
