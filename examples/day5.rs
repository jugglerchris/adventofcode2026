#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::HashMap;
use std::collections::HashSet;


type Num = u64;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Button {
    Append(Num),
    Mult(Num),
    Div(Num),
    Repl(Num, Num),
    Oct,
    Bcksp,
}

impl Button {
    fn run(&self, value: Num) -> Num {
        match *self {
            Button::Append(n) => value * 10 + n,
            Button::Mult(n) => value * n,
            Button::Div(n) => value / n,
            Button::Repl(f, t) => {
                let value_s = format!("{value}");
                let new_val = value_s.replace(&format!("{f}"), &format!("{t}"));
                new_val.parse().unwrap()
            }
            Button::Oct => {
                let value_oct = format!("{value:o}");
                value_oct.parse().unwrap()
            }
            Button::Bcksp => value / 10,
        }
    }
    fn run_checked(&self, value: Num) -> Option<Num> {
        let newval = self.run(value);
        if newval > 9999 {
            None
        } else {
            Some(newval)
        }
    }
}

regex_parser!(doparse: Button {
    APPEND = r#"\[(\d)\]"# => |count: Num| Button::Append(count),
    MULT = r#"\[\*(\d)\]"# => |count: Num| Button::Mult(count),
    DIV = r#"\[/(\d)\]"# => |count: Num| Button::Div(count),
    REPL = r#"\[(\d)->(\d)\]"# => |from: Num, to: Num| Button::Repl(from, to),
    OCT = r#"\[oct\]"# => | | Button::Oct,
    BCKSP = r#"\[bksp\]"# => | | Button::Bcksp
});

type Data = Vec<Button>;
fn parse_input(input: &str) -> Data {
    input.split_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

timeit!{
fn part1(data: &Data) -> Num {
    let mut reachable: HashSet<Num> = HashSet::new();

    let mut cur: HashSet<Num> = [0].into();
    for _step in 0..3 {
        let mut new_numbers = HashSet::new();
        for old in cur.into_iter() {
            for op in data {
                let new_num = op.run(old);
                new_numbers.insert(new_num);
                reachable.insert(new_num);
            }
        }
        cur = new_numbers;
    }

    reachable.into_iter().sum()
}}
timeit!{
fn part2(data: &Data) -> Num {
    let mut reachable: HashSet<Num> = HashSet::new();

    let mut cur: HashSet<Num> = [0].into();
    loop {
        let mut seen_new = false;
        let mut new_numbers = HashSet::new();
        for old in cur.into_iter() {
            for op in data {
                if let Some(new_num) = op.run_checked(old) {
                    new_numbers.insert(new_num);
                    if reachable.insert(new_num) {
                        seen_new = true;
                    }
                }
            }
        }
        if !seen_new {
            break;
        }
        cur = new_numbers;
    }

    reachable.into_iter().sum()
}}

#[test]
fn test() {
    let tests = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), 4268);
    assert_eq!(part2(&data), 35332647);
}

fn main() -> std::io::Result<()>{
    let input = get_input(5)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
