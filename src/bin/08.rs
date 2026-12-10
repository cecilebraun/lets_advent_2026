advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<u64> {
    let init:Vec<&str> = input.lines().fold(Vec::new(),|mut d,l|{
        d.push(l);
        d
    });
    let seed_v : Vec<&str> = init[0].split(": ").collect();
    let mut ch = seed_v[1].to_string();
    let start_v : Vec<&str> = init[1].split(": ").collect();
    let start = start_v[1].parse::<usize>().unwrap() + 100000000000000;
    let length_v : Vec<&str> = init[2].split(": ").collect();
    let length = length_v[1].parse::<usize>().unwrap();
    for step in 1..start{
        let mut s = ch[0..step].to_string();
        s = s.chars().rev().collect::<String>();
        ch.remove(0);
        ch.push_str(&s);
    }
    println!("{:?}",ch[0..length].to_string());
    None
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
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
