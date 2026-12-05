use std::println;

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let somme = input.lines().fold(0, |res, l| {
        let mut k = 1;
        let mut i = 1;
        let mut start = 0;
        let mut steps: Vec<i32> = Vec::new();
        while steps.len() < l.len() {
            let mut c = l.chars().nth(start as usize).unwrap();
            steps.push(start);
            while start + k * i < l.len() as i32 {
                let pos = start + k * i;
                let current = l.chars().nth(pos as usize).unwrap();
                if c != current && current != '?' && c != '?' {
                    k += 1;
                    i = 1;
                    start = -1;
                    steps = Vec::new();
                    break;
                }
                if c == '?' && current != '?' {
                    c = current;
                }
                i += 1;
                steps.push(pos);
            }
            i = 1;
            start += 1;
        }
        res + k
    });
    println!("{somme}");
    Some(somme as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let line = input.lines().fold(String::new(), |s, l| s + l);
    let mut k = 1;
    let mut i = 1;
    let mut start = 0;
    let mut steps: Vec<i32> = Vec::new();
    while steps.len() < line.len() {
        let mut c = line.chars().nth(start as usize).unwrap();
        steps.push(start);
        while start + k * i < line.len() as i32 {
            let pos = start + k * i;
            let current = line.chars().nth(pos as usize).unwrap();
            if c != current && current != '?' && c != '?' {
                k += 1;
                i = 1;
                start = -1;
                steps = Vec::new();
                break;
            }
            if c == '?' && current != '?' {
                c = current;
            }
            i += 1;
            steps.push(pos);
        }
        i = 1;
        start += 1;
    }
    println!("{k}");
    Some(k as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(29));
    }
}
