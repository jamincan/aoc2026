use std::collections::HashMap;

use arrayvec::ArrayVec;

type Point = (i16, i16);

pub fn part1(input: &str) -> u16 {
    let mut lights = parse_lights(input);

    // remove all lights in outer ring
    let mut ring: HashMap<_, _> = lights.extract_if(|_, adj| adj.len() < 4).collect();
    while lights.len() > 1 {
        // remove all lights connected to the current outer ring
        let mut next = HashMap::new();
        for id in ring.values().flat_map(|adj| adj.iter()) {
            if let Some(adj) = lights.remove(id) {
                next.insert(*id, adj);
            }
        }
        assert!(!next.is_empty());
        ring = next;
    }
    *lights
        .keys()
        .next()
        .expect("there should be one left if puzzle input is valid")
}

pub fn part2(input: &str) -> String {
    let (x, y) = locate_light(input, [(47, 30), (29, 59), (56, 35)], 2026);
    format!("{x},{y}")
}

/// anchors[N] are intended coordinates for light N+1.
fn locate_light(input: &str, anchors: [Point; 3], target: u16) -> Point {
    let lights = parse_lights(input);

    // find corners by selecting lights with only 2 connections
    let corners: Vec<_> = lights
        .iter()
        .filter(|(_, adj)| adj.len() == 2)
        .map(|(id, _)| *id)
        .collect();
    let a = corners[0];
    let a_dist = get_distances(a, &lights);
    // find corner b by finding the nearest corner - distance is the side length
    let (b, side_len) = corners[1..]
        .iter()
        .map(|id| (*id, a_dist[id]))
        .min_by_key(|(_, dist)| *dist)
        .unwrap();
    let b_dist = get_distances(b, &lights);
    // putting a at (0, 0) and b(side_len, 0); given that:
    // da = column + row
    // db = (side_len - col) + row
    // given that, can calculate col and row from da and db
    let coord = |id| {
        let (da, db) = (a_dist[&id], b_dist[&id]);
        ((da - db + side_len) / 2, (da + db - side_len) / 2)
    };

    // try all eight transforms until all 3 lights fall on the correct coordinate
    let transforms: [fn(Point) -> Point; 8] = [
        // rotations
        |(x, y)| (x, y),
        |(x, y)| (-y, x),
        |(x, y)| (-x, -y),
        |(x, y)| (y, -x),
        // mirrors
        |(x, y)| (-x, y),
        |(x, y)| (x, -y),
        |(x, y)| (y, x),
        |(x, y)| (-y, -x),
    ];
    // get coordinates for lights 1, 2, and 3
    let (l1, l2, l3) = (coord(1), coord(2), coord(3));
    for transform in transforms {
        // tranform light 1 and then determine what shift dx, dy is
        // needed to align it to its anchor point.
        let t1 = transform(l1);
        let (dx, dy) = (anchors[0].0 - t1.0, anchors[0].1 - t1.1);

        // now test light 2 and 3 with the same transform and shift
        let place = |p: Point| {
            let (x, y) = transform(p);
            (x + dx, y + dy)
        };
        if place(l2) == anchors[1] && place(l3) == anchors[2] {
            // all lights are on the right coordinates, so we can
            // apply the same shift to the target light to get its coord
            return place(coord(target));
        }
    }

    panic!("no solution found");
}

fn get_distances(from: u16, lights: &HashMap<u16, ArrayVec<u16, 4>>) -> HashMap<u16, i16> {
    let mut distances = HashMap::new();
    distances.insert(from, 0); // first light is 0 from itself

    let mut current: Vec<_> = vec![from];
    let mut next = Vec::new();
    let mut distance = 1;
    while !current.is_empty() {
        next.clear();
        for id in &current {
            let adj = &lights[id];
            for a in adj {
                if distances.contains_key(a) {
                    continue;
                };
                distances.insert(*a, distance);
                next.push(*a);
            }
        }
        distance += 1;
        std::mem::swap(&mut current, &mut next);
    }
    distances
}

fn parse_lights(input: &str) -> HashMap<u16, ArrayVec<u16, 4>> {
    let mut lights: HashMap<u16, ArrayVec<u16, 4>> = HashMap::new();
    for line in input.lines() {
        let (id, rest) = line
            .split_once('-')
            .expect("each light should have at least one connection listed");
        let id = id.parse().expect("each id should fit in u16");

        // add lights to ids connections and vice versa
        // attempts to lookup and built id entry outside loop ended up slower
        for other in rest.split(',') {
            let other: u16 = other.parse().expect("each id should fit in u16");
            let adjacent = lights.entry(id).or_default();
            if adjacent.contains(&other) {
                continue; // can fully skip as ids are always added as pairs
            };
            adjacent.push(other);
            lights.entry(other).or_default().push(id);
        }
    }
    lights
}

#[cfg(test)]
mod tests {
    use super::{locate_light, part1};
    use indoc::indoc;

    // Example from the puzzle text.

    // Unfolds into:
    //
    // 4--9--2
    // |  |  |
    // 1--6--5
    // |  |  |
    // 3--8--7
    const MANUAL: &str = indoc! {"
        7-8
        6-9,8
        1-4,6
        5-7,6,2
        9-2,4
        3-1
        8-3
    "};

    #[test]
    fn part1_example() {
        assert_eq!(part1(MANUAL), 6);
    }

    // Part 1 cases not in the puzzle text.

    #[test]
    fn part1_connections_are_not_directional() {
        // The same twelve wires as MANUAL, each written from its other end, with the lines in a
        // different order. Here the middle light, 6, is listed against three of its neighbours
        // rather than two.
        let manual = indoc! {"
            8-7,6,3
            4-1
            9-6,2,4
            7-5
            6-1,5
            2-5
            1-3
        "};
        assert_eq!(part1(manual), 6);
    }

    #[test]
    fn part1_larger_grid_with_scattered_ids() {
        // As in the real input, IDs have gaps and differing widths, each wire is listed once, and
        // some lights (including the middle one, 42) never start a line.
        //
        //   17--204----9---88---130
        //    |    |    |    |     |
        //   61----3--512---45--1000
        //    |    |    |    |     |
        //   72--390---42---11---256
        //    |    |    |    |     |
        //    5--808--150---27---999
        //    |    |    |    |     |
        //   64---33--700----2----19
        let manual = indoc! {"
            390-72,42,3,808
            2-700,19,27
            88-9,130,45
            999-27,256,19
            61-17,3,72
            150-808,27,42,700
            204-17,9,3
            1000-45,130,256
            33-64,700,808
            512-3,45,9,42
            5-72,808,64
            11-42,256,45,27
        "};
        assert_eq!(part1(manual), 42);
    }

    #[test]
    fn part1_windows_line_endings() {
        // Some of the puzzle input files in this repo are saved with \r\n line endings.
        assert_eq!(part1(&MANUAL.replace('\n', "\r\n")), 6);
    }

    // Part 2 example from the puzzle text.

    // Where the puzzle text puts lights 1, 2 and 3 of MANUAL.
    const MANUAL_ANCHORS: [(i16, i16); 3] = [(11, 20), (10, 22), (12, 20)];

    #[test]
    fn part2_example() {
        assert_eq!(locate_light(MANUAL, MANUAL_ANCHORS, 7), (12, 22));
    }

    // Part 2 cases not in the puzzle text.

    #[test]
    fn part2_example_every_light() {
        // With those anchors MANUAL ends up laid out as below, x across and y down. This is the
        // puzzle's drawing flipped along its diagonal.
        //
        //        x=10  11  12
        //   y=20    4---1---3
        //           |   |   |
        //   y=21    9---6---8
        //           |   |   |
        //   y=22    2---5---7
        let lights = [
            (4, (10, 20)),
            (1, (11, 20)),
            (3, (12, 20)),
            (9, (10, 21)),
            (6, (11, 21)),
            (8, (12, 21)),
            (2, (10, 22)),
            (5, (11, 22)),
            (7, (12, 22)),
        ];
        for (light, coordinates) in lights {
            assert_eq!(
                locate_light(MANUAL, MANUAL_ANCHORS, light),
                coordinates,
                "light: {light}"
            );
        }
    }

    #[test]
    fn part2_example_in_every_orientation() {
        // MANUAL has four rotations, each with a mirror image. All eight keep the middle light, 6,
        // at 11,21 here; only the anchors say which one is wanted.
        // (coordinates for lights 1, 2 and 3, resulting coordinates of light 7)
        let orientations = [
            // as drawn in the puzzle text, then turned a quarter turn at a time
            ([(10, 21), (12, 20), (10, 22)], (12, 22)),
            ([(11, 20), (12, 22), (10, 20)], (10, 22)),
            ([(12, 21), (10, 22), (12, 20)], (10, 20)),
            ([(11, 22), (10, 20), (12, 22)], (12, 20)),
            // the mirror images; the third is the puzzle text's example
            ([(12, 21), (10, 20), (12, 22)], (10, 22)),
            ([(10, 21), (12, 22), (10, 20)], (12, 20)),
            ([(11, 20), (10, 22), (12, 20)], (12, 22)),
            ([(11, 22), (12, 20), (10, 22)], (10, 20)),
        ];
        for (anchors, coordinates) in orientations {
            assert_eq!(
                locate_light(MANUAL, anchors, 7),
                coordinates,
                "anchors: {anchors:?}"
            );
        }
    }

    // As in the real input, lights 1, 2 and 3 aren't connected to each other, and some lights
    // (including 1 and 2026) never start a line. Unfolds into:
    //
    //   310---45--2026----7---88
    //     |    |     |    |    |
    //    12----1---600---93--404
    //     |    |     |    |    |
    //   150---71----42----3---29
    //     |    |     |    |    |
    //     5--808----19--260----2
    //     |    |     |    |    |
    //    64--999---700---33-1000
    const LARGER_MANUAL: &str = indoc! {"
        71-150,42,1,808
        2-260,29,1000
        7-2026,88,93
        999-64,700,808
        12-310,1,150
        19-808,260,42,700
        45-310,2026,1
        404-93,88,29
        33-700,1000,260
        600-1,93,2026,42
        5-150,808,64
        3-42,29,93,260
    "};

    #[test]
    fn part2_larger_grid_rotated() {
        // The drawing above turned a quarter turn clockwise, which puts 64 top left and 310 top
        // right, with light 1 at 30,40.
        let anchors = [(30, 40), (28, 43), (29, 42)];
        let lights = [
            (2026, (31, 41)),
            (88, (31, 43)),
            (64, (27, 39)),
            (404, (30, 43)),
            (42, (29, 41)),
        ];
        for (light, coordinates) in lights {
            assert_eq!(
                locate_light(LARGER_MANUAL, anchors, light),
                coordinates,
                "light: {light}"
            );
        }
    }

    #[test]
    fn part2_larger_grid_mirrored() {
        // The drawing above mirrored left to right, which puts 88 top left and 310 top right,
        // again with light 1 at 30,40.
        let anchors = [(30, 40), (27, 42), (28, 41)];
        let lights = [
            (2026, (29, 39)),
            (88, (27, 39)),
            (64, (31, 43)),
            (404, (27, 40)),
            (42, (29, 41)),
        ];
        for (light, coordinates) in lights {
            assert_eq!(
                locate_light(LARGER_MANUAL, anchors, light),
                coordinates,
                "light: {light}"
            );
        }
    }

    #[test]
    fn part2_windows_line_endings() {
        // Some of the puzzle input files in this repo are saved with \r\n line endings.
        let manual = MANUAL.replace('\n', "\r\n");
        assert_eq!(locate_light(&manual, MANUAL_ANCHORS, 7), (12, 22));
    }
}
