pub fn part1(input: &str) -> u64 {
    find_instructions(&parse_barcodes(input))
}

pub fn part2(input: &str) -> u64 {
    let barcode = parse_barcodes(input).concat();
    find_instructions(&[&barcode])
}

fn parse_barcodes(input: &str) -> Vec<&[u8]> {
    input
        .as_bytes()
        .split(u8::is_ascii_whitespace)
        .filter(|b| !b.is_empty())
        .collect()
}

fn find_instructions(barcodes: &[&[u8]]) -> u64 {
    let mut instructions = 0;
    'barcode: for barcode in barcodes {
        // starting with one instruction, length n, and trying until full length of barcode
        'lengths: for n in 1..=barcode.len() {
            // only check colours that repeat
            for idx in 0..usize::min(barcode.len() - n, n) {
                // check each position of the instruction
                let mut colour = barcode[idx];
                for current in barcode[idx + n..].iter().step_by(n) {
                    if colour == b'?' {
                        colour = *current
                    } else if *current != b'?' && *current != colour {
                        // colour mismatch, try the next instruction length
                        continue 'lengths;
                    }
                }
            }
            // all positions match, instruction is good
            instructions += n as u64;
            continue 'barcode;
        }
        // went through all barcode lengths with no solution; this shouldn't happen
        panic!(
            "no solution found for barcode '{}'",
            str::from_utf8(barcode).expect("parsed as utf8")
        );
    }
    instructions
}

#[cfg(test)]
mod tests {
    use super::{part1, part2};
    use indoc::indoc;

    // Examples from the puzzle text.

    const INPUT: &str = indoc! {"
        rgbrgbrgbr
        ?rv
        o??v???y
        ??bg?v??
        ??b?????
        ???
    "};

    #[test]
    fn part1_example_total() {
        assert_eq!(part1(INPUT), 16);
    }

    #[test]
    fn part1_example_barcodes() {
        let barcodes = [
            // Instructions `rgb`.
            ("rgbrgbrgbr", 3),
            // Instructions `vr`, which prints `vrv`.
            ("?rv", 2),
            // Instructions `ovyvo`.
            ("o??v???y", 5),
            // Instructions `bvbg`.
            ("??bg?v??", 4),
            // Instructions `b`.
            ("??b?????", 1),
            // Any single colour works, e.g. `r`.
            ("???", 1),
        ];
        for (barcode, instructions) in barcodes {
            assert_eq!(part1(barcode), instructions, "barcode: {barcode}");
        }
    }

    // Part 2 examples from the puzzle text.

    const DOCUMENT: &str = indoc! {"
        rro??
        ?g
        ?g???
        ??r?????
        ??g?
        ??
        yy?v?o
        ???v
        b?g??
        ?y??v?or
        ????r?o
        ??
        ?????
        ?r??v?r
    "};

    // DOCUMENT with its newlines removed, as given in the puzzle text.
    const GIANT_BARCODE: &str =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

    #[test]
    fn part2_example_document() {
        // Instructions `rrovbrgogryybvro`.
        assert_eq!(part2(DOCUMENT), 16);
    }

    #[test]
    fn part2_example_giant_barcode() {
        assert_eq!(part2(GIANT_BARCODE), 16);
    }

    // Part 2 edge cases not in the puzzle text.

    #[test]
    fn part2_lines_are_joined_into_one_barcode() {
        // Joined this is `rgbrgbr`, instructions `rgb`. Part 1 counts 3 + 3 + 1 = 7 here.
        assert_eq!(part2("rgb\nrgb\nr\n"), 3);
    }

    #[test]
    fn part2_windows_line_endings() {
        // The puzzle input files in this repo are saved with \r\n line endings.
        assert_eq!(part2(&DOCUMENT.replace('\n', "\r\n")), 16);
    }
}
