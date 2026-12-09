#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::HashMap;
use std::fmt::Display;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
enum Space {
    Broken,
    Obstruction,
    Vert,
    Horiz,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl Space {
    fn connects_right(&self) -> Option<bool> {
        match self {
            Space::Broken => None,
            Space::Obstruction |
            Space::UpLeft |
            Space::DownLeft |
            Space::Vert => Some(false),
            Space::DownRight |
            Space::UpRight |
            Space::Horiz => Some(true),
        }
    }
    fn connects_left(&self) -> Option<bool> {
        match self {
            Space::Broken => None,
            Space::Obstruction |
            Space::DownRight |
            Space::UpRight |
            Space::Vert => Some(false),
            Space::UpLeft |
            Space::DownLeft |
            Space::Horiz => Some(true),
        }
    }
    fn connects_up(&self) -> Option<bool> {
        match self {
            Space::Broken => None,
            Space::Obstruction |
            Space::DownRight |
            Space::DownLeft |
            Space::Horiz => Some(false),
            Space::UpRight |
            Space::UpLeft |
            Space::Vert => Some(true),
        }
    }
    fn connects_down(&self) -> Option<bool> {
        match self {
            Space::Broken => None,
            Space::Obstruction |
            Space::UpRight |
            Space::UpLeft |
            Space::Horiz => Some(false),
            Space::DownRight |
            Space::DownLeft |
            Space::Vert => Some(true),
        }
    }
}

impl Display for Space {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Space::Broken => '.',
            Space::Obstruction => '#',
            Space::Vert => '|',
            Space::Horiz => '-',
            Space::UpLeft => 'J',
            Space::UpRight => 'L',
            Space::DownLeft => '7',
            Space::DownRight => 'F',
        })
    }
}

type Data = Vec<Vec<Space>>;
fn parse_input(input: &str) -> Data {
    use Space::*;
    input.lines()
        .map(|l| {
            l.chars()
                .map(|c| {
                    match c {
                        '.' => Broken,
                        '#' => Obstruction,
                        '|' => Vert,
                        '-' => Horiz,
                        'F' => DownRight,
                        '7' => DownLeft,
                        'L' => UpRight,
                        'J' => UpLeft,
                        _ => panic!("Unknown char '{c}'"),
                    }
                })
            .collect()
        })
        .collect()
}

fn cost(data: &Data) -> usize {
    let mut result = 0;
    for (y, l) in data.iter().enumerate() {
        for (x, c) in l.iter().cloned().enumerate() {
            let base = match c {
                Space::Broken => 0,
                Space::Obstruction => 0,
                Space::Vert => 2,
                Space::Horiz => 3,
                Space::UpLeft => 13,
                Space::UpRight => 11,
                Space::DownLeft => 7,
                Space::DownRight => 5,
            };
            if base > 0 {
                result += base * (1 + y + 1000*x);
            }
        }
    }
    result
}

fn get_space(data: &Data, x: isize, y: isize) -> Space {
    if x < 0 || y < 0 {
        return Space::Obstruction;
    }
    let x = x as usize;
    let y = y as usize;
    if x >= data[0].len() {
        return Space::Obstruction;
    }
    if y >= data.len() {
        return Space::Obstruction;
    }
    data[y][x]
}

fn print_board(board: &Data) {
    for line in board {
        for sp in line {
            print!("{sp}");
        }
        println!();
    }
}

timeit!{
fn part1(data: &Data) -> usize {
    let mut board = data.clone();
    let height = data.len();
    let width = data[0].len();
    use Space::*;
    loop {
        let mut updated = false;
        for y in 0..height {
            for x in 0..width {
                if board[y][x] == Broken {
                    let con_left = get_space(&board, x as isize - 1, y as isize)
                        .connects_right();
                    let con_right = get_space(&board, x as isize + 1, y as isize)
                        .connects_left();
                    let con_up = get_space(&board, x as isize, y as isize - 1)
                        .connects_down();
                    let con_down = get_space(&board, x as isize, y as isize + 1)
                        .connects_up();
                    if let Some(new_bit) = match (con_left, con_right, con_up, con_down) {
                        (Some(true), Some(true), _, _) |
                        (_, _, Some(false), Some(false)) => Some(Horiz),
                        (Some(false), Some(false), _, _) |
                        (_, _, Some(true), Some(true)) => Some(Vert),
                        (_, Some(false), _, Some(false)) |
                        (Some(true), _, Some(true), _) => Some(UpLeft),
                        (_, Some(false), Some(false), _) |
                        (Some(true), _, _, Some(true)) => Some(DownLeft),
                        (Some(false), _, _, Some(false)) |
                        (_, Some(true), Some(true), _) => Some(UpRight),
                        (_, Some(true), _, Some(true)) |
                        (Some(false), _, Some(false), _) => Some(DownRight),
                        _ => None,
                    } {
                        board[y][x] = new_bit;
                        updated = true;
                    }
                }
            }
        }
        if !updated {
            break;
        }
    }
    //print_board(&board);
    cost(&board)
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = &[
        (290521usize, 662985, r#"...#..
......
F...F.
L..7..
......
...#.."#),
        (50104, 0, r#"F-7
|#|
L-J"#),
        (1853455, 2663193, r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
.........."#),
    ];
    for (answer, answer2, test) in tests {
        let data = parse_input(&test);
        assert_eq!(part1(&data), *answer);
        if *answer2 > 0 {
            assert_eq!(part2(&data), *answer2);
        }
    }
}

fn main() -> std::io::Result<()>{
    let input = get_input(9)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
