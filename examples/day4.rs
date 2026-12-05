#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::HashMap;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Piece {
    Any,
    C(u8),
}

type Code = Vec<Piece>;

type Data = Vec<Code>;

fn parse_input(input: &str) -> Data {
    use Piece::*;

    input.lines()
        .map(|l| {
            l.trim()
             .chars()
             .map(|c| match c {
                 'r' => C(0),
                 'o' => C(1),
                 'y' => C(2),
                 'g' => C(3),
                 'b' => C(4),
                 'v' => C(5),
                 '?' => Any,
                 _ => panic!("Unknown character {c}"),
             })
            .collect()
        })
        .collect()
}
fn parse_input2(input: &str) -> Code {
    use Piece::*;

    input.trim()
        .chars()
        .flat_map(|c| match c {
            'r' => Some(C(0)),
            'o' => Some(C(1)),
            'y' => Some(C(2)),
            'g' => Some(C(3)),
            'b' => Some(C(4)),
            'v' => Some(C(5)),
            '?' => Some(Any),
            '\n' => None,
            _ => panic!("Unknown character {c}"),
        })
    .collect()
}

fn can_code(code: &Code, l: usize) -> bool {
    use Piece::*;
    let mut seen = vec![None; l];
    for (i, piece) in code.iter().enumerate() {
        let idx = i%l;
        match piece {
            Any => (),
            C(c) => {
                if let Some(seen_c) = seen[idx] {
                    if seen_c != c {
                        return false;
                    }
                } else {
                    seen[idx] = Some(c);
                }
            }
        }
    }
    true
}

fn shortest_code(code: &Code) -> usize {
    for l in 1..=(code.len()-1) {
        if can_code(code, l) {
            return l;
        }
    }
    code.len()
}

timeit!{
fn part1(data: &Data) -> usize {
    data.iter()
        .map(shortest_code)
        .sum::<usize>()
}}
timeit!{
fn part2(data: &Code) -> usize {
    for l in 1..=data.len() {
        if can_code(data, l) {
            return l;
        }
    }
    todo!()
}}

#[test]
fn test() {
    let tests = r#"rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), 16);

    let test2 = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"#;
    let data2 = parse_input2(&test2);
    assert_eq!(part2(&data2), 16);
}

fn main() -> std::io::Result<()>{
    let input = get_input(4)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    let data2 = parse_input2(&input);
    println!("{}", part2(&data2));

    Ok(())
}
