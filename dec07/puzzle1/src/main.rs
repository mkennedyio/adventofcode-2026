use std::collections::{HashMap, HashSet};
use std::error::Error;

type Pos = (i64, i64);

/// How a node's position is defined.
enum Rule {
    At(Pos),
    Offset(Pos, String),
    Between(String, String),
}

fn parse_pair(s: &str) -> Option<Pos> {
    let (x, y) = s.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

/// A node may have several rules; each is an alternative way to locate it.
fn parse(text: &str) -> Result<HashMap<String, Vec<Rule>>, Box<dyn Error>> {
    let mut rules: HashMap<String, Vec<Rule>> = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let bad = || format!("bad line [{line}]");
        let words: Vec<&str> = line.split_whitespace().collect();
        let rule = match words.as_slice() {
            [_, "is", "at", pos] => Rule::At(parse_pair(pos).ok_or_else(bad)?),
            [_, "is", delta, "from", other] => {
                Rule::Offset(parse_pair(delta).ok_or_else(bad)?, other.to_string())
            }
            [_, "is", "between", a, "and", b] => Rule::Between(a.to_string(), b.to_string()),
            _ => return Err(bad().into()),
        };
        rules.entry(words[0].to_string()).or_default().push(rule);
    }
    Ok(rules)
}

struct Resolver {
    rules: HashMap<String, Vec<Rule>>,
    done: HashMap<String, Pos>,
    active: HashSet<String>,
}

impl Resolver {
    /// Position of `name` by the first of its rules that can be resolved.
    fn resolve(&mut self, name: &str) -> Result<Pos, Box<dyn Error>> {
        if let Some(&p) = self.done.get(name) {
            return Ok(p);
        }
        if !self.active.insert(name.to_string()) {
            return Err(format!("cycle through {name}").into());
        }
        let count = self.rules.get(name).map_or(0, Vec::len);
        let mut result = Err(format!("no way to locate {name}").into());
        for i in 0..count {
            // Clone the rule so `self` is free for the recursive calls.
            let rule = match &self.rules[name][i] {
                Rule::At(p) => Rule::At(*p),
                Rule::Offset(d, from) => Rule::Offset(*d, from.clone()),
                Rule::Between(a, b) => Rule::Between(a.clone(), b.clone()),
            };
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

    fn apply(&mut self, name: &str, rule: Rule) -> Result<Pos, Box<dyn Error>> {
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

fn locate(text: &str, name: &str) -> Result<Pos, Box<dyn Error>> {
    let mut resolver = Resolver {
        rules: parse(text)?,
        done: HashMap::new(),
        active: HashSet::new(),
    };
    resolver.resolve(name)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "input.txt".into());
    let (x, y) = locate(&std::fs::read_to_string(&path)?, "SHOVEL")?;
    println!("SHOVEL: {x},{y}");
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
    fn rejects_cycles_and_odd_midpoints() {
        assert!(locate("A is +1,+1 from B\nB is +1,+1 from A\n", "A").is_err());
        assert!(locate("A is at 0,0\nB is at 1,0\nC is between A and B\n", "C").is_err());
    }
}
