use adventofcode2026::Vec2;
#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::HashMap;

type Coord = i64;

#[derive(Clone, Debug)]
enum Insn {
    At(Vec2<Coord>),
    Rel(String, Vec2<Coord>),
    Between(String, String),
}

#[derive(Debug, Clone)]
struct Rule {
    name: String,
    insn: Insn,
}

type Data = Vec<Rule>;

regex_parser!(doparse: Rule {
    AT = r#"(\w+) is at (\d+),(\d+)"# => |name: String, x: Coord, y: Coord| Rule {
        name, insn: Insn::At(Vec2(x, y))
    },
    REL = r#"(\w+) is ([-+]\d+),([-+]\d+) from (\w+)"# =>
        |name: String, x: Coord, y: Coord, other: String| Rule {
            name, insn: Insn::Rel(other, Vec2(x, y)),
        },
    BETWEEN = r#"(\w+) is between (\w+) and (\w+)"# => |name: String, a: String, b: String| Rule  {
        name,
        insn: Insn::Between(a, b),
    }
});


fn parse_input(input: &str) -> Data {
    parse_lines(input)
}

timeit!{
fn part1(data: &Data) -> Vec2<Coord> {
    let mut rules: HashMap<String, Insn> = HashMap::new();
    for Rule { name, insn } in data.iter().cloned() {
        rules.insert(name, insn);
    }
    // Remove mut
    let rules = rules;
    let mut known: HashMap<&str, Vec2<Coord>> = HashMap::new();
    let mut queue = vec!["SHOVEL"];
    while let Some(name) = queue.last() {
        if known.contains_key(name) {
            queue.pop();
            continue;
        }
        match rules.get(*name).unwrap() {
            Insn::At(vec2) => {
                known.insert(*name, *vec2);
                queue.pop();
            }
            Insn::Rel(other, offset) => {
                if let Some(v) = known.get(other.as_str()) {
                    known.insert(*name, *v + *offset);
                    queue.pop();
                } else {
                    queue.push(other);
                }
            }
            Insn::Between(a, b) => {
                match (known.get(a.as_str()), known.get(b.as_str())) {
                    (Some(v1), Some(v2)) => {
                        let v = (*v1 + *v2) / 2;
                        known.insert(*name, v);
                        queue.pop();
                    }
                    (None, None) => {
                        queue.push(&a);
                        queue.push(&b);
                    }
                    (Some(_), None) => {
                        queue.push(&b);
                    }
                    (None, Some(_)) => {
                        queue.push(&a);
                    }
                }
            }
        }
    }
    *known.get("SHOVEL").unwrap()
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), Vec2(10185,13797));
    //assert_eq!(part2(&data), 0);
}

fn main() -> std::io::Result<()>{
    let input = get_input(7)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
