#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,regex_parser,timeit};
#[allow(unused)]
use std::collections::HashMap;

struct Data {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_input(input: &str) -> Data {
    let lines = input.lines().collect::<Vec<_>>();
    let seed = lines[0].split_once(": ").unwrap().1.to_string();
    let start = lines[1].split_once(": ").unwrap().1.parse::<usize>().unwrap();
    let length = lines[2].split_once(": ").unwrap().1.parse::<usize>().unwrap();

    Data {
        seed,
        start,
        length
    }

}

timeit!{
fn part1(data: &Data) -> String {
    let mut v: Vec<u8> = data.seed.as_bytes().into();

    let mut rptr = 0;
    let mut copy_len = 1;
    while v.len() < data.start + data.length {
        for idx in (rptr..rptr+copy_len).rev() {
            v.push(v[idx]);
        }
        rptr += 1;
        copy_len += 1;
    }
    v[data.start-1..data.start-1+data.length]
        .iter()
        .map(|b| *b as char)
        .collect()
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = r#"Seed: abcde
Password start: 60
Password length: 8"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), "dceacbed");
    //assert_eq!(part2(&data), 0);
}

fn main() -> std::io::Result<()>{
    let input = get_input(8)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
