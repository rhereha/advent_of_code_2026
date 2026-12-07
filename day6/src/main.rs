use std::{collections::{HashMap, HashSet, VecDeque}, env, fs};

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}

fn max_bfs(v: i64, data: &HashMap<i64, HashSet<i64>>) -> i64 {
    let mut seen: HashSet<i64> = HashSet::new();
    seen.insert(v);
    let mut q: VecDeque<(i64, usize)> = VecDeque::new();
    q.push_back((v, 0));
    let mut max = 0;
    while let Some((curr, step)) = q.pop_front() {
        max = max.max(step);
        for &conn in data.get(&curr).into_iter().flatten() {
            if seen.contains(&conn) {
                continue;
            }

            seen.insert(conn);
            q.push_back((conn, step + 1));
        }
    }
    debug!("vertex {} max {}", v, max);
    max as i64
}

fn part1(input: &str) -> i64 {
    let data: HashMap<i64, HashSet<i64>> = input
        .lines()
        .fold(HashMap::new(), |mut g, line| {
            let (curr, cons_s) = line.split_once("-").unwrap();
            let curr: i64 = curr.parse().unwrap();
            for s in cons_s.split(",") {
                let conn = s.parse::<i64>().unwrap();
                g.entry(curr).or_default().insert(conn);
                g.entry(conn).or_default().insert(curr);
            }
            g
        });
    debug!("{:?}", data);
    let (center, _) = data
        .keys()
        .map(|&v| { 
            let max = max_bfs(v, &data);
            (v, max)
        })
        .min_by_key(|t| t.1)
        .unwrap();
    center
}

fn fill_board(data: &HashMap<i64, HashSet<i64>>) -> Vec<Vec<i64>> {
    let corners: HashSet<i64> = data
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect();

    let edges: HashSet<i64> = data
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(&k, _)| k)
        .collect();

    let board_size = data.len().isqrt();
   
    let mut placed: HashSet<i64> = HashSet::new();
    let mut board: Vec<Vec<i64>> = vec![vec![0; board_size]; board_size];
    // fill board
    for i in 0..board_size {
        for j in 0..board_size {
            // first corner
            if i == 0 && j == 0 {
                board[i][j] = *corners.iter().min().unwrap();
                placed.insert(board[i][j]);
                continue;
            }

            if i == 0 || j == 0 {
                //edges
                let prev = if i == 0 { board[i][j-1] } 
                else { board[i-1][j] };

                for &conn in &data[&prev] {
                    if (edges.contains(&conn) || corners.contains(&conn)) && !placed.contains(&conn) {
                        board[i][j] = conn;
                        placed.insert(conn);
                        break;
                    }
                }
            } else {
                let top = board[i-1][j];
                let left = board[i][j-1];
                let top_conn = &data[&top];
                let left_conn = &data[&left];
                let curr = *top_conn.intersection(&left_conn).filter(|v| !placed.contains(v)).next().unwrap();
                board[i][j] = curr;
                placed.insert(curr);
            }
        }
    }

    debug!("board: ");
    for row in &board {
        debug!("{:?}", row);
    }
    board
} 
type Mat = [[i64; 2]; 2];
type Vec2 = (i64, i64);

fn vector(p1: Vec2, p2: Vec2) -> Vec2 {
    (p2.0 - p1.0, p2.1 - p1.1)
}

fn mul_vec(m: Mat, v: Vec2) -> Vec2 {
    (m[0][0] * v.0 + m[0][1] * v.1,
     m[1][0] * v.0 + m[1][1] * v.1)
}

fn mul(a: Mat, b: Mat) -> Mat {
    let mut r = [[0; 2]; 2];
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                r[i][j] += a[i][k] * b[k][j];
            }
        }
    }
    r
}

fn det(m: Mat) -> i64 {
    m[0][0] * m[1][1] - m[0][1] * m[1][0]
}

fn adj(m: Mat) -> Mat {
    [[ m[1][1], -m[0][1]],
     [-m[1][0], m[0][0]]]
}

fn idiv(m: Mat, d: i64) -> Mat {
    [[ m[0][0] / d, m[0][1] / d],
     [ m[1][0] / d, m[1][1] / d]]
}

fn part2(input: &str) -> (i64, i64) {
    let data: HashMap<i64, HashSet<i64>> = input
        .lines()
        .fold(HashMap::new(), |mut g, line| {
            let (curr, cons_s) = line.split_once("-").unwrap();
            let curr: i64 = curr.parse().unwrap();
            for s in cons_s.split(",") {
                let conn = s.parse::<i64>().unwrap();
                g.entry(curr).or_default().insert(conn);
                g.entry(conn).or_default().insert(curr);
            }
            g
        });
    debug!("{:?}", data);
    let board = fill_board(&data);
    //let real_points: HashMap<i64, (i64, i64)> = HashMap::from([
    //    (1, (11, 20)),
    //    (2, (10, 22)),
    //    (3, (12, 20)),
    //    (7, (12, 22))
    //]);
    let real_points: HashMap<i64, (i64, i64)> = HashMap::from([
        (1, (47, 30)),
        (2, (29, 59)),
        (3, (56, 35)),
    ]);
 
 

    let board_points: HashMap<i64, (i64, i64)> = board
        .iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.iter().enumerate().map(move |(j, &v)| (v, (i as i64, j as i64)))
        })
        .filter(|&(v, _)| [1, 2, 3, 7, 2026].contains(&v))
        .collect();
    
    let u1 = vector(board_points[&1], board_points[&2]);
    let u2 = vector(board_points[&1], board_points[&3]);
    let w1 = vector(real_points[&1], real_points[&2]);
    let w2 = vector(real_points[&1], real_points[&3]);
    let u: Mat = [
        [u1.0, u2.0],
        [u1.1, u2.1]
    ];
    let w: Mat = [
        [w1.0, w2.0], 
        [w1.1, w2.1]
    ];
    let m = idiv(mul(w, adj(u)), det(u));
    let rotated = mul_vec(m, board_points[&1]);
    let t = (real_points[&1].0 - rotated.0, real_points[&1].1 - rotated.1);
    let res = mul_vec(m, board_points[&2026]);
    (res.0 + t.0, res.1 + t.1)



    }

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let input = fs::read_to_string(&path).expect("no input file");
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn p1() { assert_eq!(part1(EXAMPLE), 6 /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2(EXAMPLE), (12, 22) /*anwer*/); }
}
