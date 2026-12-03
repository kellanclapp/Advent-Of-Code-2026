advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {

    let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v']; // The waypoints repeat this pattern forever
    let mut distance:usize = 0; // Mod 6 to get the current waypoint

    // The program is a list of waypoints, the robot goes to the next matching one
    let program = input.trim().chars().collect::<Vec<char>>();

    // Loop through the program
    for (_index, program) in program.iter().enumerate() {

        let location = waypoints.iter().position(|&c| c == *program).unwrap();

        if distance % 6 < location {
            // If the current waypoint is behind the next instance of the next waypoint, we can just add
            distance += location - (distance % 6);

        } else {
            // Else the current waypoint is ahead of the next instance, so we need to wrap around

            // Add the distance to get back to 0, then add the location
            distance += 6 - (distance % 6);

            distance += location;

        }

    }

    Some(distance as u64)
}

pub fn part_two(input: &str) -> Option<u64> {

    let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v']; // The waypoints repeat this pattern forever

    // The original program
    let program = input.trim().chars().collect::<Vec<char>>();

    // The rearranged program - we will put the instructions into here in the optimal order
    let mut rearranged_program:Vec<char> = Vec::with_capacity(program.len());

    // All we care about from the original program is the quantity of each instruction, so we will count them now.
    // This saves us from having to search each time we want an instruction.
    let mut instructions = vec![0; 6];

    for program in &program {

        match program {
            'r' => instructions[0] += 1,
            'o' => instructions[1] += 1,
            'y' => instructions[2] += 1,
            'g' => instructions[3] += 1,
            'b' => instructions[4] += 1,
            'v' => instructions[5] += 1,
            _ => {}
        }

    }

    // Now we can build the optimal program from these instructions

    let mut last_waypoint:usize = 0; // The robot always starts at red

    for _ in 0..program.len() {

        if instructions[last_waypoint] > 0 {
            // Always best to repeat the last waypoint
            rearranged_program.push(waypoints[last_waypoint]);
            instructions[last_waypoint] -= 1;
        } else {
            // Find the next best option and use that instead
            for _ in 0..5 {
                last_waypoint = (last_waypoint + 5) % 6; // Go back one - +5 is equivalent to -1 in modulo arithmetic

                if instructions[last_waypoint] > 0 {
                    rearranged_program.push(waypoints[last_waypoint]);
                    instructions[last_waypoint] -= 1;
                    break;
                }
            }

        }

    }

    // Use part 1 to calculate the distance traveled

    part_one(rearranged_program.iter().collect::<String>().as_str())

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(11));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 3));
        assert_eq!(result, Some(30));
        let result = part_one(&advent_of_code::template::read_file_part("examples", DAY, 4));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 5));
        assert_eq!(result, Some(32));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 6));
        assert_eq!(result, Some(33));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 7));
        assert_eq!(result, Some(55));
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 8));
        assert_eq!(result, Some(103));
    }
}
