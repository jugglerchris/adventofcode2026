use adventofcode2026::{Grid, Vec2};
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

#[derive(Copy, Clone, Debug, Hash, PartialEq, Eq)]
enum Square {
    Path,
    Crystal,
    Robot,
    Shelter,
}

type Maze = Grid<Square>;
type Data = Vec<Maze>;

fn parse_input(input: &str) -> Data {
    use Square::*;
    input.split("\n\n")
        .map(|s| Grid::from_str(s, |c| match c {
            '#' => Crystal,
            '.' => Path,
            '@' => Robot,
            'S' => Shelter,
            _ => panic!("Unexpected character {c}"),
        }))
        .collect()
}

timeit!{
fn part1(data: &Data) -> usize {
    let mut result = 1;
    use Square::*;
    for maze in data {
        let mut maze_score = 0;
        for (x, y) in maze.iter_type(Robot) {
            let dist = maze.find_path_pred(Vec2(x, y), |_, _, sq| sq == Shelter, |sq| sq != Crystal).unwrap();
            maze_score += dbg!(dist);

        }
        result *= maze_score;
    }
    result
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
