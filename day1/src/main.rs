use std::{env, fs};

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}

fn part1(input: &str) -> i64 {
    let mut counts = [0usize; 1000];
    for l in input.lines() {   
        let n: usize = l.parse().unwrap();
        counts[n] += 1;
    }
    let mut v: Vec<(usize, usize)> = counts
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .map(|(n, &c)| { 
            debug!("{}_{}", n, c);  
            (n, c) 
        })
        .collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));
    let product: i64 = v.iter().take(3).map(|&(n, _)| n as i64).product();
    product
}

fn part2(input: &str) -> i64 {
   let mut counts = [0usize; 1000];
    for l in input.lines() {   
        let n: usize = l.parse().unwrap();
        counts[n] += 1;
    }
    let mut v: Vec<(usize, usize)> = counts
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c > 0)
        .map(|(n, &c)| { 
            debug!("{}_{}", n, c);  
            (n, c) 
        })
        .collect();
    v.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    let product: i64 = v.iter().take(3).map(|&(n, _)| n as i64).product();
    product 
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
    fn p1() { assert_eq!(part1(EXAMPLE), 186276 /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2(EXAMPLE), 193050 /*anwer*/); }
}
