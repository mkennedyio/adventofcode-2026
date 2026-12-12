//! Day 7: nodes located by rules such as "A is at 3,4", "A is +1,-2 from B" or
//! "A is between B and C". A node may have several rules.
//! Puzzle 1 resolves rules on demand; puzzle 2 treats every rule as a linear
//! equation and solves the system exactly (Gaussian elimination over fractions).

use crate::util::{Result, fraction::Frac, parse};
use std::collections::{BTreeMap, HashMap, HashSet};

type Pos = (i64, i64);

/// Node whose position puzzle 1 asks for.
const PUZZLE1_TARGET: &str = "SHOVEL";
/// Node whose position puzzle 2 asks for.
const PUZZLE2_TARGET: &str = "X";

/// How a node's position is defined.
#[derive(Clone)]
enum Rule {
    At(Pos),
    Offset(Pos, String),
    Between(String, String),
}

/// Every rule in the input as (node, rule), in input order.
fn parse_rules(text: &str) -> Result<Vec<(String, Rule)>> {
    let mut rules = Vec::new();
    for line in parse::lines(text) {
        let bad = || format!("bad line [{line}]");
        let words: Vec<&str> = line.split_whitespace().collect();
        let rule = match words.as_slice() {
            [_, "is", "at", pos] => Rule::At(parse::pair(pos).ok_or_else(bad)?),
            [_, "is", delta, "from", other] => {
                Rule::Offset(parse::pair(delta).ok_or_else(bad)?, other.to_string())
            }
            [_, "is", "between", a, "and", b] => Rule::Between(a.to_string(), b.to_string()),
            _ => return Err(bad().into()),
        };
        rules.push((words[0].to_string(), rule));
    }
    Ok(rules)
}

// ---------------------------------------------------------------------------
// Puzzle 1: resolve on demand.
// ---------------------------------------------------------------------------

struct Resolver {
    rules: HashMap<String, Vec<Rule>>,
    done: HashMap<String, Pos>,
    active: HashSet<String>,
}

impl Resolver {
    fn new(rules: Vec<(String, Rule)>) -> Resolver {
        let mut map: HashMap<String, Vec<Rule>> = HashMap::new();
        for (name, rule) in rules {
            map.entry(name).or_default().push(rule);
        }
        Resolver { rules: map, done: HashMap::new(), active: HashSet::new() }
    }

    /// Position of `name` by the first of its rules that can be resolved.
    fn resolve(&mut self, name: &str) -> Result<Pos> {
        if let Some(&p) = self.done.get(name) {
            return Ok(p);
        }
        if !self.active.insert(name.to_string()) {
            return Err(format!("cycle through {name}").into());
        }
        let count = self.rules.get(name).map_or(0, Vec::len);
        let mut result: Result<Pos> = Err(format!("no way to locate {name}").into());
        for i in 0..count {
            // Clone the rule so `self` is free for the recursive calls.
            let rule = self.rules[name][i].clone();
            result = self.apply(name, rule);
            if result.is_ok() {
                break;
            }
        }
        self.active.remove(name);
        if let Ok(p) = result {
            self.done.insert(name.to_string(), p);
        }
        result
    }

    fn apply(&mut self, name: &str, rule: Rule) -> Result<Pos> {
        Ok(match rule {
            Rule::At(p) => p,
            Rule::Offset((dx, dy), from) => {
                let (x, y) = self.resolve(&from)?;
                (x + dx, y + dy)
            }
            Rule::Between(a, b) => {
                let (ax, ay) = self.resolve(&a)?;
                let (bx, by) = self.resolve(&b)?;
                if (ax + bx) % 2 != 0 || (ay + by) % 2 != 0 {
                    return Err(format!("{name} is not on a whole coordinate").into());
                }
                ((ax + bx) / 2, (ay + by) / 2)
            }
        })
    }
}

fn locate_by_resolving(text: &str, name: &str) -> Result<Pos> {
    Resolver::new(parse_rules(text)?).resolve(name)
}

// ---------------------------------------------------------------------------
// Puzzle 2: linear equations over exact fractions.
// ---------------------------------------------------------------------------

/// One linear equation: sum(coef * position of node) = (x, y).
/// Each rule gives one, and x and y share the same coefficients.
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

/// Turn each rule into an equation, numbering nodes in order of first appearance.
fn equations(rules: &[(String, Rule)]) -> (HashMap<String, usize>, Vec<Equation>) {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut out = Vec::new();
    for (name, rule) in rules {
        let mut var = |n: &str| {
            let next = ids.len();
            *ids.entry(n.to_string()).or_insert(next)
        };
        let mut terms: BTreeMap<usize, Frac> = BTreeMap::new();
        let mut put = |i: usize, c: i64| {
            let e = terms.entry(i).or_insert(Frac::ZERO);
            *e = *e + Frac::int(c);
        };
        let rhs = match rule {
            // node = (x, y)
            Rule::At(p) => {
                put(var(name), 1);
                *p
            }
            // node - from = delta
            Rule::Offset(d, from) => {
                put(var(name), 1);
                put(var(from), -1);
                *d
            }
            // 2 node - a - b = 0
            Rule::Between(a, b) => {
                put(var(name), 2);
                put(var(a), -1);
                put(var(b), -1);
                (0, 0)
            }
        };
        terms.retain(|_, c| !c.is_zero());
        out.push(Equation { terms, rhs: (Frac::int(rhs.0), Frac::int(rhs.1)) });
    }
    (ids, out)
}

/// Gaussian elimination over exact fractions. `pivots` maps a node to an
/// equation whose lowest-numbered unknown is that node, scaled to coefficient 1.
fn eliminate(equations: Vec<Equation>) -> Result<HashMap<usize, Equation>> {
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
fn locate_exact(text: &str, name: &str) -> Result<(Frac, Frac)> {
    let (ids, eqs) = equations(&parse_rules(text)?);
    let pivots = eliminate(eqs)?;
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
fn locate_by_solving(text: &str, name: &str) -> Result<Pos> {
    let (x, y) = locate_exact(text, name)?;
    if x.d != 1 || y.d != 1 {
        return Err(format!(
            "{name} is on a fractional coordinate ({}/{}, {}/{})",
            x.n, x.d, y.n, y.d
        )
        .into());
    }
    Ok((x.n as i64, y.n as i64))
}

pub fn part1(input: &str) -> Result<String> {
    let (x, y) = locate_by_resolving(input, PUZZLE1_TARGET)?;
    Ok(format!("{PUZZLE1_TARGET}: {x},{y}"))
}

pub fn part2(input: &str) -> Result<String> {
    let (x, y) = locate_by_solving(input, PUZZLE2_TARGET)?;
    Ok(format!("{PUZZLE2_TARGET}: {x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHAIN: &str =
        "C is between A and B\nB is +10,-4 from D\nA is at 0,0\nD is at 20,8\nE is +1,+1 from C\n";

    #[test]
    fn resolving_chains_in_any_order() {
        assert_eq!(locate_by_resolving(CHAIN, "C").unwrap(), (15, 2));
        assert_eq!(locate_by_resolving(CHAIN, "E").unwrap(), (16, 3));
    }

    #[test]
    fn resolving_rejects_cycles_and_odd_midpoints() {
        assert!(locate_by_resolving("A is +1,+1 from B\nB is +1,+1 from A\n", "A").is_err());
        assert!(locate_by_resolving("A is at 0,0\nB is at 1,0\nC is between A and B\n", "C").is_err());
    }

    #[test]
    fn solving_agrees_with_resolving_on_chains() {
        assert_eq!(locate_by_solving(CHAIN, "C").unwrap(), (15, 2));
        assert_eq!(locate_by_solving(CHAIN, "E").unwrap(), (16, 3));
    }

    #[test]
    fn works_backwards() {
        let text = "R is +5,+5 from Q\nR is at 10,10\nX is between Q and P\nP is at 15,5\n";
        assert_eq!(locate_by_solving(text, "X").unwrap(), (10, 5));
        let text = "M is between A and B\nM is at 4,4\nA is at 0,0\n";
        assert_eq!(locate_by_solving(text, "B").unwrap(), (8, 8));
    }

    #[test]
    fn identical_rules_share_a_position() {
        // Y and X are both midway between P and Q; W pins Y through Z.
        let text = "X is between P and Q\nY is between Q and P\nY is +1,+1 from Z\nW is +1,+1 from Z\nW is at 5,5\n";
        assert_eq!(locate_by_solving(text, "X").unwrap(), (5, 5));
    }

    #[test]
    fn coinciding_midpoints_link_groups() {
        let text = "M is between A and B\nM is between C and D\nD is +16,+6 from C\nA is at 10,0\nB is at 10,10\n";
        assert_eq!(locate_by_solving(text, "C").unwrap(), (2, 2));
    }

    #[test]
    fn undetermined_conflicting_and_fractional() {
        assert!(locate_by_solving("A is +1,+1 from B\nB is at 0,0\nC is +1,+1 from D\n", "C").is_err());
        assert!(locate_by_solving("A is at 0,0\nA is at 1,0\n", "A").is_err());
        let half = "A is at 0,0\nB is at 1,0\nC is between A and B\n";
        assert!(locate_by_solving(half, "C").is_err());
        assert_eq!(locate_exact(half, "C").unwrap(), (Frac::new(1, 2), Frac::ZERO));
    }
}
