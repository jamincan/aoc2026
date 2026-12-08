use std::collections::HashMap;

type Id = u64; // 6 char IDs can be stored in a u64

fn make_id(name: &str) -> Id {
    assert!(name.len() <= 8, "max length for an id is 8");
    name.bytes().fold(0, |acc, b| (acc << 8) | b as Id)
}

// each relation can be represented by an equation
// A is at 10,20          A = (10, 20)
// B is +5,-8 from A      B = A + (5, -8) or B - A = (5, -8)
// C is between D and E   C - D = E - C or 2C - D - E = (0, 0)
struct Equation {
    terms: Vec<(Id, f64)>,
    constant: (f64, f64),
}

fn parse_pair(input: &str) -> (f64, f64) {
    let (x, y) = input.split_once(',').unwrap();
    let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
    (x, y)
}

fn parse_equations(input: &str) -> Vec<Equation> {
    let mut equations = Vec::new();
    for line in input.lines() {
        let (id, rest) = line.split_once(" is ").unwrap();
        // Point eg. A is at 10, 20 => 1A = (10, 20)
        if let Some(rest) = rest.strip_prefix("at ") {
            let point = parse_pair(rest);
            equations.push(Equation {
                terms: vec![(make_id(id), 1.)],
                constant: point,
            });
            continue;
        }
        // Midpoint eg. A is between B and C => 2A - B - C = (0, 0)
        if let Some(rest) = rest.strip_prefix("between ") {
            let (a, b) = rest.split_once(" and ").unwrap();
            equations.push(Equation {
                terms: vec![(make_id(id), 2.), (make_id(a), -1.), (make_id(b), -1.)],
                constant: (0., 0.),
            });
            continue;
        }
        // Offset eg. B is +5,-8 from A => B - A = (5, -8)
        let (rest, from) = rest.split_once(" from ").unwrap();
        let (dx, dy) = parse_pair(rest);
        equations.push(Equation {
            terms: vec![(make_id(id), 1.), (make_id(from), -1.)],
            constant: (dx, dy),
        });
    }
    equations
}

fn resolve(target: Id, mut equations: Vec<Equation>) -> (f64, f64) {
    let mut used = HashMap::new();

    // starting with the shortest equation
    while let Some(shortest) = equations
        .iter()
        .enumerate()
        .min_by_key(|(_, e)| e.terms.len())
    {
        let Equation {
            mut terms,
            mut constant,
        } = equations.swap_remove(shortest.0);

        if terms.is_empty() {
            continue;
        }
        // divide by the first term's coefficient so that it's normalized
        let (id, coefficient) = terms[0];
        terms[0] = (id, 1.);
        for (_, c) in &mut terms[1..] {
            *c /= coefficient;
        }
        constant = (constant.0 / coefficient, constant.1 / coefficient);

        // go through each other equation refering to eqn with `id` and coefficient k, subtract k*eqn
        let others = used.values_mut().chain(equations.iter_mut());
        for eq in others {
            let Some((idx, (_, k))) = eq
                .terms
                .iter()
                .copied()
                .enumerate()
                .find(|(_, (i, _))| *i == id)
            else {
                continue;
            };
            eq.terms.remove(idx);
            // combine and subtract terms
            for &(i, c) in &terms[1..] {
                if let Some((_, existing)) = eq.terms.iter_mut().find(|(j, _)| *j == i) {
                    *existing -= k * c;
                } else {
                    eq.terms.push((i, -k * c));
                }
            }
            // remove zero terms
            eq.terms.retain(|(_, c)| c.abs() > 1e-9);
            eq.constant.0 = eq.constant.0 - k * constant.0;
            eq.constant.1 = eq.constant.1 - k * constant.1;
        }

        // move equation to used
        used.insert(id, Equation { terms, constant });
    }

    assert!(used.contains_key(&target), "target not found");
    assert_eq!(
        &used[&target].terms[..],
        [(target, 1.)],
        "solution not found for target"
    );
    used[&target].constant
}

pub fn part1(input: &str) -> String {
    let eqs = parse_equations(input);
    let (x, y) = resolve(make_id("SHOVEL"), eqs);
    format!("{x},{y}")
}

pub fn part2(input: &str) -> String {
    let eqs = parse_equations(input);
    let (x, y) = resolve(make_id("X"), eqs);
    format!("{x},{y}")
}

#[cfg(test)]
mod tests {
    use super::part1;
    use indoc::indoc;

    // Example from the puzzle text.

    // B is at 10623,13546, D at 10501,13717 and C at 10410,13777. G and H can't be located, and
    // aren't needed.
    const INSTRUCTIONS: &str = indoc! {"
        A is at 10606,13707
        B is +17,-161 from A
        C is -91,+60 from D
        E is at 10379,13888
        G is +0,-0 from H
        SHOVEL is between F and C
        F is at 9960,13817
        D is between E and B
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(INSTRUCTIONS), "10185,13797");
    }

    #[test]
    fn part1_each_kind_of_instruction() {
        // The puzzle text's descriptions of X, Y and Z, with the SHOVEL standing in for each.
        assert_eq!(part1("SHOVEL is at 123,456"), "123,456");
        assert_eq!(part1("X is at 123,456\nSHOVEL is -2,+8 from X"), "121,464");
        assert_eq!(
            part1("X is at 123,456\nY is -2,+8 from X\nSHOVEL is between X and Y"),
            "122,460"
        );
    }

    // Part 1 cases not in the puzzle text.

    #[test]
    fn part1_offset_signs() {
        let offsets = [
            ("+5,+7", "105,207"),
            ("+5,-7", "105,193"),
            ("-5,+7", "95,207"),
            ("-5,-7", "95,193"),
            ("+0,-0", "100,200"),
            ("-0,+0", "100,200"),
        ];
        for (offset, coordinates) in offsets {
            let instructions = format!("X is at 100,200\nSHOVEL is {offset} from X");
            assert_eq!(part1(&instructions), coordinates, "offset: {offset}");
        }
    }

    #[test]
    fn part1_between_in_either_order() {
        assert_eq!(
            part1("A is at 300,50\nB is at 100,250\nSHOVEL is between A and B"),
            "200,150"
        );
        assert_eq!(
            part1("A is at 300,50\nB is at 100,250\nSHOVEL is between B and A"),
            "200,150"
        );
    }

    #[test]
    fn part1_instructions_in_any_order() {
        // INSTRUCTIONS with its lines reversed.
        let reversed: Vec<&str> = INSTRUCTIONS.lines().rev().collect();
        assert_eq!(part1(&reversed.join("\n")), "10185,13797");
    }

    #[test]
    fn part1_names_that_start_with_other_names() {
        // SH is at 14,26 and SHO at 12,23. The last three lines mention the SHOVEL, or a name
        // starting with it, without saying where the SHOVEL is.
        let instructions = indoc! {"
            SHO is between S and SH
            SH is +4,+6 from S
            SHOVELS is at 1,1
            SHOVEL is +100,-3 from SHO
            S is at 10,20
            A is +1,+1 from SHOVEL
            B is between SHOVEL and S
        "};
        assert_eq!(part1(instructions), "112,20");
    }

    #[test]
    fn part1_unrelated_instructions_that_cannot_be_followed() {
        // As in the real input, some locations that the SHOVEL doesn't depend on are given more
        // than one instruction, or depend on locations that are never described. JUNK has two
        // instructions and neither can be followed; LOST depends on JUNK.
        let instructions = indoc! {"
            JUNK is +3,-4 from NOWHERE
            SHOVEL is between F and C
            JUNK is between F and MISSING
            F is at 9960,13817
            LOST is between JUNK and F
            C is -91,+60 from D
            SPARE is at 1,1
            D is at 10501,13717
        "};
        assert_eq!(part1(instructions), "10185,13797");
    }

    #[test]
    fn part1_windows_line_endings() {
        // Some of the puzzle input files in this repo are saved with \r\n line endings.
        assert_eq!(part1(&INSTRUCTIONS.replace('\n', "\r\n")), "10185,13797");
    }
}
