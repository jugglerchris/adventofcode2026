#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::HashMap;

/*
regex_parser!(doparse: Handful {
    BLUE = r#"\s*(\d+) blue\s*"# => |count: usize| Handful::Blue(count),
    RED = r#"\s*(\d+) red\s*"# => |count: usize| Handful::Red(count),
    GREEN = r#"\s*(\d+) green\s*"# => |count: usize| Handful::Green(count)
});
*/

type Data = Vec<u8>;
fn parse_input(input: &str) -> Data {
    let mut result = Vec::new();
    for c in input.trim().chars() {
        result.push(match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Invalid input {c:?}"),
        });
    }
    result
}

timeit!{
fn part1(data: &Data) -> usize {
    let mut pos = 0usize;
    for d in data {
        loop {
            pos += 1;
            if (pos % 6) == (*d as usize) {
                break;
            }
        }
    }
    pos
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = &[
        ("roygbv", 11usize),
        ("vbgyor", 30),
        ("vvvvvv", 35),
    ];
    for (prog, result) in tests {
        let data = parse_input(prog);

        assert_eq!(part1(&data), *result);
    }
    //assert_eq!(part2(&data), 0);
}

fn main() -> std::io::Result<()>{
    let input = get_input(2)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
