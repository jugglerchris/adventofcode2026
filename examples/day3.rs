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

type Data = Vec<Vec<bool>>;
fn parse_input(input: &str) -> Data {
    let mut result = Vec::new();
    for line in input.lines() {
        let mut lv = Vec::new();
        for c in line.chars() {
            if c == '#' {
                lv.push(true);
            } else {
                lv.push(false);
            }
        }
        result.push(lv);
    }
    result
}

timeit!{
fn part1(data: &Data) -> usize {
    let mut result = 0;
    for y in 0..data.len() {
        for x1 in 0..data[y].len() {
            if data[y][x1] {
                for x2 in (x1+1)..data[y].len() {
                    if data[y][x2] {
                        let dx = x2 - x1;
                        let y2 = y + dx;
                        if y2 < data.len() {
                            let bot = &data[y2];
                            if bot[x1] && bot[x2] {
                                result += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    result
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = &[
        (r#"#...#
.....
.....
.....
#...#
"#, 1),
        (r#".#..#
.....
.....
.#..#
.....
"#, 1),
        (r#".....
.....
.##..
.##..
.....
"#, 1),
        (r#"#.###
.##.#
##.##
.#.#.
.##.#
"#, 1),
        (r#"#..#
.##.
.##.
#..#
"#, 2),
        (r#"#...#
.....
..#.#
.....
#.#.#
"#, 2),
        (r#"#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"#, 2),
        (r#".##..
.##.#
.....
#.##.
..##.
"#, 2),
        (r#"#.#.#
.....
#.#.#
.....
#.#.#
"#, 5),
        (r#"#####
#####
#####
#####
#####
"#, 30),
    ];
    for (test, result) in tests {
        dbg!((test, result));
        let data = parse_input(test);

        assert_eq!(part1(&data), *result);
    }
    //assert_eq!(part2(&data), 0);
}

fn main() -> std::io::Result<()>{
    let input = get_input(3)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
