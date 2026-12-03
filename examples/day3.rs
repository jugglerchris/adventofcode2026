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
    let mut points: Vec<(isize, isize)> = Vec::new();
    for (y, lv) in data.iter().enumerate() {
        for (x, b) in lv.iter().cloned().enumerate() {
            if b {
                points.push((x as isize, y as isize));
            }
        }
    }
    let mut result = 0;
    let height = data.len() as isize;
    let width = data[0].len() as isize;
    for (i1, p1) in points.iter().enumerate() {
        for p2 in (points[i1+1..]).iter() {
            // p2 is no higher (y top) than p1, but may be
            // to the left or directly below, in which case we skip it to avoid duplicates.
            if p2.0 <= p1.0 {
                continue;
            }
            let dx = p2.0 - p1.0;
            let dy = p2.1 - p1.1;
            let p3 = (p2.0 - dy, p2.1 + dx);
            let p4 = (p1.0 - dy, p1.1 + dx);
            if p3.0 >= 0 && p3.0 < width &&
               p3.1 >= 0 && p3.1 < height &&
               p4.0 >= 0 && p4.0 < width &&
               p4.1 >= 0 && p4.1 < height &&
               data[p3.1 as usize][p3.0 as usize] &&
               data[p4.1 as usize][p4.0 as usize] {
                   result += 1;
            }
        }
    }

    result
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
    let tests2 = &[
        (r#"#...#
.....
.....
.....
#...#
"#, 1),
        (r#".#...
....#
.....
#....
...#.
"#, 1),
        (r#"..#..
.....
#...#
.....
..#..
"#, 1),
        (r#"....#..
.......
#......
.......
......#
.......
..#....
"#, 1),
        (r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#, 6),
        (r#"..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"#, 6),
        (r#"#.###
.##.#
##.##
.#.#.
.##.#
"#, 5),
        (r#"#######
#######
#######
#######
#######
#######
#######
"#, 196),
    ];
    for (test, result) in tests2 {
        dbg!((test, result));
        let data = parse_input(test);

        assert_eq!(part2(&data), *result);
    }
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
