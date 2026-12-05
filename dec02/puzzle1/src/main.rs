use std::fs;

/// Position of a color within the repeating track `roygbv`.
fn color_index(c: char) -> usize {
    "roygbv"
        .find(c)
        .unwrap_or_else(|| panic!("invalid color {c:?}"))
}

/// Total distance travelled running `program` on the infinite track
/// `roygbvroygbv...`, starting at the first red waypoint.
///
/// Each move goes to the next matching waypoint strictly ahead, so the
/// distance is the forward gap modulo 6, with 0 meaning a full lap of 6.
fn total_distance(program: &str) -> u64 {
    let mut pos = 0; // first red waypoint
    let mut total = 0;
    for c in program.trim().chars() {
        let target = color_index(c);
        let step = (target + 6 - pos) % 6;
        total += if step == 0 { 6 } else { step } as u64;
        pos = target;
    }
    total
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("could not read input.txt");
    println!("Part 1: {}", total_distance(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_obbvb() {
        assert_eq!(total_distance("obbvb"), 16);
    }

    #[test]
    fn example_roygbv() {
        assert_eq!(total_distance("roygbv"), 11);
    }

    #[test]
    fn example_vbgyor() {
        assert_eq!(total_distance("vbgyor"), 30);
    }

    #[test]
    fn example_vvvvvv() {
        assert_eq!(total_distance("vvvvvv"), 35);
    }
}
