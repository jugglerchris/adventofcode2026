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

type Data = Vec<usize>;
fn parse_input(input: &str) -> Data {
    input.lines()
        .map(|s| s.parse().unwrap())
        .collect()
}

timeit!{
fn part1(data: &Data) -> usize {
    let mut counts = Vec::new();
    for &item in data {
        if item >= counts.len() {
            counts.resize(item+1, 0);
        }
        counts[item] += 1;
    }
    let mut tagged: Vec<(usize, usize)> = counts.into_iter().enumerate().collect();
    tagged.sort_by_key(|p| !p.1);
    tagged[0].0 * tagged[1].0 * tagged[2].0
}}
timeit!{
fn part2(data: &Data) -> usize {
    let mut counts = Vec::new();
    for &item in data {
        if item >= counts.len() {
            counts.resize(item+1, 0);
        }
        counts[item] += 1;
    }
    let mut tagged: Vec<(usize, usize)> = counts
        .into_iter()
        .enumerate()
        .filter(|p| p.1 != 0)
        .collect();
    tagged.sort_by_key(|p| p.1);
    tagged[0].0 * tagged[1].0 * tagged[2].0
}}

#[test]
fn test() {
    let tests = r#"57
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
76"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), 186276);
    assert_eq!(part2(&data), 193050);
}

fn main() -> std::io::Result<()>{
    let input = get_input(1)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
