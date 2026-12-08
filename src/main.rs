/// Declares each day's module and builds SOLUTIONS with its part1 and part2 using
/// inputs from inputs/dayN.txt
macro_rules! days {
    ($($day:ident),* $(,)?) => {
        $(mod $day;)*

        static SOLUTIONS: &[(&str, fn() -> String)] = &[
            $(
                (concat!(stringify!($day), "::part1"),
                 || $day::part1(std::hint::black_box(include_str!(concat!("../inputs/", stringify!($day), ".txt")))).to_string()),
                (concat!(stringify!($day), "::part2"),
                 || $day::part2(std::hint::black_box(include_str!(concat!("../inputs/", stringify!($day), ".txt")))).to_string()),
            )*
        ];
    };
}

days![day1, day2, day3, day4, day5, day6, day7];

fn main() {
    // filter specific days to limit runtime
    let filter = std::env::args().nth(1).unwrap_or_default();
    let filtered_solutions = SOLUTIONS.iter().filter(|(n, _)| n.starts_with(&filter));

    for (name, solution_fn) in filtered_solutions {
        // warm-up solution
        let solution = solution_fn();

        let mut repeats = 0;
        let start = std::time::Instant::now();
        while start.elapsed() < std::time::Duration::from_secs(1) {
            std::hint::black_box(solution_fn());
            repeats += 1;
        }
        let duration = start.elapsed() / repeats;

        println!("{}: {} ({:?})", name, solution, duration);
    }
}
