#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::HashMap;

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
    let mut counts = vec![0usize;6];
    for d in data {
        counts[*d as usize] += 1;
    }
    let mut pos = 0usize;
    if counts[0] > 0 {
        pos += counts[0] * 6;
    }
    let mut idx = 5;
    while idx > 0 {
        if counts[idx] > 0 {
            while pos % 6 != idx {
                pos += 1;
            }
            pos += (counts[idx] - 1) * 6;
        }
        idx -= 1;
    }

    pos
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
    let tests2 = &[
        ("rvvvbg", 33usize),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];
    for (prog, result) in tests2 {
        let data = parse_input(prog);

        assert_eq!(part2(&data), *result);
    }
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
