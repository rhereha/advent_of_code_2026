use std::{env, fs};

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}

fn score(c: char) -> i64 {
    match c {
        '?' => 0,
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("unknown")
    }
}

fn fit(window: &Vec<i64>, curr: &Vec<i64>) -> bool {
    let mut fit = true;
    for i in 0..window.len() {
        debug!("window[i]: {:?} != 0 and curr[i] {:?} != window[i]: {:?}", window[i], curr[i], window[i]);
        if curr[i] == 0 {
            continue;
        }
        if window[i] != 0 && curr[i] != window[i] {
            fit = false;
        }
    }
    fit
}

fn part1(input: &str) -> i64 {
    let barcodes: Vec<Vec<i64>> = input
        .trim()
        .lines()
        .map(|line| {
            line
                .chars()
                .map(|c| score(c))
                .collect()
    }).collect();
    let mut count = 0;
    for barcode in barcodes {
        for i in 1..=barcode.len() {
            let mut window: Vec<i64> = vec![0i64; i];
            let mut correct = true;
            for curr in barcode.chunks(i) {
                let mut curr = curr.to_vec();
                curr.resize(i, 0); 
                if !fit(&window, &curr) {
                    debug!("curr {:?} not fit to widow {:?}, barcode {:?}", curr, window, barcode);
                    correct = false;
                    break;
                } else {
                    debug!("curr {:?} fit to widow {:?}, barcode {:?}", curr, window, barcode);
                    for j in 0..curr.len() {
                        if window[j] == 0 {
                            window[j] = curr[j];
                        }
                    }
                }
            }
            if correct {
                count += i as i64;
                debug!("count min for barcode: {:?} is {}", barcode, i);
                break;
            }
        }
    }
    count
}

fn part2(input: &str) -> i64 {
    let merged: String = input.lines().collect();
    part1(&merged)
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
    fn p1() { assert_eq!(part1(EXAMPLE), 31 /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2(EXAMPLE), 16 /*anwer*/); }
}
