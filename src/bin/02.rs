advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let res: u64 = input.chars().fold(0, |pos, c| {
        let next_char = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!(),
        };
        let current_pos = pos % 6;
        (pos / 6 + if next_char <= current_pos { 1 } else { 0 }) * 6 + next_char
    });
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
