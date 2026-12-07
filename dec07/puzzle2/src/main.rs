use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::ops::{Add, Div, Mul, Sub};

/// An exact fraction, so midpoints never lose precision.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Frac {
    n: i128,
    d: i128, // always > 0, lowest terms
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl Frac {
    const ZERO: Frac = Frac { n: 0, d: 1 };
    const ONE: Frac = Frac { n: 1, d: 1 };

    fn int(n: i64) -> Frac {
        Frac { n: n as i128, d: 1 }
    }
    fn new(n: i128, d: i128) -> Frac {
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Frac { n: s * n / g, d: s * d / g }
    }
    fn is_zero(self) -> bool {
        self.n == 0
    }
}

// Overflow would silently corrupt an answer, so these panic instead.
impl Add for Frac {
    type Output = Frac;
    fn add(self, o: Frac) -> Frac {
        let n = (self.n.checked_mul(o.d))
            .and_then(|a| o.n.checked_mul(self.d).and_then(|b| a.checked_add(b)));
        Frac::new(n.expect("fraction overflow"), self.d.checked_mul(o.d).expect("fraction overflow"))
    }
}
impl Sub for Frac {
    type Output = Frac;
    fn sub(self, o: Frac) -> Frac {
        self + Frac { n: -o.n, d: o.d }
    }
}
impl Mul for Frac {
    type Output = Frac;
    fn mul(self, o: Frac) -> Frac {
        Frac::new(
            self.n.checked_mul(o.n).expect("fraction overflow"),
            self.d.checked_mul(o.d).expect("fraction overflow"),
        )
    }
}
impl Div for Frac {
    type Output = Frac;
    fn div(self, o: Frac) -> Frac {
        self * Frac::new(o.d, o.n)
    }
}

/// One linear equation: sum(coef * position of node) = (x, y).
/// Each input line gives one, and x and y share the same coefficients.
struct Equation {
    terms: BTreeMap<usize, Frac>,
    rhs: (Frac, Frac),
}

impl Equation {
    /// self -= factor * other
    fn subtract(&mut self, factor: Frac, other: &Equation) {
        for (&k, &c) in &other.terms {
            let v = self.terms.get(&k).copied().unwrap_or(Frac::ZERO) - factor * c;
            if v.is_zero() {
                self.terms.remove(&k);
            } else {
                self.terms.insert(k, v);
            }
        }
        self.rhs = (self.rhs.0 - factor * other.rhs.0, self.rhs.1 - factor * other.rhs.1);
    }
}

fn parse_pair(s: &str) -> Option<(i64, i64)> {
    let (x, y) = s.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

fn parse(text: &str) -> Result<(HashMap<String, usize>, Vec<Equation>), Box<dyn Error>> {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut equations = Vec::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let bad = || format!("bad line [{line}]");
        let w: Vec<&str> = line.split_whitespace().collect();
        let mut var = |name: &str| {
            let next = ids.len();
            *ids.entry(name.to_string()).or_insert(next)
        };
        let mut terms: BTreeMap<usize, Frac> = BTreeMap::new();
        let mut put = |i: usize, c: i64| {
            let e = terms.entry(i).or_insert(Frac::ZERO);
            *e = *e + Frac::int(c);
        };
        let rhs = match w.as_slice() {
            // node = (x, y)
            [n, "is", "at", p] => {
                put(var(n), 1);
                parse_pair(p).ok_or_else(bad)?
            }
            // node - from = delta
            [n, "is", d, "from", from] => {
                put(var(n), 1);
                put(var(from), -1);
                parse_pair(d).ok_or_else(bad)?
            }
            // 2 node - a - b = 0
            [n, "is", "between", a, "and", b] => {
                put(var(n), 2);
                put(var(a), -1);
                put(var(b), -1);
                (0, 0)
            }
            _ => return Err(bad().into()),
        };
        terms.retain(|_, c| !c.is_zero());
        equations.push(Equation { terms, rhs: (Frac::int(rhs.0), Frac::int(rhs.1)) });
    }
    Ok((ids, equations))
}

/// Gaussian elimination over exact fractions. `pivots` maps a node to an
/// equation whose lowest-numbered unknown is that node, scaled to coefficient 1.
fn eliminate(equations: Vec<Equation>) -> Result<HashMap<usize, Equation>, Box<dyn Error>> {
    let mut pivots: HashMap<usize, Equation> = HashMap::new();
    for mut eq in equations {
        // Pivot rows only contain higher-numbered unknowns than their own, so
        // taking the lowest known pivot each time always terminates.
        while let Some((&k, &c)) = eq.terms.iter().find(|(k, _)| pivots.contains_key(k)) {
            eq.subtract(c, &pivots[&k]);
        }
        let Some((&k, &c)) = eq.terms.iter().next() else {
            if !eq.rhs.0.is_zero() || !eq.rhs.1.is_zero() {
                return Err("the rules contradict each other".into());
            }
            continue;
        };
        for v in eq.terms.values_mut() {
            *v = *v / c;
        }
        eq.rhs = (eq.rhs.0 / c, eq.rhs.1 / c);
        pivots.insert(k, eq);
    }
    Ok(pivots)
}

/// Exact position of `name`, as fractions. An error if the rules do not pin it down.
fn locate_exact(text: &str, name: &str) -> Result<(Frac, Frac), Box<dyn Error>> {
    let (ids, equations) = parse(text)?;
    let pivots = eliminate(equations)?;
    let target = *ids.get(name).ok_or_else(|| format!("unknown node {name}"))?;

    // Express the target in terms of free unknowns; it is determined if none remain.
    let mut eq = Equation {
        terms: BTreeMap::from([(target, Frac::ONE)]),
        rhs: (Frac::ZERO, Frac::ZERO),
    };
    // Each pivot equation reads: node + (higher unknowns) = rhs.
    while let Some((&k, &c)) = eq.terms.iter().find(|(k, _)| pivots.contains_key(k)) {
        let p = &pivots[&k];
        let mut next = Equation { terms: eq.terms.clone(), rhs: eq.rhs };
        next.terms.remove(&k);
        // c * node = c * (rhs - others)  ->  move the others across.
        for (&j, &pc) in p.terms.iter().filter(|(j, _)| **j != k) {
            let v = next.terms.get(&j).copied().unwrap_or(Frac::ZERO) - c * pc;
            if v.is_zero() {
                next.terms.remove(&j);
            } else {
                next.terms.insert(j, v);
            }
        }
        next.rhs = (next.rhs.0 + c * p.rhs.0, next.rhs.1 + c * p.rhs.1);
        eq = next;
    }
    if !eq.terms.is_empty() {
        return Err(format!("the rules do not pin down {name}").into());
    }
    Ok(eq.rhs)
}

/// Position of `name`, an error if it does not fall on a whole coordinate.
fn locate(text: &str, name: &str) -> Result<(i64, i64), Box<dyn Error>> {
    let (x, y) = locate_exact(text, name)?;
    if x.d != 1 || y.d != 1 {
        return Err(format!("{name} is on a fractional coordinate ({}/{}, {}/{})", x.n, x.d, y.n, y.d).into());
    }
    Ok((x.n as i64, y.n as i64))
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let (x, y) = locate(&std::fs::read_to_string(&path)?, "X")?;
    println!("X: {x},{y}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_in_any_order() {
        let text = "C is between A and B\nB is +10,-4 from D\nA is at 0,0\nD is at 20,8\nE is +1,+1 from C\n";
        assert_eq!(locate(text, "C").unwrap(), (15, 2));
        assert_eq!(locate(text, "E").unwrap(), (16, 3));
    }

    #[test]
    fn works_backwards() {
        let text = "R is +5,+5 from Q\nR is at 10,10\nX is between Q and P\nP is at 15,5\n";
        assert_eq!(locate(text, "X").unwrap(), (10, 5));
        assert_eq!(locate("M is between A and B\nM is at 4,4\nA is at 0,0\n", "B").unwrap(), (8, 8));
    }

    #[test]
    fn identical_rules_share_a_position() {
        // Y and X are both midway between P and Q; W pins Y through Z.
        let text = "X is between P and Q\nY is between Q and P\nY is +1,+1 from Z\nW is +1,+1 from Z\nW is at 5,5\n";
        assert_eq!(locate(text, "X").unwrap(), (5, 5));
    }

    #[test]
    fn coinciding_midpoints_link_groups() {
        let text = "M is between A and B\nM is between C and D\nD is +16,+6 from C\nA is at 10,0\nB is at 10,10\n";
        assert_eq!(locate(text, "C").unwrap(), (2, 2));
    }

    #[test]
    fn undetermined_conflicting_and_fractional() {
        assert!(locate("A is +1,+1 from B\nB is at 0,0\nC is +1,+1 from D\n", "C").is_err());
        assert!(locate("A is at 0,0\nA is at 1,0\n", "A").is_err());
        let half = "A is at 0,0\nB is at 1,0\nC is between A and B\n";
        assert!(locate(half, "C").is_err());
        assert_eq!(locate_exact(half, "C").unwrap(), (Frac::new(1, 2), Frac::ZERO));
    }
}
#[cfg(test)]
mod shovel {
    #[test]
    fn known_answer() {
        let text = std::fs::read_to_string("input.txt").unwrap();
        assert_eq!(super::locate(&text, "SHOVEL").unwrap(), (17517, 15487));
    }
}
