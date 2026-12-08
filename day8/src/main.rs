use std::{env, fs};

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}

fn get_next(n: i64, seed: &Vec<char>) -> char {
    let l: i64 = seed.len() as i64;
    if n <= l {
        return seed[(n - 1) as usize];
    }

    let mut sector: i64 = (n - l).isqrt();
    while !(sector * (sector - 1) / 2 + 1 <= n - l && n -l <= sector * (sector + 1) / 2) {
        debug!("n = {}, l = {}, sector = {}", n, l, sector);
        sector  += 1;
    }
    let start = sector * (sector - 1) / 2 + 1;
    let end = sector * (sector + 1) / 2;
    let mut group_id = n - l - start;
    if group_id < 0 {
        group_id += l;
    }
    let p = (2 * sector - 1) - group_id;
    debug!("n = {}, l = {}, sector: {}, start: {}, end: {}, gi: {}, p: {}", n, l, sector, start, end, group_id, p);
    get_next(p, seed)
}

fn part1(input: &str) -> String {
   let mut data = input
        .lines()
        .map(|l| l.split_once(": ").unwrap().1);
    let seed: Vec<char> = data.next().unwrap().chars().collect();
    let p_start: i64 = data.next().unwrap().parse().unwrap();
    let p_len: i64 = data.next().unwrap().parse().unwrap();
    let offset: i64 = 0;
    

    debug!("seed: {:?}, p_start: {}, p_len: {}", seed, p_start, p_len);
    let mut pass: Vec<char> = Vec::new();
    for i in 0..p_len {
        pass.push(get_next(p_start + offset + i, &seed));
    }
 
    pass.iter().collect()       
}

fn part2(input: &str) -> String {
   let mut data = input
        .lines()
        .map(|l| l.split_once(": ").unwrap().1);
    let seed: Vec<char> = data.next().unwrap().chars().collect();
    let p_start: i64 = data.next().unwrap().parse().unwrap();
    let p_len: i64 = data.next().unwrap().parse().unwrap();
    let offset: i64 = 100000000000000;
    

    debug!("seed: {:?}, p_start: {}, p_len: {}", seed, p_start, p_len);
    let mut pass: Vec<char> = Vec::new();
    for i in 0..p_len {
        pass.push(get_next(p_start + offset + i, &seed));
    }
 
    pass.iter().collect()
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
    fn p1() { assert_eq!(part1(EXAMPLE), String::from("dceacbed") /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2(EXAMPLE), String::from("dceacbed") /*anwer*/); }
}
