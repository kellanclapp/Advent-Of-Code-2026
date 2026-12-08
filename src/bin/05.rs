use std::collections::{HashSet, VecDeque};

advent_of_code::solution!(5);

#[derive(Copy, Clone)]
enum Command {
    Number(u8),
    Multiply(u64),
    Divide(u64),
    Transform(u8, u8),
    Oct,
    Backspace,
}

fn parse_input(input: &str) -> Option<Command> {

    let s = input.strip_prefix('[')?.strip_suffix(']')?;

    match s {
        "oct" => Some(Command::Oct),
        "bksp" => Some(Command::Backspace),

        s if s.starts_with('*') => Some(Command::Multiply(s[1..].parse().ok()?)),

        s if s.starts_with('/') => Some(Command::Divide(s[1..].parse().ok()?)),

        s if s.contains("->") => {
            let (a, b) = s.split_once("->")?;
            Some(Command::Transform(a.parse().ok()?, b.parse().ok()?))
        }

        s => Some(Command::Number(s.parse().ok()?)),

    }

}

fn process(combination : &Vec<Command>) -> Option<u64> {
    // String to represent the screen on the fancy microwave
    let mut screen: String = "0".to_string();

    // Loop through every button in the combination and simulate its effect on the screen

    for button in combination {

        match button {

            Command::Number(n) => {

                // If the screen is just '0' replace it with n; Otherwise, append n
                if screen == "0" {
                    screen = n.to_string();
                } else {
                    screen.push(char::from_digit(*n as u32, 10).unwrap());
                }

            }

            Command::Multiply(m) => {

                // Multiply the value on the screen by m
                screen = (screen.parse::<u64>().unwrap() * m).to_string();

            }

            Command::Divide(m) => {

                // Divide the value on the screen by m
                screen = (screen.parse::<u64>().unwrap() / m).to_string();

            }

            Command::Transform(a, b) => {

                // Replace all instances of A with B
                screen = screen.replace(&a.to_string(), &b.to_string());

            }

            Command::Oct => {

                screen = format!("{:o}", screen.parse::<u64>().unwrap());

            }

            Command::Backspace => {

                screen.pop();
                if screen.is_empty() {
                    screen = String::from("0");
                }

            }

        }

        if screen.len() > 4 {
            return None
        } else {
            continue;
        }

    }

    Some(screen.parse::<u64>().unwrap())

}

pub fn part_one(input: &str) -> Option<u64> {

    // Parse input into a vec of instructions as strings

    let buttons:Vec<Command> = input.split(' ').map(|c| parse_input(c).unwrap()).collect();

    // Hash set to contain every number that can be reached
    let mut results:HashSet<u64> = HashSet::new();

    // Loop through every combination of instructions and calculate its value. Add it to the hash set if it doesn't exist

    let n = buttons.len();

    for len in 0..=3 {
        let total = n.pow(len);

        for mut num in 0..total {
            let mut combination = Vec::with_capacity(len as usize);

            for _ in 0..len {
                combination.push(buttons[num % n]);
                num /= n;
            }

            // Calculate the effects of this combination and add it to the results set if it is new
            results.insert(process(&combination).unwrap());

        }

    }

    // Sum every number in the hash set to get a final answer
    Some(results.iter().fold(0, |acc, x| acc + x))
}

pub fn part_two(input: &str) -> Option<u64> {

    // Parse input into a vec of instructions as strings
    let buttons:Vec<Command> = input.split(' ').map(|c| parse_input(c).unwrap()).collect();

    // A hash set to contain every number that can be reached
    let mut results:HashSet<u64> = HashSet::new();

    // My first reaction is to think about this as a tree, where each node branches n times
    // for the n buttons. If a path results in no change, it's done, no need to branch again.
    // To simulate the tree, we will use a queue of nodes to be processed. After processing, if
    // that node changed the screen, we will add the branching nodes to the end of the process queue
    // This would also allow us to process the queue across multiple cores, if we wanted.

    let mut queue:VecDeque<Vec<Command>> = VecDeque::from(
        buttons
            .iter()
            .map(|b| vec![b.clone()])
            .collect::<Vec<Vec<Command>>>(),
    );

    while let Some(current) = queue.pop_front() {

        // Result will return None if an operation would cause the screen to go over 4 digits
        let result = process(&current);

        // If a result was more than 4 digits, we can ignore it completely at this point.
        // If continuing along this patch would eventually get us a number under 4 digits, that
        // number will also be reached by another path without the extraneous buttons.
        // If a result is a number already in our results set, there is also no need to enqueue
        // its path, because it's already in there.
        if result.is_some() && ! results.contains(&result.unwrap()) {
            results.insert(result.unwrap()); // Save the value we made into our result set

            // If the result was a number, this path was valid. We need to explore every branch
            // off of it, so we need to add all those to the queue.
            for button in &buttons {

                let mut next = current.clone();
                next.push(*button);
                queue.push_back(next);

            }
        }

    }

    Some(results.iter().fold(0, |acc, x| acc + x))

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
