extern crate lazy_static;
extern crate regex;

use std::cmp::Reverse;
use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet};
use std::fs::File;
use std::hash::Hash;
use std::ops::{Add, AddAssign, Div, Mul, Neg, RangeInclusive, RemAssign, Sub};
use std::str::FromStr;
use std::fmt::{Debug, Display};
use std::io::{self,Read};
pub use regex::Regex;
pub use lazy_static::lazy_static;

pub mod solver;

#[macro_export]
macro_rules! regex_parser {
    ($fname:ident : $typ:ty { $($re_name:ident = $re:expr => |$($cap:ident : $capty:ty),*| $res:expr ),* }) =>
        {
            $crate::lazy_static! {
                $(
                pub static ref $re_name: $crate::Regex = $crate::Regex::new($re).unwrap();
                 )*
            }
            pub fn $fname(s: &str) -> $typ {
                $(
                    if let Some(cap) = $re_name.captures(s) {
                        return {
                            let mut capno = 0;
                            $(capno += 1; let $cap: $capty = cap[capno].parse().unwrap(); )*
                            $res
                        };
                    }
                )*
                panic!("Failed to parse: [[{}]]", s)
            }
            impl std::str::FromStr for $typ {
                type Err = ();
                fn from_str(s: &str) -> Result<Self, Self::Err> {
                    Ok($fname(s))
                }
            }
        }
}

#[macro_export]
macro_rules! timeit {
    (fn $name:ident ($($arg:ident: $t:ty),*) -> $result:ty $body:block) => {
        fn $name($($arg : $t),*) -> $result {
            let f = |$($arg : $t),*| -> $result {
                $body
            };
            use std::time::SystemTime;
            let start = SystemTime::now();
            let result = f($($arg),*);
            let end = SystemTime::now();
            let duration = end.duration_since(start).unwrap();
            println!("{} took {}s", std::stringify!($name), duration.as_secs_f32());
            result
        }
    }
}

pub fn parse_lines<T:FromStr+Debug>(data: &str) -> Vec<T>
   where <T as FromStr>::Err: Debug
{
    data.lines()
        .map(|s| s.parse().expect("Failed to parse"))
        .collect()
}

pub fn parse_list<T:FromStr+Debug>(data: &str, delim: &str) -> Vec<T>
   where <T as FromStr>::Err: Debug
{
    data.split(delim)
        .map(|s| s.parse().expect("Failed to parse"))
        .collect()
}

fn get_input_str(s: &str) -> io::Result<String> {
    let filename = s;
    let mut f = File::open(filename)?;
    let mut data = String::new();
    f.read_to_string(&mut data)?;
    Ok(data)
}

pub fn get_input(n: u32) -> io::Result<String> {
    get_input_str(&format!("data/input_{}.txt", n))
}

pub trait IntLike : Copy + Clone + Ord + PartialOrd + Add<Output=Self> + AddAssign + Sub<Output=Self> + Mul<Output=Self> + Div<Output=Self> + RemAssign + Neg<Output=Self> + Default + Display
where {
    fn zero() -> Self;
    fn abs(&self) -> Self;
}
impl IntLike for isize {
    fn zero() -> Self { 0 }
    fn abs(&self) -> Self { Self::abs(*self) }
}
impl IntLike for i8 {
    fn zero() -> Self { 0 }
    fn abs(&self) -> Self { Self::abs(*self) }
}
impl IntLike for i16 {
    fn zero() -> Self { 0 }
    fn abs(&self) -> Self { Self::abs(*self) }
}
impl IntLike for i32 {
    fn zero() -> Self { 0 }
    fn abs(&self) -> Self { Self::abs(*self) }
}
impl IntLike for i64 {
    fn zero() -> Self { 0 }
    fn abs(&self) -> Self { Self::abs(*self) }
}
impl IntLike for i128 {
    fn zero() -> Self { 0 }
    fn abs(&self) -> Self { Self::abs(*self) }
}

pub fn gcd<N: IntLike>(a: N, b: N) -> N {
    let (mut a, mut b) = if a > b {
        (a, b)
    } else {
        (b, a)
    };
    let zero = N::zero();
    while b > zero {
        a %= b;
        std::mem::swap(&mut a, &mut b);
    }
    a
}

pub fn lcm<Num: IntLike>(a: Num, b: Num) -> Num {
    a * b / gcd(a, b)
}

pub fn pairs<T, I>(items: I) -> impl Iterator<Item = (T, T)>
where T: Copy,
      I: IntoIterator<Item = T>
{
    let it = items.into_iter();
    let mut last = None;
    it.filter_map(move |item| {
        if let Some(prev) = last {
            last = Some(item);
            Some((prev, item))
        } else {
            last = Some(item);
            None
        }
    })
}

pub fn all_except_idx<T, I>(items: I, idx: usize) -> impl Iterator<Item = T>
where I: IntoIterator<Item = T>
{
    items.into_iter()
        .enumerate()
        .filter_map(move |(i, v)| {
            if i != idx {
                Some(v)
            } else {
                None
            }
        })
}

#[derive(Clone)]
pub struct Grid<Square: Copy> {
    pub map: Vec<Vec<Square>>,
    pub width: usize,
    pub height: usize,
}

#[derive(Copy, Clone, Debug)]
pub enum TraceStep {
    // Keep tracing from this point
    Continue,
    // This is an ending state (return at the end)
    Accept,
    // Error(eg wall)
    Reject,
}

impl<Square: Copy + PartialEq + Eq + std::hash::Hash + Debug> Grid<Square> {
    pub fn from_coords(input: impl Iterator<Item = (usize, usize)>, width: usize, height: usize, empty: Square, full: Square ) -> Self {
        let mut map = Vec::new();
        for _ in 0..height {
            map.push(vec![empty; width]);
        }
        for (x, y) in input {
            map[y][x] = full;
        }
        Grid { map, width, height }
    }

    pub fn from_str<F: Fn(char) -> Square>(input: &str, f: F) -> Self {
        let map: Vec<Vec<Square>> = input.lines()
            .map(|l| l.chars()
                .map(&f)
                .collect::<Vec<_>>())
            .collect();
        let height = map.len();
        let width = map[0].len();

        Grid { map, width, height }
    }

    pub fn from_str_with_player<F: Fn(char) -> (Square, bool)>(input: &str, f: F) -> (Self, Vec2<usize>) {
        let (map, coords) = Self::from_str_with_extras(input, f);
        assert!(coords.len() == 1);
        (map, coords[0].1)
    }

    pub fn from_str_with_extras<F: Fn(char) -> (Square, bool)>(input: &str, f: F) -> (Self, Vec<(char, Vec2<usize>)>) {
        let mut players = Vec::new();
        let map: Vec<Vec<Square>> = input.lines().enumerate()
            .map(|(y, l)| l.chars().enumerate()
                .map(|(x, c)| {
                    let (sq, is_player) = f(c);
                    if is_player {
                        players.push((c, Vec2(x, y)));
                    }
                    sq
                })
                .collect::<Vec<_>>())
            .collect();
        let height = map.len();
        let width = map[0].len();

        (Grid { map, width, height }, players)
    }

    // Iterates over (x, y, Square)
    pub fn iter_spaces(&self) -> impl Iterator<Item = (usize, usize, Square)> + '_ {
        (0..self.height).flat_map(move |y|
            (0..self.width).map(move |x| (x, y, self.map[y][x])))
    }

    // Iterates over positions with a particular square
    pub fn iter_type(&self, sq: Square) -> impl Iterator<Item = (usize, usize)> {
        self.iter_spaces()
            .filter(move |(_, _, s)| *s == sq)
            .map(|(x, y, _)| (x, y))
    }

    pub fn adjacent(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut result = Vec::new();
        if y > 0 {
            result.push((x, y-1));
        }
        if (y+1) < self.height {
            result.push((x, y+1));
        }
        if x > 0 {
            result.push((x-1, y));
        }
        if (x+1) < self.width {
            result.push((x+1, y));
        }
        result
    }
    pub fn adjacent_if(&self, x: usize, y: usize, filter: impl Fn(Square) -> bool) -> Vec<(usize, usize)> {
        self.adjacent(x, y)
            .into_iter()
            .filter(|(nx, ny)| filter(self.get(*nx, *ny)))
            .collect()
    }

    pub fn flood_fill(&self, x: usize, y: usize, is_in: impl Fn(Square) -> bool) -> HashSet<(usize, usize)> {
        let mut result = HashSet::new();
        let mut tovisit = vec![(x, y)];

        while let Some(pos) = tovisit.pop() {
            result.insert(pos);
            for (newx, newy) in self.adjacent(pos.0, pos.1) {
                if result.contains(&(newx, newy)) {
                    // Already seen
                    continue;
                }
                if is_in(self.get(newx, newy)) {
                    result.insert((newx, newy));
                    tovisit.push((newx, newy));
                }
            }
        }

        result
    }

    pub fn flood_fill_dist(&self, x: usize, y: usize, is_in: impl Fn(Square) -> bool) -> HashMap<(usize, usize), usize> {
        let mut result = HashMap::new();
        result.insert((x, y), 0);
        let mut tovisit = BinaryHeap::new();
        tovisit.push(Reverse((0, (x, y))));

        while let Some(Reverse((dist, pos))) = tovisit.pop() {
            for (newx, newy) in self.adjacent_if(pos.0, pos.1, &is_in) {
                if let Entry::Vacant(e) = result.entry((newx, newy)) {
                    e.insert(dist+1);
                    tovisit.push(Reverse((dist+1, (newx, newy))));
                }
            }
        }

        result
    }

    pub fn find_path(&self, from: Vec2<usize>, to: Vec2<usize>, is_space: impl Fn(Square) -> bool)
    -> Option<usize> {
        self.find_path_pred(from, |x, y, _sq| Vec2(x,y) == to, is_space)
    }
    pub fn find_path_pred(&self, from: Vec2<usize>, end_pred: impl Fn(usize, usize, Square) -> bool, is_space: impl Fn(Square) -> bool)
    -> Option<usize> {
        use core::cmp::Reverse;
        let mut seen = HashSet::new();
        seen.insert((0, 0));
        let mut queue = BinaryHeap::new();

        queue.push(Reverse((0, from.0, from.1)));

        while let Some(Reverse((cost, x, y))) = queue.pop() {
            if end_pred(x, y, self.get(x, y)) {
                return Some(cost);
            }
            for pos in self.adjacent_if(x, y, &is_space) {
                let newstate = (pos.0, pos.1);
                if seen.contains(&newstate) {
                    continue;
                }
                seen.insert(newstate);
                let newcost = cost + 1;
                queue.push(Reverse((newcost, pos.0, pos.1))); 
            }
        }
        None
    }

    pub fn get(&self, x: usize, y: usize) -> Square {
        self.map[y][x]
    }

    pub fn put(&mut self, x: usize, y: usize, sq: Square) {
        self.map[y][x] = sq;
    }

    pub fn try_get_i(&self, x: isize, y: isize) -> Option<Square> {
        if x >= 0 && (x as usize) < self.width &&
           y >= 0 && (y as usize) < self.height {
            Some(self.get(x as usize, y as usize))
        } else {
            None
        }
    }

    pub fn try_put_i(&mut self, x: isize, y: isize, sq: Square) -> Option<()> {
        if x >= 0 && (x as usize) < self.width &&
           y >= 0 && (y as usize) < self.height {
            self.put(x as usize, y as usize, sq);
            Some(())
        } else {
            None
        }
    }

    // Fill from a position.  The filter is given the previous and next places, and returns
    // whether to continue tracing, accept a finish position, or stop (e.g. wall).
    pub fn trace_from<Filt>(&self, start_x: usize, start_y: usize, mut filt: Filt) -> HashSet<(usize, usize, Square)>
    where Filt: FnMut((usize, usize, Square),(usize, usize, Square)) -> TraceStep {
        let mut seen = HashSet::new();
        let mut positions = vec![(start_x, start_y)];
        let mut accepted = HashSet::new();

        while let Some((x1, y1)) = positions.pop() {
            for (x, y) in self.adjacent(x1, y1) {
                if seen.insert((x1, y1, x, y)) {
                    // Not previously edge
                    let result = filt((x1, y1, self.map[y1][x1]),
                            (x, y, self.map[y][x]));
                    match result {
                        TraceStep::Accept => {
                            accepted.insert((x, y, self.map[y][x]));
                        }
                        TraceStep::Reject => {
                        }
                        TraceStep::Continue => {
                            positions.push((x, y));
                        }
                    }
                }
            }
        }

        accepted
    }

    pub fn print(&self, f: impl Fn(Square) -> char) {
        for row in &self.map {
            for sq in row {
                print!("{}", f(*sq));
            }
            println!();
        }
    }
    pub fn print2(&self, f: impl Fn(usize, usize, Square) -> char) {
        for (y, row) in self.map.iter().enumerate() {
            for (x, sq) in row.iter().enumerate() {
                print!("{}", f(x, y, *sq));
            }
            println!();
        }
    }
    pub fn print_with_player(&self, f: impl Fn(Square) -> char, pos: (usize, usize), player: char) {
        for (y, row) in self.map.iter().enumerate() {
            for (x, sq) in row.iter().enumerate() {
                if (x, y) == pos {
                    print!("{}", player);
                } else {
                    print!("{}", f(*sq));
                }
            }
            println!();
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub struct Vec2<T>(pub T, pub T);

impl<T: Add<Output=T>> Add for Vec2<T> {
    type Output = Vec2<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Vec2(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl<T: Sub<Output=T>> Sub for Vec2<T> {
    type Output = Vec2<T>;

    fn sub(self, rhs: Self) -> Self::Output {
        Vec2(self.0 - rhs.0, self.1 - rhs.1)
    }
}

impl<T: Neg> Neg for Vec2<T> {
    type Output = Vec2<<T as Neg>::Output>;

    fn neg(self) -> Self::Output {
        Vec2(-self.0, -self.1)
    }
}

impl<T: Div<Output=T> + Copy> Div<T> for Vec2<T> {
    type Output = Vec2<T>;

    fn div(self, rhs: T) -> Self::Output {
        Vec2(self.0 / rhs, self.1 / rhs)
    }
}

impl<T: PartialEq<T>> PartialEq<(T, T)> for Vec2<T> {
    fn eq(&self, other: &(T, T)) -> bool {
        self.0 == other.0 && self.1 == other.1
    }
}

impl<T: Display> Display for Vec2<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Vec2({}, {})", self.0, self.1)
    }
}

#[derive(Copy, Clone, Hash, Eq, PartialEq, Debug, Ord, PartialOrd)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right
}

impl Direction {
    pub fn turn_right(self) -> Self {
        match self {
            Direction::Up => Direction::Right,
            Direction::Down => Direction::Left,
            Direction::Left => Direction::Up,
            Direction::Right => Direction::Down,
        }
    }
    pub fn turn_left(self) -> Self {
        match self {
            Direction::Up => Direction::Left,
            Direction::Down => Direction::Right,
            Direction::Left => Direction::Down,
            Direction::Right => Direction::Up,
        }
    }
    pub fn turn_around(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    pub fn from_move(a: (usize, usize), b: (usize, usize)) -> Self {
        match (b.0 as isize - a.0 as isize, b.1 as isize - a.1 as isize) {
            (-1, 0) => Direction::Left,
            (1, 0) => Direction::Right,
            (0, -1) => Direction::Up,
            (0, 1) => Direction::Down,
            _ => panic!("Invalid direction {:?} -> {:?}", a, b),
        }
    }
    pub fn all() -> [Self; 4] {
        use Direction::*;
        [Up, Down, Left, Right]
    }
}

// Search a generalized graph
pub fn graph_search<Pos: Hash+Ord+Eq+Clone>(
    from: Pos,
    end_pred: impl Fn(&Pos) -> bool,
    next_moves: impl Fn(&Pos) -> Vec<Pos>,
    est_cost: impl Fn(&Pos) -> usize)
-> Option<usize> {
    use core::cmp::Reverse;
    let mut seen = HashSet::new();
    seen.insert(from.clone());
    let mut queue = BinaryHeap::new();

    let start_cost = est_cost(&from);
    // Queue of (min cost to finish, actual cost, pos)
    queue.push(Reverse((start_cost, 0, from)));

    while let Some(Reverse((_, cost, pos))) = queue.pop() {
        if end_pred(&pos) {
            return Some(cost);
        }
        for pos in next_moves(&pos) {
            if seen.contains(&pos) {
                continue;
            }
            seen.insert(pos.clone());
            let newcost = cost + 1;
            let est_remain_cost = est_cost(&pos);
            queue.push(Reverse((newcost + est_remain_cost, newcost, pos))); 
        }
    }
    None
}

// Flood fill a generalized graph with a cost function
pub fn graph_fill<Pos: Hash+Ord+Eq+Clone>(
    from: Pos,
    next_moves: impl Fn(&Pos) -> Vec<(Pos, usize)>)
-> Vec<(Pos, usize)> {
    use core::cmp::Reverse;
    let mut seen = HashSet::new();
    seen.insert(from.clone());
    let mut queue = BinaryHeap::new();

    // Queue of (cost, pos)
    queue.push(Reverse((0, from)));

    let mut result = Vec::new();
    while let Some(Reverse((cost, pos))) = queue.pop() {
        result.push((pos.clone(), cost));
        for (pos, stepcost) in next_moves(&pos) {
            if seen.contains(&pos) {
                continue;
            }
            seen.insert(pos.clone());
            let newcost = cost + stepcost;
            queue.push(Reverse((newcost, pos))); 
        }
    }
    result
}

/// A set of integers represented as ranges, for contiguous runs.
#[derive(Default, Clone)]
pub struct RangeSet<Num: Ord + Eq + PartialOrd + PartialEq> {
    parts: Vec<RangeInclusive<Num>>,
}

impl<Num: Copy + Clone + Ord + Eq + PartialOrd + PartialEq + Sub<Output=Num> + Add<Output=Num> + From<u8>> RangeSet<Num> {
    pub fn insert(&mut self, n: Num) {
        let mut i = 0;
        while i < self.parts.len() {
            // Case 1: already included
            if self.parts[i].contains(&n) {
                // Nothing needs to be done.
                return;
            }
            // Case 2: add to the end of a range
            if self.parts[i].end() == &(n - 1u8.into()) {
                // Extend the range.
                self.parts[i] = *self.parts[i].start()..=n;
                if i+1 < self.parts.len() {
                    // Have we joined two together?
                    if self.parts[i+1].start() == &n {
                        self.parts[i] = *self.parts[i].start()..=*self.parts[i+1].end();
                        self.parts.remove(i+1);
                    }
                }
                return;
            }
            // Case 3: gone past it
            if self.parts[i].start() > &n {
                if self.parts[i].start() == &(n + 1u8.into()) {
                    // Adjacent: extend
                    self.parts[i] = n..=*self.parts[i].end();
                } else {
                    // Otherwise insert a new small range.
                    self.parts.insert(i, n..=n);
                }
                return;
            }

            i += 1;
        }
        self.parts.push(n..=n);
    }

    fn check_combine(&mut self, idx: usize) {
        let end = *self.parts[idx].end();
        // Check whether we should coallesce with the next one
        if idx+1 < self.parts.len() {
            if *self.parts[idx+1].start()-1u8.into() <= end {
                self.parts[idx] = *self.parts[idx].start() ..= end.max(*self.parts[idx+1].end());
                self.parts.remove(idx+1);
            }
        }
    }

    pub fn insert_range(&mut self, r: RangeInclusive<Num>) {
        let mut i = 0;
        let start = *r.start();
        let end = *r.end();
        while i < self.parts.len() {
            // Case 1: The start is included in an existing range.
            if self.parts[i].contains(&start) {
                if self.parts[i].end() < &end {
                    // Extend this part.
                    self.parts[i] = *self.parts[i].start() ..= end;
                    self.check_combine(i);
                }
                return;
            }
            // Case 2: add to the end of a range
            if self.parts[i].end() == &(start - 1u8.into()) {
                // Extend the range.
                self.parts[i] = *self.parts[i].start()..=end;
                self.check_combine(i);
                return;
            }
            // Case 3: gone past it
            if self.parts[i].start() > &start {
                self.parts.insert(i, start..=end);
                self.check_combine(i);
                return;
            }

            i += 1;
        }
        // We got to the end of the loop and didn't find the slot - just append to the end.
        self.parts.push(r);
    }

    pub fn len(&self) -> Num {
        let mut result: Num = 0u8.into();
        for part in &self.parts {
            result = result + *part.end() - *part.start() + 1u8.into();
        }
        result
    }

    pub fn into_iter_ranges(self) -> impl Iterator<Item=RangeInclusive<Num>> {
        self.parts.into_iter()
    }
    pub fn iter_ranges(&self) -> impl Iterator<Item=&RangeInclusive<Num>> {
        self.parts.iter()
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pairs() {
        assert_eq!(pairs([1,3,5,7]).collect::<Vec<_>>(),
            vec![(1,3), (3, 5), (5, 7)]);
    }

    #[test]
    fn test_all_except() {
        assert_eq!(all_except_idx([1isize,3,5,7], 0).collect::<Vec<_>>(), vec![3isize, 5, 7]);
        assert_eq!(all_except_idx([1isize,3,5,7], 1).collect::<Vec<_>>(), vec![1isize, 5, 7]);
        assert_eq!(all_except_idx([1isize,3,5,7], 2).collect::<Vec<_>>(), vec![1isize, 3, 7]);
        assert_eq!(all_except_idx([1isize,3,5,7], 3).collect::<Vec<_>>(), vec![1isize, 3, 5]);
    }
}
