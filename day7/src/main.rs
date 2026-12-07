use std::collections::HashMap;
use std::{env, fs};

macro_rules! debug {
    ($($arg:tt)*) => {
	#[cfg(debug_assertions)]
	eprintln!($($arg)*);
    };
}

#[derive(Debug, Clone, Copy)]
enum Def<'a> {
    At(i64, i64),
    Offset(i64, i64, &'a str),
    Between(&'a str, &'a str),
}

fn parse_xy(s: &str) -> (i64, i64) {
    let (x, y) = s.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
}

fn parse_line(line: &str) -> (&str, Def<'_>) {
    let (name, rest) = line.split_once(" is ").unwrap();

    let def = if let Some(xy) = rest.strip_prefix("at ") {
        let (x, y) = parse_xy(xy);
        Def::At(x, y)
    } else if let Some(pair) = rest.strip_prefix("between ") {
        let (a, b) = pair.split_once(" and ").unwrap();
        Def::Between(a, b)
    } else if let Some((d, from)) = rest.split_once(" from ") {
        let (dx, dy) = parse_xy(d);
        Def::Offset(dx, dy, from)
    } else {
        panic!("unknown line {line:?}");
    };
    (name, def)

}

fn parse_defs(input: &str) -> HashMap<&str, Vec<Def<'_>>> {
    input.lines().map(parse_line).fold(HashMap::new(), | mut m, (name, def)| {
        m.entry(name).or_default().push(def);
        m
    })
}

fn solve(last: &str, defs: &HashMap<&str, Vec<Def>>) -> Option<(i64, i64)> {
    defs.get(last)?.iter().find_map(|&def| match def {
        Def::At(x, y) => Some((x, y)),
        Def::Offset(dx, dy, n) => {
            let (x, y) = solve(n, defs)?;
            Some((x + dx, y + dy))
        },
        Def::Between(a, b) => {
            let a_node = solve(a, defs)?;
            let b_node = solve(b, defs)?;
            Some(((a_node.0 + b_node.0) / 2, (a_node.1 + b_node.1) / 2))
        }
    })
}

fn part1(input: &str) -> (i64, i64) {
    let defs: HashMap<&str, Vec<Def>> = parse_defs(input);
    solve("SHOVEL", &defs).unwrap()
}

#[derive(Clone)]
struct Expr<'a> {
    coef: HashMap<&'a str, (f64, f64)>,
    c: (f64, f64)
}

// e - q + t + 3 -> solve_for e -> e = q - t - 3
fn solve_for<'a>(mut eq: Expr<'a>, var: &str) -> Expr<'a> {
    let (kx, ky) = eq.coef.remove(var).unwrap();
    for v in eq.coef.values_mut() {
        *v = (v.0 * (1.0 / -kx), v.1 * (1.0 / -ky));
    }
    eq.c = (eq.c.0 * (1.0 / -kx), eq.c.1 * (1.0 /-ky));
    eq
}

// replace all vars in expression with val
fn subst<'a>(mut e: Expr<'a>, var: &str, val: &Expr<'a>) -> Expr<'a> {
    if let Some(prev) = e.coef.remove(var) {
        // e = q - t - 3, t = 17 - c
        // e = q - 17 + C - 3
        // e = q + C - 20
        for (k, v) in &val.coef {
            let slot = e.coef.entry(*k).or_insert((0.0, 0.0));
            slot.0 += v.0 * prev.0;
            slot.1 += v.1 * prev.1;
        }
        e.c = (e.c.0 + prev.0 * val.c.0, e.c.1 + prev.1 * val.c.1);
        // filter -c and +c pairs
        e.coef.retain(|_, v| v.0.abs() > 1e-9 || v.1.abs() > 1e-9);
    } 
    e
}

fn part2(input: &str) -> (i64, i64) {
    let instrs: Vec<(&str, Def)> = input.lines().map(parse_line).collect();
    let mut known: HashMap<&str, Expr> = HashMap::new();
    for (left, right) in instrs {
        let mut eq = match right {
            Def::At(x, y) => Expr {
                coef: HashMap::from([(left, (1.0, 1.0))]),
                c: (-x as f64, -y as f64),
            },
            Def::Offset(x, y, from) => Expr { 
                coef: HashMap::from([
                         (left, (1.0, 1.0)),
                    (from, (-1.0, -1.0))
                ]), 
                c: (-x as f64, -y as f64) 
            },
            Def::Between(a, b) => Expr { 
                coef: HashMap::from([
                    (left, (2.0, 2.0)),
                    (a, (-1.0, -1.0)),
                    (b, (-1.0, -1.0)),
                ]), 
                c: (0.0, 0.0)
            },
        };
        // fill known values 
        for (name, value) in &known {
            eq = subst(eq, name, value);
        }
        
        // already solved
        if eq.coef.is_empty() { continue; }

        // Random next char to solve 
        let var = *eq.coef.keys().next().unwrap();
        let solved: Expr = solve_for(eq, var);

        // ack about new expression
        for v in known.values_mut() {
            *v = subst(v.clone(), var, &solved);
        }
        known.insert(var, solved);
    }
    (known["X"].c.0.round() as i64, known["X"].c.1.round() as i64)
}

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let input = fs::read_to_string(&path).expect("no input file");
    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../example.txt");

    #[test]
    fn p1() { assert_eq!(part1(EXAMPLE), (6, 3) /*anwer*/); }
    
    #[test]
    fn p2() { assert_eq!(part2(EXAMPLE), (4, 3) /*anwer*/); }
}
