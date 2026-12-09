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
    // Extra rule: a Between(b, c) => c Extrap(a, b)
    Extrap(String, String),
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

fn find_by_name(data: &Data, name: &'static str) -> Vec2<Coord> {
    let mut rules: HashMap<String, Vec<Insn>> = HashMap::new();
    for Rule { name, insn } in data.iter().cloned() {
        rules.entry(name.clone())
            .or_default()
            .push(insn.clone());
        // Add extra rules for the end points of Between if needed
        match &insn {
            Insn::Between(a, b) => {
                rules.entry(a.clone())
                    .or_default()
                    .push(Insn::Extrap(b.clone(), name.clone()));
                rules.entry(b.clone())
                    .or_default()
                    .push(Insn::Extrap(a.clone(), name));
            }
            Insn::Rel(other, offs) => {
                rules.entry(other.clone())
                    .or_default()
                    .push(Insn::Rel(name, -*offs));
            }
            _ => (),
        }
    }
    // Remove mut
    let rules = rules;
    let mut known: HashMap<&str, Vec2<Coord>> = HashMap::new();
    let mut queue = vec![name];

    fn add_to_queue<'q, 'o: 'q>(q: &mut Vec<&'q str>, name: &'o str, progressed: &mut bool) {
        if q.iter().find(|s| **s == name).is_none() {
            eprintln!(" Adding {name} to queue");
            q.push(name);
            *progressed = true;
        }
    }
    while let Some(name) = queue.last() {
        let mut progressed = false;
        let name = *name;
        if known.contains_key(name) {
            queue.pop();
            continue;
        }
        eprintln!("Trying to find {name}");
        for rule in rules.get(name).unwrap() {
            eprintln!(" Considering rule {rule:?}");
            match rule {
                Insn::At(vec2) => {
                    known.insert(name, *vec2);
                    progressed = true;
                }
                Insn::Rel(other, offset) => {
                    if let Some(v) = known.get(other.as_str()) {
                        known.insert(name, *v + *offset);
                        progressed = true;
                    } else {
                        add_to_queue(&mut queue, other, &mut progressed);
                    }
                }
                Insn::Between(a, b) => {
                    match (known.get(a.as_str()), known.get(b.as_str())) {
                        (Some(v1), Some(v2)) => {
                            let v = (*v1 + *v2) / 2;
                            known.insert(name, v);
                            progressed = true;
                        }
                        (None, None) => {
                            add_to_queue(&mut queue, a, &mut progressed);
                            add_to_queue(&mut queue, b, &mut progressed);
                        }
                        (Some(_), None) => {
                            add_to_queue(&mut queue, b, &mut progressed);
                        }
                        (None, Some(_)) => {
                            add_to_queue(&mut queue, a, &mut progressed);
                        }
                    }
                }
                Insn::Extrap(a, b) => {
                    match (known.get(a.as_str()), known.get(b.as_str())) {
                        (Some(v1), Some(v2)) => {
                            let v = *v2 + *v2 - *v1;
                            known.insert(name, v);
                            progressed = true;
                        }
                        (None, None) => {
                            add_to_queue(&mut queue, a, &mut progressed);
                            add_to_queue(&mut queue, b, &mut progressed);
                        }
                        (Some(_), None) => {
                            add_to_queue(&mut queue, b, &mut progressed);
                        }
                        (None, Some(_)) => {
                            add_to_queue(&mut queue, a, &mut progressed);
                        }
                    }
                }
            }
        }
        if !progressed {
            // No luck with the current item - rotate the queue and try again.
            queue.rotate_right(1);
        }
    }
    *known.get(name).unwrap()
}

timeit!{
fn part1(data: &Data) -> Vec2<Coord> {
    find_by_name(data, "SHOVEL")
}}
timeit!{
fn part2(data: &Data, name: &str) -> Vec2<Coord> {
    let mut solver = adventofcode2026::solver::EquationSolver::<i64>::new();
    solver.add_variable(&format!("{name}x"));
    solver.add_variable(&format!("{name}y"));
    for rule in data {
        match &rule.insn {
            Insn::At(loc) => {
                let mut name = rule.name.clone();
                name.push('x');
                solver.add_equation(loc.0, &[(1, name.as_str())]);
                let _ = name.pop();
                name.push('y');
                solver.add_equation(loc.1, &[(1, name.as_str())]);
            }
            Insn::Rel(other, loc) => {
                // this = other + loc
                // => this - other = loc
                let mut name = rule.name.clone();
                let mut othername = other.clone();
                name.push('x');
                othername.push('x');
                solver.add_equation(loc.0, &[(1, name.as_str()), (-1, othername.as_str())]);
                let _ = name.pop();
                let _ = othername.pop();
                name.push('y');
                othername.push('y');
                solver.add_equation(loc.1, &[(1, name.as_str()), (-1, othername.as_str())]);
            }
            Insn::Between(a, b) => {
                // this = (a + b) / 2
                // => a + b - 2*this = 0
                let mut aname = a.clone();
                let mut bname = b.clone();
                let mut name = rule.name.clone();
                aname.push('x');
                bname.push('x');
                name.push('x');
                solver.add_equation(0, &[(1, aname.as_str()), (1, bname.as_str()), (-2, name.as_str())]);
                let _ = aname.pop();
                let _ = bname.pop();
                let _ = name.pop();
                aname.push('y');
                bname.push('y');
                name.push('y');
                solver.add_equation(0, &[(1, aname.as_str()), (1, bname.as_str()), (-2, name.as_str())]);
            }
            Insn::Extrap(_, _) => unreachable!(),
        }
    }
    let x = solver.solve_for(&format!("{name}x"));
    let y = solver.solve_for(&format!("{name}y"));
    dbg!(&x);
    dbg!(&y);
    Vec2(x.0, y.0)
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
    assert_eq!(part2(&data, "SHOVEL"), Vec2(10185,13797));
}

fn main() -> std::io::Result<()>{
    let input = get_input(7)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data, "X"));

    Ok(())
}
