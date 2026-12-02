use std::{collections::{BTreeMap}, env, fs};

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}

fn score(c: char) -> i64 {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("unknown")
    }
}
fn part1(input: &str) -> i64 {
    let path: Vec<char> = input.trim().chars().collect();
    let mut distance: i64 = 0;
    let mut curr: char = 'r';
    for c in &path {
        let curr_score = score(curr);
        let next_score = score(*c);
        let mut step = 0;
        if (curr_score - next_score) > 0 {
            step += 6 - curr_score + next_score;
        } else if (curr_score - next_score) == 0 {
            step += 6;
        } else {
            step += next_score - curr_score;
        }
        debug!("{}_{}_{}", curr_score, next_score, step);

        distance += step;
        curr = *c;
    }
    distance 
}

fn part2(input: &str) -> i64 {
    let counter: BTreeMap<i64, i64> = input
        .trim()
        .chars()
        .fold((1..=6).map(|s| (s, 0)).collect(), |mut m, c| {
            *m.entry(score(c)).or_insert(0) += 1; 
            m
        });
    debug!("{:?}", counter);
    let mut buf = 0;
    let distance: i64 = counter
        .iter()
        .map(|(_, &c)| {
            if c > 0 {
                let step = buf + c * 6;
                buf = -1;
                step
            } else {
                buf -= 1;
                0
            }
        })
        .sum();
 
    distance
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
    fn p1() { assert_eq!(part1(EXAMPLE), 16 /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2("rybryb"), 32 /*anwer*/); }
}
