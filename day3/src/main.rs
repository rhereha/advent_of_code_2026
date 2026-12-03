use std::{collections::HashSet, env, fs};

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}


fn find_pairs(row: &Vec<u32>) -> Vec<(usize, usize)> {
    let idx: Vec<usize> = row
        .iter()
        .enumerate()
        .filter(|&(_, &v)| v > 0)
        .map(|(k, &_)| k)
        .collect();
    let mut pairs = Vec::new();
    for i in 0..idx.len() {
        for j in (i + 1)..idx.len() {
            pairs.push((idx[i], idx[j]));
        }
    }
    pairs
}

fn part1(input: &str) -> i64 {
   let grid: Vec<Vec<u32>> = input
       .lines()
       .map(|l| l.chars().map(|c| match c {
            '#' => 1,
            '.' => 0,
            _ => panic!("unexpected char")
       }).collect())
       .collect();
    let h = grid.len();
    let mut count = 0;
    for y in 0..h {
        let pairs = find_pairs(&grid[y]);
        for (i, j) in pairs {
            let size = j - i + 1;
            debug!("y: {}, pair: {:?}, size: {}", y, (i, j), size);
            if y + size - 1 > h - 1 {
                continue;
            }
            if grid[y + size - 1][i] == 1 && grid[y + size - 1][j] == 1 {
                debug!("add y: {}, pair: {:?}, size: {}", y, (i, j), size);
                count += 1;
            }
        }
    }
    count

}

fn part2(input: &str) -> i64 {
    let trees: Vec<(i64, i64)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line
                .chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map( move |(x, _)| (x as i64, y as i64))
        })
        .collect();
    let trees_set: HashSet<(i64, i64)> = trees.iter().copied().collect();
    
    let mut counter = 0;
    for &t1 in &trees {
        for &t2 in &trees {
            if t1 == t2 {
                continue;
            }
            let v = (t2.0 - t1.0, t2.1 - t1.1);
            let v_rot90 = (-v.1, v.0);
            let t3 = (t1.0 + v_rot90.0, t1.1 + v_rot90.1);
            let t4 = (t2.0 + v_rot90.0, t2.1 + v_rot90.1);
            if trees_set.contains(&t3) && trees_set.contains(&t4) {
                counter += 1;
            }
        }
    }
    counter / 4
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let input = fs::read_to_string(&path).expect("no input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn p1() { assert_eq!(part1(EXAMPLE), 91 /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2(EXAMPLE), 196 /*anwer*/); }
}
