use adventofcode2026::{Grid, Vec2, graph_fill, graph_search};
#[allow(unused)]
use adventofcode2026::{get_input,parse_lines,timeit};
#[allow(unused)]
use std::collections::HashMap;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
enum Square {
    Wall,
    Path,
}

type RoomId = u8;

struct Room {
    mundane: Grid<Square>,
    recursive: Vec<Vec<RoomId>>,
}

struct Data {
    rooms: HashMap<RoomId, Room>,
}

fn parse_input(input: &str) -> Data {
    let mut rooms = HashMap::new();

    for room_s in input.split("\n\n\n") {
        let parts = room_s.split("\n\n").collect::<Vec<_>>();
        assert_eq!(parts.len(), 3);

        let name_line = parts[0];
        const NAME_PREFIX: &str = r#"Room ""#;
        assert!(name_line.starts_with(NAME_PREFIX));
        let room_id = name_line.as_bytes()[NAME_PREFIX.len()];

        let recursive = parts[1].lines()
            .map(|l| l.as_bytes()
                      .to_vec())
            .collect::<Vec<_>>();

        let mundane = Grid::from_str(parts[2], |c| match c {
            '#' => Square::Wall,
            '.' => Square::Path,
            _ => panic!("Invalid character {c}"),
        });

        rooms.insert(room_id, Room {
            mundane,
            recursive,
        });
    }

    Data { rooms }
}

timeit!{
fn part1(data: &Data) -> usize {
    let side_len = data.rooms.get(&b'T').unwrap().recursive.len();
    let midpoint = side_len/2;

    let points = [
        Vec2(0, midpoint),
        Vec2(side_len-1, midpoint),
        Vec2(midpoint, 0),
        Vec2(midpoint, side_len-1),
    ];

    type Pos = Vec2<usize>;
    // Map of edge points linked to different edge points with distances
    type RoomData = HashMap<Pos, Vec<(Pos, usize)>>;
    type LevelData = HashMap<RoomId, RoomData>;
    // Map from (room id, start_point) -> vec![(end_point, cost)]
    let mut base_dists: LevelData = HashMap::new();

    for (id, room) in data.rooms.iter() {
        let mut room_data: RoomData = HashMap::new();
        for (i, p1) in points.iter().cloned().enumerate() {
            for &p2 in &points[i+1..] {
                if let Some(d) = room.mundane.find_path(p1, p2, |sq| sq == Square::Path) {
                    //eprintln!("Room {}: {p1}->{p2} {d}", *id as char);
                    room_data.entry(p1)
                        .or_default()
                        .push((p2, d));
                    room_data.entry(p2)
                        .or_default()
                        .push((p1, d));
                }
            }
        }
        base_dists.insert(*id, room_data);
    }
    //eprintln!("After base step: {} starting points", base_dists.len());
    let mut dists = vec![base_dists];
    // We've done the base case.  Now recurse back upwards.
    let mut inner_big_len = 1;
    //let only_edges = |_: &((usize, usize), usize)| true;
    for depth in 1..=9 {
        inner_big_len *= side_len;
        let only_edges = move |p: &((usize, usize), usize)| {
            p.0.0 == 0 || p.0.0 == side_len*inner_big_len-1 ||
                p.0.1 == 0 || p.0.1 == side_len*inner_big_len-1
        };
        eprintln!("=== Depth {depth} inner_len={inner_big_len} ===");
        assert_eq!(dists.len(), depth);
        let mut newdists: LevelData = HashMap::new();
        for (id, room) in data.rooms.iter() {
            //eprintln!("  Looking at room {}", *id as char);
            let mut roomdists: RoomData = HashMap::new();
            // Work out all the paths across this recursive tile.
            // The closure to find next moves
            let nextmoves = |pos: &(usize, usize)| {
                let x = pos.0;
                let y = pos.1;
                let outer_x = x / inner_big_len;
                let outer_y = y / inner_big_len;
                let inner_x = x % inner_big_len;
                let inner_y = y % inner_big_len;

                let room_id = room.recursive[outer_y][outer_x];

                let mut moves = vec![];

                if inner_x == 0 {
                    if outer_x > 0 {
                        // We can potentially step in to the next room
                        let adj_room_id = room.recursive[outer_y][outer_x-1];
                        if dists[depth-1].get(&adj_room_id).unwrap().contains_key(
                            &Vec2(inner_big_len-1, inner_y)) {
                            moves.push(((x-1, y), 1));
                        }
                    }
                } else if inner_y == 0 {
                    if outer_y > 0 {
                        // We can potentially step in to the next room
                        let adj_room_id = room.recursive[outer_y-1][outer_x];
                        if dists[depth-1].get(&adj_room_id).unwrap().contains_key(
                            &Vec2(inner_x, inner_big_len-1)) {
                            moves.push(((x, y-1), 1));
                        }
                    }
                } else if inner_x == inner_big_len-1 {
                    if outer_x < side_len-1 {
                        // We can potentially step in to the next room
                        let adj_room_id = room.recursive[outer_y][outer_x+1];
                        if dists[depth-1].get(&adj_room_id).unwrap().contains_key(
                            &Vec2(0, inner_y)) {
                            moves.push(((x+1, y), 1));
                        }
                    }
                } else if inner_y == inner_big_len-1 {
                    if outer_y < side_len-1 {
                        // We can potentially step in to the next room
                        let adj_room_id = room.recursive[outer_y+1][outer_x];
                        if dists[depth-1].get(&adj_room_id).unwrap().contains_key(
                            &Vec2(inner_x, 0)) {
                            moves.push(((x, y+1), 1));
                        }
                    }
                }
                // Now include the other places we can get to within this tile.
                if let Some(dests) = dists[depth-1].get(&room_id).unwrap()
                    .get(&Vec2(inner_x, inner_y)) {
                        for (pos, cost) in dests {
                            moves.push(((pos.0 + outer_x*inner_big_len,
                                        pos.1 + outer_y*inner_big_len),
                                        *cost));
                        }
                }
                /*
                eprintln!("nextmoves({pos:?}) ->");
                for mve in &moves {
                    eprintln!("   {mve:?}");
                }
                */
                moves
            };
            // First, the left and right edges:
            for (yy, row) in room.recursive.iter().enumerate() {
                {
                    // For each of the tiles on the left edge, find paths starting from that edge.
                    let subtile = row[0];
                    let subdists = dists[depth-1].get(&subtile).unwrap();
                    for pt in subdists.keys() {
                        if pt.0 == 0 {
                            let start = (0, yy*inner_big_len + pt.1);
                            //eprintln!("  start={}", Vec2(start.0, start.1));
                            let dests = graph_fill(start, nextmoves);
                            /*
                            for d in &dests {
                                eprintln!("    {}: {}", Vec2(d.0.0, d.0.1), d.1);
                            }
                            */
                            roomdists.insert(Vec2(start.0, start.1),
                                dests.into_iter()
                                    .filter(only_edges)
                                    .filter(|p| p.0 != start)
                                    .map(|p| (Vec2(p.0.0, p.0.1), p.1))
                                    .collect());
                        }
                    }
                }
                {
                    // For each of the tiles on the right edge, find paths starting from that edge.
                    let subtile = *row.last().unwrap();
                    let subdists = dists[depth-1].get(&subtile).unwrap();
                    for pt in subdists.keys() {
                        if pt.0 == inner_big_len-1 {
                            let start = (side_len*inner_big_len-1, yy*inner_big_len + pt.1);
                            let dests = graph_fill(start, nextmoves);
                            roomdists.insert(Vec2(start.0, start.1),
                            dests.into_iter()
                                .filter(only_edges)
                                    .filter(|p| p.0 != start)
                                .map(|p| (Vec2(p.0.0, p.0.1), p.1))
                                .collect());
                        }
                    }
                }

            }
            // Next, the top edge
            for (xx, &subtile) in room.recursive[0].iter().enumerate() {
                // For each of the tiles on the top edge, find paths starting from that edge.
                let subdists = dists[depth-1].get(&subtile).unwrap();
                for pt in subdists.keys() {
                    if pt.1 == 0 {
                        let start = (xx*inner_big_len + pt.0, 0);
                        let dests = graph_fill(start, nextmoves);
                        roomdists.insert(Vec2(start.0, start.1),
                            dests.into_iter()
                                 .filter(only_edges)
                                    .filter(|p| p.0 != start)
                                .map(|p| (Vec2(p.0.0, p.0.1), p.1))
                                .collect());
                    }
                }

            }
            // finally, the bottom edge
            for (xx, &subtile) in room.recursive[side_len-1].iter().enumerate() {
                // For each of the tiles on the top edge, find paths starting from that edge.
                let subdists = dists[depth-1].get(&subtile).unwrap();
                for pt in subdists.keys() {
                    if pt.1 == inner_big_len-1 {
                        let start = (xx*inner_big_len + pt.0, side_len*inner_big_len-1);
                        let dests = graph_fill(start, nextmoves);
                        roomdists.insert(Vec2(start.0, start.1),
                            dests.into_iter()
                                .filter(only_edges)
                                    .filter(|p| p.0 != start)
                                .map(|p| (Vec2(p.0.0, p.0.1), p.1))
                                .collect());
                    }
                }

            }

            eprintln!("  Room {}: {} starting points", *id as char, roomdists.len());
            roomdists.retain(|_k, v| !v.is_empty());
            eprintln!("  Room {}: {} adjusted points", *id as char, roomdists.len());
            /*
            for (start, stuff) in roomdists.iter() {
                eprintln!("    Start {}", start);
                for (pos, cost) in stuff.iter() {
                    eprintln!("      => {pos}: {cost}");
                }
            }
            */
            newdists.insert(*id, roomdists);
        }
        dists.push(newdists);
    }
    let mut result = usize::MAX;
    let mut max_x = 0usize;
    let tdist = dists.last().unwrap().get(&b'T').unwrap();
    for (pt, dests) in tdist.iter() {
        if pt.0 == 0 {
            for (dst, cost) in dests {
                max_x = max_x.max(dst.0);
                if dst.0 == side_len*inner_big_len-1 {
                    if *cost < result {
                        result = *cost;
                    }
                    eprintln!("Path from {pt} to {dst}: {cost}");
                }
            }
        }
    }
    dbg!(max_x);
    result
}}
timeit!{
fn part2(data: &Data) -> usize {
    unimplemented!()
}}

#[test]
fn test() {
    let tests = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;
    let data = parse_input(&tests);

    assert_eq!(part1(&data), 19472200);
    //assert_eq!(part2(&data), 0);
}

fn main() -> std::io::Result<()>{
    let input = get_input(12)?;

    let data = parse_input(&input);

    // Part 1
    println!("{}", part1(&data));

    // Part 2
    println!("{}", part2(&data));

    Ok(())
}
