advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {

    // Parse input into an array

    let ids : Vec<u16> = input.split_whitespace().map(|s| s.parse().unwrap()).collect(); // Could use unwrap_or or similar - this was intentionally written cause a panic with bad input

    // Loop through and count ID's

    let mut counts: Vec<u16> = vec![u16::MIN; 1000];

    for id in &ids {
        counts[*id as usize] += 1;
    }

    // Find the biggest three

    let mut top = [usize::MIN; 3]; // The indexes of the highest three counts

    for (index, count) in counts.iter().enumerate() {

        if count > &counts[top[0]] {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = index; // Store the index of the high count
        } else if count > &counts[top[1]] {
            top[2] = top[1];
            top[1] = index; // Store the index of the high count
        } else if count > &counts[top[2]] {
            top[2] = index; // Store the index of the high count
        }

    }

    // Return the product

    Some((top[0] * top[1] * top[2]) as u64)

}

pub fn part_two(input: &str) -> Option<u64> {
    // Parse input into an array

    let ids : Vec<u16> = input.split_whitespace().map(|s| s.parse().unwrap()).collect(); // Could use unwrap_or or similar - this was intentionally written cause a panic with bad input

    // Loop through and count ID's

    let mut counts: Vec<u16> = vec![u16::MIN; 1000];

    for id in &ids {
        counts[*id as usize] += 1;
    }

    // Find the smallest three

    let mut top = [usize::MIN; 3]; // The indexes of the smallest three non-zero counts

    for (index, count) in counts.iter().enumerate() {

        // If count is zero, skip it
        if *count == 0 {
            continue;
        }

        if (count < &counts[top[0]]) || (counts[top[0]] == u16::MIN) {
            top[2] = top[1];
            top[1] = top[0];
            top[0] = index; // Store the index of the high count
        } else if count < &counts[top[1]] {
            top[2] = top[1];
            top[1] = index; // Store the index of the high count
        } else if count < &counts[top[2]] {
            top[2] = index; // Store the index of the high count
        }

    }

    // Return the product

    Some((top[0] * top[1] * top[2]) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
