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
/*
Step 9:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
        ^^^^^^^^^                        vvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde

Step 10:
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
         ^^^^^^^^^^                               vvvvvvvvvv
abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd

abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
60                                                         ^
*/

fn get_char(data: &Data, offs: usize) -> char {
    let mut rptr = 0;
    let mut wptr = data.seed.len();
    while (wptr+rptr) < offs {
        wptr += rptr+1;
        rptr += 1;
    }
    // Offset into the current copy block
    let mut small_offs = offs - wptr;
    loop {
        // Chars at wptr..wptr+rptr come from
        // rptr..rptr, but in reverse.
        let new_offs = rptr + (rptr - small_offs);
        if new_offs < data.seed.len() {
            return data.seed.chars().nth(new_offs).unwrap();
        }
        while wptr > new_offs {
            wptr -= rptr;
            rptr -= 1;
        }
        small_offs = new_offs - wptr;
    }
}

timeit!{
fn part2(data: &Data) -> String {
    let start_offs = data.start + 100000000000000 - 1; // -1 for 0-based offset
    let mut result = String::new();
    for offs in start_offs..start_offs+data.length {
        result.push(get_char(data, offs));
    }
    result
}}

#[test]
fn test() {
    let tests = r#"Seed: abcde
Password start: 60
Password length: 8"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), "dceacbed");
    assert_eq!(part2(&data), "edebcaac");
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
