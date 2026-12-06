use std::{collections::{HashSet, VecDeque}, env, fs, ops::Mul};

use crate::Op::Digit;

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}

#[derive(Debug, Clone)]
enum Op {
    Digit(i64),
    Mul(i64),
    Div(i64),
    Replace(String, String),
    Oct,
    Bksp,
}


fn parse_op(tok: &str) -> Op {
    let s = tok
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or_else(|| panic!("bad token {tok:?}"));
    if let Some((from, to)) = s.split_once("->") {
        return Op::Replace(from.to_string(), to.to_string());
    }
    match s {
        "oct" => Op::Oct,
        "bksp" => Op::Bksp,
        _ => match s.split_at(1) { 
            ("*", n) => Op::Mul(n.parse().unwrap()),
            ("/", n) => Op::Div(n.parse().unwrap()),
            _ => Op::Digit(s.parse().unwrap()),
        }
    }
}

fn oct(n: i64) -> String {
    if n < 8 {
        return n.to_string();
    }
    oct(n / 8) + &(n % 8).to_string()
}

fn apply_op(n: i64, op: &Op) -> i64 {
    match op {
        Op::Digit(a) => format!("{n}{a}").parse().unwrap(),
        Op::Mul(a) => n * *a,
        Op::Div(a) => n / *a,
        Op::Replace(from, to) => format!("{n}").replace(from, to).parse().unwrap(),
        Op::Oct => oct(n).parse().unwrap(),
        Op::Bksp => {
            let mut s = n.to_string();
            s.pop();
            if s.is_empty() || s == "-" {
                return 0;
            }
            s.parse().unwrap()
        }
        
    }

}

fn part1(input: &str) -> i64 {
    let ops: Vec<Op> = input
        .split_whitespace()
        .map(parse_op)
        .collect();

    let mut seen: HashSet<i64> = HashSet::new();
    let mut q: VecDeque<(i64, usize)> = VecDeque::new();
    let max_depth = 3;
    q.push_back((0, 0));

    while let Some((curr, step)) = q.pop_front() {
        for op in &ops {
            if step >= max_depth {
                continue;
            }
            let res: i64 = apply_op(curr, op);
            if !seen.contains(&res) {
                seen.insert(res);
                q.push_back((res, step + 1));
            }
        }
    }
    seen.iter().sum()
}

fn part2(input: &str) -> i64 {
    let ops: Vec<Op> = input
        .split_whitespace()
        .map(parse_op)
        .collect();

    let mut seen: HashSet<i64> = HashSet::new();
    let mut q: VecDeque<i64> = VecDeque::new();
    q.push_back(0);

    while let Some(curr) = q.pop_front() {
        for op in &ops {
            let res: i64 = apply_op(curr, op);
            if res.to_string().len() > 4 {
                continue;
            }
            if !seen.contains(&res) {
                seen.insert(res);
                q.push_back(res);
            }
        }
    }
    seen.iter().sum()
 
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
    fn p1() { assert_eq!(part1(EXAMPLE), 4268 /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2(EXAMPLE), 35332647 /*anwer*/); }
}
