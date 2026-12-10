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

type Data = ();
fn parse_input(input: &str) -> Data {
}

timeit!{
fn part1(data: &Data) -> usize {
    unimplemented!()
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), 0);
    //assert_eq!(part2(&data), 0);
}

fn main() -> std::io::Result<()>{
    let input = get_input(10)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
