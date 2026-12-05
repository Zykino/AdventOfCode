use std::{cmp::Ordering, collections::BinaryHeap};

const WAYPOINTS_ORDER_P1: &str = "roygbv";
const WAYPOINTS_ORDER_P2: &str = "oygbvr"; // Put the 'r' at the end instead of the beginig (like the wording) for the part_2 algo.

pub fn follow_program(input: &str) -> isize {
    let mut current_pos = 0;
    input
        .trim_end()
        .chars()
        .map(|c| {
            let index = WAYPOINTS_ORDER_P1.find(c).unwrap_or_else(|| {
                panic!(
                    "Waypoint should be one of 'r', 'o', 'y', 'g', 'b' or 'v'. Got: '{}'",
                    c
                )
            }) as isize;

            let mut res = index - current_pos;
            let mut l = 0;
            while res <= 0 {
                l += 1;
                assert_eq!(l, 1);

                res += 6
            }

            current_pos = index;
            res
        })
        .sum()
}

struct WaypointsOrder(char);

impl PartialOrd for WaypointsOrder {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for WaypointsOrder {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let s = WAYPOINTS_ORDER_P2.find(self.0).unwrap_or_else(|| {
            panic!(
                "Waypoint should be one of 'r', 'o', 'y', 'g', 'b' or 'v'. Got: '{:?}'",
                self.0
            )
        });
        let o = WAYPOINTS_ORDER_P2.find(other.0).unwrap_or_else(|| {
            panic!(
                "Waypoint should be one of 'r', 'o', 'y', 'g', 'b' or 'v'. Got: '{:?}'",
                other.0
            )
        });

        s.cmp(&o)
    }
}

impl PartialEq for WaypointsOrder {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for WaypointsOrder {}

pub fn reorder_program_max_distance(input: &str) -> String {
    let map: BinaryHeap<WaypointsOrder> = input.trim_end().chars().map(WaypointsOrder).collect();

    map.into_iter_sorted().map(|wo| wo.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_examples() {
        assert_eq!(16, follow_program("obbvb"));
        assert_eq!(11, follow_program("roygbv\n"));
        assert_eq!(30, follow_program("vbgyor\n"));
        assert_eq!(35, follow_program("vvvvvv\n"));
    }

    #[test]
    fn part_2_examples() {
        assert_eq!(32, follow_program(&reorder_program_max_distance("rybryb")));
        assert_eq!(33, follow_program(&reorder_program_max_distance("vrvbvg")));
        assert_eq!(
            55,
            follow_program(&reorder_program_max_distance("groovyyoyo"))
        );
        assert_eq!(
            103,
            follow_program(&reorder_program_max_distance("roygbvroygbvroygbv\n"))
        );
    }
}
