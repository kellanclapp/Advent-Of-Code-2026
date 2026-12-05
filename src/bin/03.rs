use std::char;
use std::collections::HashSet;
use std::hash::Hash;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {

    let mut squares:u64 = 0;

    // Parse input into a 2d vec
    let map:Vec<Vec<char>> = input.split_whitespace().map(|c| c.chars().collect()).collect();

    // Loop through line by line
    for (row, line) in map.iter().enumerate() {

        // Loop through each element in that line
        for (tl, location) in line.iter().enumerate() {

            // If it is a tree
            if *location == '#' {

                // Loop through the rest of the line looking for trees
                let (_, rest) = line.split_at(tl+1); // tl + 1 to not include tl

                for (tr, test) in rest.iter().enumerate() {

                    if *test == '#' {

                        // Check if the possible square is bigger then the available space, and skip it if so
                        if row + tr + 1 >= map.len() {
                            break;
                        }

                        if map[row + tr + 1][tl] == '#' // tr is really the side length, so offset down by that much
                            && map[row + tr + 1][tl + tr + 1] == '#' {
                            squares += 1;

                        }

                    }

                }

            }

        }

    }

    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {

    // This time the squares can be diagonal. This is going to benefit from a completely different approach.
    // We will convert the map into a hashmap of points:

    let mut y:i16 = 1;

    #[derive(Eq, Hash, PartialEq, Ord, PartialOrd, Copy, Clone)]
    struct Point {
        x: i16,
        y: i16
    }

    // Squares need to be stored to ensure duplicates aren't counted
    struct Square {
        corners: [Point; 4],
    }

    impl Square {
        fn sorted_corners(&self) -> [Point; 4] {
            let mut points = self.corners;
            points.sort_unstable();
            points
        }
    }

    impl PartialEq for Square {
        fn eq(&self, other: &Self) -> bool {
            self.sorted_corners() == other.sorted_corners()
        }
    }

    impl Eq for Square {}

    impl Hash for Square {
        fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
            self.sorted_corners().hash(state);
        }
    }

    let mut map:HashSet<Point> = HashSet::new();
    let mut squares:HashSet<Square> = HashSet::new();

    let mut chars = input.chars().peekable();

    // Count how many char per line to get x coordinates with mod
    let mut row_len:usize = 0;

    while let Some(char) = chars.next() {
        row_len += 1;
        if char.is_whitespace() {
            if let Some(next_char) = chars.peek() {
                if (char == '\r' && *next_char == '\n')||(char == '\n' && *next_char == '\r') {
                    row_len += 1;
                }
            }
            break // Stop after the first row
        }
    }

    let mut chars = input.chars().enumerate().peekable();

    while let Some((index, char)) = chars.next() {

        if char == '.' {
            // If location is a '.' skip it
            continue;

        } else if char == '#' {
            // If location is a '#' add a Point
            map.insert(Point {x: ((index % row_len) + 1) as i16, y });

        } else if char.is_whitespace() {
            if let Some(&(_, next_char)) = chars.peek() {
                if (char == '\r' && next_char == '\n') || (char == '\n' && next_char == '\r') {
                    chars.next(); // Consume the pair and advance the index
                }
            }


            // Location is a newline, add to y
            y += 1;

        }

    }

    // Loop through every pair of points in the hash map
    for point_1 in map.iter() {
        for point_2 in map.iter() {

            // If point 1 and point 2 are the same, skip
            if point_1 == point_2 {
                continue;
            }

            // Compute the vector between the two points
            let dx:i16 = point_2.x - point_1.x;
            let dy:i16 = point_2.y - point_1.y;

            // Rotate that vector 90 degrees ccw to find where the last two points must be
            let point_3:Point = Point {x: point_1.x - dy, y: point_1.y + dx};
            let point_4:Point = Point {x: point_2.x - dy, y: point_2.y + dx};

            // Check if point_3 and point_4 exist in the hash set.
            if map.contains(&point_3) & map.contains(&point_4) {

                // Insert the new square (if it is a duplicate, it will be dropped)

                squares.insert(Square{corners: [*point_1, *point_2, point_3, point_4]});

            }

        }

    }

    Some(squares.len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(2));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 3));
        assert_eq!(result, Some(2));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 4));
        assert_eq!(result, Some(5));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 5));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 6));
        assert_eq!(result, Some(1));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 7));
        assert_eq!(result, Some(1));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 8));
        assert_eq!(result, Some(6));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 9));
        assert_eq!(result, Some(5));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 10));
        assert_eq!(result, Some(196));
    }
}
