use adventofcode2026::RangeSet;
#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;

type Val = i64;

#[derive(Copy, Clone, PartialEq, Debug)]
enum Cond {
    Lt(Val),
    Gt(Val),
}

impl Cond {
    fn check(&self, acc: Val) -> bool {
        match self {
            Cond::Lt(v) => acc < *v,
            Cond::Gt(v) => acc > *v,
        }
    }

    // Returns (True range, False range)
    fn check_range(&self, r: RangeInclusive<Val>) -> (Option<RangeInclusive<Val>>, Option<RangeInclusive<Val>>) {
        match self {
            Cond::Lt(v) => {
                if *r.end() < *v {
                    // Always true
                    (Some(r), None)
                } else if *r.start() >= *v {
                    // Never true
                    (None, Some(r))
                } else {
                    // Else the range is split
                    (Some(*r.start() ..= v-1),
                     Some(*v..= *r.end()))
                }
            }
            Cond::Gt(v) => {
                if *r.start() > *v {
                    // Always true
                    (Some(r), None)
                } else if *r.end() <= *v {
                    // Never true
                    (None, Some(r))
                } else {
                    // Else the range is split
                    (Some(v+1..=*r.end()),
                     Some(*r.start()..=*v))
                }
            }
        }
    }
}

#[derive(Copy, Clone, PartialEq, Debug)]
enum Insn {
    Add(Val),
    SubFrom(Val),
    AddCond(Val, Cond),
    SubFromCond(Val, Cond),
}

regex_parser!(doparse1: Cond {
    GT = r#"acc > (-?\d+)"# => |v: Val| Cond::Gt(v),
    LT = r#"acc < (-?\d+)"# => |v: Val| Cond::Lt(v)
});

regex_parser!(doparse2: Insn {
    ADDC = r#"acc = acc \+ (-?\d+) if (.*)"# => |v: Val, cond: Cond| Insn::AddCond(v, cond),
    SUBC = r#"acc = (-?\d+) - acc if (.*)"# => |v: Val, cond: Cond| Insn::SubFromCond(v, cond),
    ADD = r#"acc = acc \+ (-?\d+)"# => |v: Val| Insn::Add(v),
    SUB = r#"acc = (-?\d+) - acc"# => |v: Val| Insn::SubFrom(v)
});

#[test]
fn test_parse() {
    assert_eq!("acc > 1".parse(), Ok(Cond::Gt(1)));
    assert_eq!("acc < 1".parse(), Ok(Cond::Lt(1)));
    assert_eq!("acc > -7".parse(), Ok(Cond::Gt(-7)));
    assert_eq!("acc < -7".parse(), Ok(Cond::Lt(-7)));

    assert_eq!("acc = acc + 17".parse(), Ok(Insn::Add(17)));
    assert_eq!("acc = acc + -7".parse(), Ok(Insn::Add(-7)));

    assert_eq!("acc = acc + 17 if acc > 1".parse(), Ok(Insn::AddCond(17, Cond::Gt(1))));
    assert_eq!("acc = -7 - acc if acc < -7".parse(), Ok(Insn::SubFromCond(-7, Cond::Lt(-7))));
}

type Data = Vec<Insn>;
fn parse_input(input: &str) -> Data {
    parse_lines(input)
}

timeit!{
fn part1(data: &Data) -> Val {
    let mut acc = 2026;
    for insn in data {
        match insn {
            Insn::Add(v) => { acc += v; },
            Insn::SubFrom(v) => { acc = v - acc; }
            Insn::AddCond(v, cond) => { if cond.check(acc) { acc += v; } }
            Insn::SubFromCond(v, cond) => { if cond.check(acc) { acc = v - acc; } }
        }
    }
    acc
}}
timeit!{
fn part2(data: &Data) -> usize {
    let mut values = RangeSet::default();
    values.insert(2026);
    for (i, insn) in data.iter().enumerate().rev() {
        let mut new_values = RangeSet::default();
        //eprintln!("insn: {insn:?}, values={}", values.len());
        match insn {
            Insn::Add(v) => {
                for r in values.into_iter_ranges() {
                    let start = r.start() - v;
                    let end = r.end() - v;
                    new_values.insert_range(start..=end);
                }
            }
            Insn::SubFrom(v) => {
                for r in values.into_iter_ranges() {
                    let start = v - r.end();
                    let end = v - r.start();
                    new_values.insert_range(start..=end);
                }
            }
            Insn::AddCond(v, cond) => {
                for r in values.into_iter_ranges() {
                    let prev_range = r.start() - v ..= r.end() - v;
                    let (t_r, _) = cond.check_range(prev_range);
                    if let Some(r) = t_r {
                        new_values.insert_range(r);
                    }
                    let (_, f_r) = cond.check_range(r);
                    if let Some(r) = f_r {
                        new_values.insert_range(r);
                    }
                }
            }
            Insn::SubFromCond(v, cond) => {
                for r in values.into_iter_ranges() {
                    let prev_range = (v - r.end())..=(v - r.start());
                    let (t_r, _) = cond.check_range(prev_range);
                    if let Some(r) = t_r {
                        new_values.insert_range(r);
                    }
                    let (_, f_r) = cond.check_range(r);
                    if let Some(r) = f_r {
                        new_values.insert_range(r);
                    }
                }
            }
        }
        values = new_values;
        println!("Num values at {i}: {} ({} ranges)", values.len(), values.iter_ranges().count());
        /*
        let vv = values.iter_ranges().cloned().collect::<Vec<_>>();
        for v in vv {
            println!("  {}-{}", v.start(), v.end());
        }
        */
    }
    values.len() as usize
}}

#[test]
fn test() {
    let tests = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), 3545);
    assert_eq!(part2(&data), 40);
}

fn main() -> std::io::Result<()>{
    let input = get_input(11)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
