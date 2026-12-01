use std::{collections::HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let res: HashMap<u32, u32> = input.lines().fold(HashMap::new(),|mut hm,n_str|
    {
        let n = n_str.parse::<u32>().unwrap();
        hm.entry(n).and_modify(|c| *c += 1).or_insert(1);
        hm
    }
    );

    //let max_1:(&&str, &mut i32)  = res.iter_mut().max_by(|a,b| a.1.cmp(&b.1)).unwrap();
    let mut sorted: Vec<_> = res.iter().collect();
    sorted.sort_by(|a,b| a.1.cmp(b.1));
    sorted.reverse();

    let max = sorted[0].0 * sorted[1].0 * sorted[2].0;

    //println!("{:?}", max );

    Some(max as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let res: HashMap<u32, u32> = input.lines().fold(HashMap::new(),|mut hm,n_str|
    {
        let n = n_str.parse::<u32>().unwrap();
        hm.entry(n).and_modify(|c| *c += 1).or_insert(1);
        hm
    }
    );

    //let max_1:(&&str, &mut i32)  = res.iter_mut().max_by(|a,b| a.1.cmp(&b.1)).unwrap();
    let mut sorted: Vec<_> = res.iter().collect();
    sorted.sort_by(|a,b| a.1.cmp(b.1));
    //sorted.reverse();

    let max = sorted[0].0 * sorted[1].0 * sorted[2].0;

    //println!("{:?}", max );

    Some(max as u64)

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
