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

    fn corners(&self) -> Vec<u16> {
        self.wires.iter()
            .filter(|p| p.1.len() == 2)
            .map(|p| *p.0)
            .collect()
    }

    fn dists_from(&self, start: u16) -> HashMap<u16, usize> {
        let mut result = HashMap::new();
        result.insert(start, 0);

        let mut edge = HashSet::new();
        edge.insert(start);
        let mut dist = 1;

        while !edge.is_empty() {
            let mut new_edge = HashSet::new();

            for pt in edge {
                for id in self.wires.get(&pt).unwrap() {
                    if !result.contains_key(id) {
                        new_edge.insert(*id);
                        result.insert(*id, dist);
                    }
                }
            }

            dist += 1;
            edge = new_edge;
        }
        assert_eq!(result.len(), self.wires.len());
        result
    }

    fn ids(&self) -> impl Iterator<Item = u16> {
        self.wires.iter().map(|p| *p.0)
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
fn part2(data: &Data, targets: [(isize, isize); 3], targ: u16) -> (isize, isize) {
    let corners: Vec<u16> = data.corners();
    assert_eq!(corners.len(), 4);

    let top_left = corners[0];
    let tl_dists = data.dists_from(top_left);
    // We can pick any corner that's not the furthest.  If these two corners are equal,
    // that's fine and either will do.
    let top_right = if tl_dists.get(&corners[1]).unwrap() <
                       tl_dists.get(&corners[2]).unwrap() {
        corners[1]
    } else {
        corners[2]
    };
    let tr_dists = data.dists_from(top_right);
    let width = *tl_dists.get(&top_right).unwrap();

    let mut coords: HashMap<u16, (isize, isize)> = Default::default();

    for id in data.ids() {
        let dist_tl = tl_dists.get(&id).unwrap();
        let dist_tr = tr_dists.get(&id).unwrap();
        let y = ((dist_tl + dist_tr) - width) / 2;
        let x = dist_tl - y;
        coords.insert(id, (x as isize, y as isize));
    }
    #[derive(Default)]
    struct Transform {
        swap_xy: bool,
        flip_x: bool,
        flip_y: bool,
        tr_x: isize,
        tr_y: isize,
    }

    impl Transform {
        fn t(&self, c: (isize, isize)) -> (isize, isize) {
            let mut c = if self.swap_xy { (c.1, c.0) } else { c };
            if self.flip_x {
                c.0 = -c.0;
            }
            if self.flip_y {
                c.1 = -c.1;
            }
            c.0 += self.tr_x;
            c.1 += self.tr_y;

            c
        }
    }
    let mut transform: Transform = Default::default();
    let tt1 = targets[0];
    let tt2 = targets[1];
    let tt3 = targets[2];
    let coords1 = *coords.get(&1).unwrap();
    let coords2 = *coords.get(&2).unwrap();
    let coords3 = *coords.get(&3).unwrap();

    // Rely on differences between target coordinates not being at 45 degree angles
    if (coords1.0 - coords2.0).abs() != (targets[0].0 - targets[1].0).abs() {
        transform.swap_xy = true;
    }
    let tc1 = transform.t(coords1);
    let tc2 = transform.t(coords2);
    let tc3 = transform.t(coords3);
    // Now check for mirroring.
    if (tt1.0 - tt2.0) != (tc1.0 - tc2.0) ||
       (tt1.0 - tt3.0) != (tc1.0 - tc3.0) ||
       (tt2.0 - tt3.0) != (tc2.0 - tc3.0) {
        transform.flip_x = true;
    }
    // Now check for mirroring.
    if (tt1.1 - tt2.1) != (tc1.1 - tc2.1) ||
       (tt1.1 - tt3.1) != (tc1.1 - tc3.1) ||
       (tt2.1 - tt3.1) != (tc2.1 - tc3.1) {
        transform.flip_y = true;
    }
    let tc1 = transform.t(coords1);
    transform.tr_x = tt1.0 - tc1.0;
    transform.tr_y = tt1.1 - tc1.1;
    let tc1 = transform.t(coords1);
    let tc2 = transform.t(coords2);
    let tc3 = transform.t(coords3);
    assert_eq!(tc1, tt1);
    assert_eq!(tc2, tt2);
    assert_eq!(tc3, tt3);

    transform.t(*coords.get(&targ).unwrap())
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
    assert_eq!(part2(&data, [(11, 20), (10, 22), (12, 20)], 7), (12,22));
}

fn main() -> std::io::Result<()>{
    let input = get_input(6)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{:?}", part2(&data, [(47, 30), (29, 59), (56, 35)], 2026));

    Ok(())
}
