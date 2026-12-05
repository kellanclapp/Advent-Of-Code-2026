advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {

    // Parse the input into a 2d vec
    let barcodes:Vec<Vec<char>> = input.split_whitespace().map(|c| c.chars().collect()).collect();

    let mut sum:u64 = 0;

    // For each barcode, test candidate patterns lengths k starting at 1, increasing up to the length of the barcode.
    // Because the pattern should repeat over the length of the barcode, we can check every instruction that should match
    // For example, if k=3, we can check if barcode[1] == barcode[4] == barcode[7] (ignore `?` and repeat starting at 0 and 2).
    // If we come across a mismatch, that length can't work, so move on and try the next length.

    for barcode in barcodes {

        let l = barcode.len();

        'outer: for k in 1..l + 1 {

            let slices:Vec<Vec<&char>> = (0..k).map(|offset| barcode.iter().skip(offset).step_by(k).collect()).collect();

            for slice in slices {

                let mut first_instruction : char = '\0';

                for instr in slice {

                    if *instr == '?' {
                        continue;
                    } else if first_instruction == '\0' {
                        first_instruction = *instr;
                    } else if *instr == first_instruction {
                        continue; // If the instructions are the same, no issue. Keep going.
                    } else {
                        continue 'outer; // If there are two different characters on a slice, this length will not work.
                    }
                }

            }

            // If all the slices had no conflict, this k works. Add it to the sum and move on.
            sum += k as u64;
            break 'outer;

        }
    }

    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {

    // Parse the input into a vec - the difference from part 1 is that now it's all one barcode
    let barcode:Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();

    let mut sum:u64 = 0;

    // For each barcode, test candidate patterns lengths k starting at 1, increasing up to the length of the barcode.
    // Because the pattern should repeat over the length of the barcode, we can check every instruction that should match
    // For example, if k=3, we can check if barcode[1] == barcode[4] == barcode[7] (ignore `?` and repeat starting at 0 and 2).
    // If we come across a mismatch, that length can't work, so move on and try the next length.split_whitespace

    let l = barcode.len();

    'outer: for k in 1..l + 1 {

        let slices:Vec<Vec<&char>> = (0..k).map(|offset| barcode.iter().skip(offset).step_by(k).collect()).collect();

        for slice in slices {

            let mut first_instruction : char = '\0';

            for instr in slice {

                if *instr == '?' {
                    continue;
                } else if first_instruction == '\0' {
                    first_instruction = *instr;
                } else if *instr == first_instruction {
                    continue; // If the instructions are the same, no issue. Keep going.
                } else {
                    continue 'outer; // If there are two different characters on a slice, this length will not work.
                }
            }

        }

        // If all the slices had no conflict, this k works. Add it to the sum and move on.
        sum += k as u64;
        break 'outer;

    }

    Some(sum)

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(22));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 02));
        assert_eq!(result, Some(16));
    }
}
