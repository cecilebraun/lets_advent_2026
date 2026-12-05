use std::{cmp, collections::HashSet};

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let mut nb_columns: usize = 0;
    let mut nb_lines: usize = 0;

    let tree: HashSet<(usize, usize)> =
        input
            .lines()
            .enumerate()
            .fold(HashSet::new(), |mut h, (i, l)| {
                l.chars().enumerate().for_each(|(j, c)| {
                    if c == '#' {
                        h.insert((i, j));
                    }
                });
                nb_columns = l.len();
                nb_lines += 1;
                h
            });
    let mut res: u64 = 0;
    for t in tree.iter() {
        let i = t.0;
        let j = t.1;
        let bound = cmp::min(nb_columns - j, nb_lines - i);
        for k in 1..bound {
            let square = HashSet::from([(i, j), (i, j + k), (i + k, j), (i + k, j + k)]);
            if square.is_subset(&tree) {
                res += 1;
            }
        }
    }
    //println!("{res}");
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut nb_columns: i32 = 0;
    let mut nb_lines: i32 = 0;

    let tree: HashSet<(i32, i32)> =
        input
            .lines()
            .enumerate()
            .fold(HashSet::new(), |mut h, (i, l)| {
                l.chars().enumerate().for_each(|(j, c)| {
                    if c == '#' {
                        h.insert((i as i32, j as i32));
                    }
                });
                nb_columns = l.len() as i32;
                nb_lines += 1;
                h
            });
    //println!("{:?}",tree);
    let mut res: u64 = 0;
    for t in tree.iter() {
        let i = t.0;
        let j = t.1;
        for k1 in 1..nb_lines - j {
            for k2 in 0..nb_columns - i {
                let square: HashSet<(i32, i32)> = HashSet::from([
                    (i, j),
                    (i + k2, j + k1),
                    (i + k1 + k2, j + k1 - k2),
                    (i + k1, j - k2),
                ]);
                if square.len() == 4 && square.is_subset(&tree) {
                    //println!("{:?}",square);
                    res += 1;
                }
            }
        }
    }
    // println!("{res}");
    Some(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
