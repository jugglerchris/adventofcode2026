use adventofcode2026::{Grid, Vec2};
#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,timeit,graph_search};
#[allow(unused)]
use std::collections::{HashMap,HashSet};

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
    use Square::*;
    let mut result = 1;
    for maze in data {
        let robots = maze.iter_type(Robot).collect::<Vec<(usize, usize)>>();
        let shelters: HashSet<(usize, usize)> = maze.iter_type(Shelter).collect();
        let mut shelter_dist: HashMap<(usize, usize), usize> = HashMap::new();
        for shelter in &shelters {
            shelter_dist.extend(maze.flood_fill_dist(shelter.0, shelter.1, |sq| sq != Crystal));
        }
        result *= dbg!(graph_search(robots,
            |pos| pos.iter().all(|p| shelters.contains(p)),
            |pos| {
                let mut next_pos = Vec::new();
                for m in &[
                    |m: (usize, usize)| (m.0, m.1-1),
                    |m: (usize, usize)| (m.0, m.1+1),
                    |m: (usize, usize)| (m.0-1, m.1),
                    |m: (usize, usize)| (m.0+1, m.1),
                ] {
                    let mut newpos = Vec::new();
                    for onepos in pos {
                        let n = m(*onepos);
                        if maze.get(n.0, n.1) != Crystal {
                            newpos.push(n);
                        } else {
                            newpos.push(*onepos);
                        }
                    }
                    next_pos.push(newpos);
                }
                next_pos
            },
            |pos| {
                pos.iter()
                    .map(|p| *shelter_dist.get(p).unwrap())
                    .max()
                    .unwrap()
            })).unwrap()
    }
    result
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

    assert_eq!(part1(&data), 48384);
    assert_eq!(part2(&data), 21*16*34);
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
