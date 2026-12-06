#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::{HashMap, HashSet};

#[derive(Clone)]
struct Data {
    wires: HashMap<u16, HashSet<u16>>,
}

impl Data {
    fn remove(&mut self, id: u16) {
        let removed = self.wires.remove(&id).unwrap();
        for k in removed {
            if let Some(s) = self.wires.get_mut(&k) {
                s.remove(&id);
            }
        }
    }
}

fn parse_input(input: &str) -> Data {
    let mut wires: HashMap<u16, HashSet<u16>> = HashMap::new();

    for line in input.lines() {
        let (src_s, dests) = line.split_once('-').unwrap();
        let src: u16 = src_s.parse().unwrap();
        for dest_s in dests.split(',') {
            let dest: u16 = dest_s.parse().unwrap();
            wires.entry(src)
                .or_default()
                .insert(dest);
            wires.entry(dest)
                .or_default()
                .insert(src);
        }
    }

    Data { wires }
}

timeit!{
fn part1(data: &Data) -> u16 {
    let mut working = data.clone();

    while working.wires.len() > 1 {
        let to_remove = working.wires
            .iter()
            .filter(|p| p.1.len() < 4)
            .map(|p| *p.0)
            .collect::<Vec<u16>>();
        for id in to_remove {
            working.remove(id);
        }
    }
    assert_eq!(working.wires.len(), 1);
    *working.wires.iter().next().unwrap().0
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), 6);
    //assert_eq!(part2(&data), 0);
}

fn main() -> std::io::Result<()>{
    let input = get_input(6)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
