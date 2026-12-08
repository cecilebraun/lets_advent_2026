use std::collections::HashMap;

advent_of_code::solution!(6);
pub fn build_coordinates(input: &str) -> HashMap<u32, Vec<u32>> {
    input.lines().fold(HashMap::new(), |mut coord, l| {
        let spl: Vec<&str> = l.split("-").collect();
        let point = spl[0].parse::<u32>().unwrap();
        let others: Vec<&str> = spl[1].split(",").collect();
        for o in others {
            let point_o = o.parse::<u32>().unwrap();
            coord
                .entry(point)
                .and_modify(|v| v.push(point_o))
                .or_insert(vec![point_o]);
            coord
                .entry(point_o)
                .and_modify(|v| v.push(point))
                .or_insert(vec![point]);
        }
        coord
    })
}

pub fn part_one(input: &str) -> Option<u64> {
    let set: HashMap<u32, Vec<u32>> = build_coordinates(input);
    let corners: Vec<(&u32, &Vec<u32>)> = set.iter().filter(|(_, v)| v.len() == 2).collect();

    let stop = ((set.len() as f32).sqrt() as u32) / 2;
    println!("{stop}");
    let mut start = corners[0];
    let mut view: Vec<u32> = Vec::new();
    for _ in 0..stop {
        let mut next = Vec::new();
        view.push(*start.0);
        for n in start.1 {
            if !view.contains(n) {
                view.push(*n);
                //find intersect
                for e in set.get(n).unwrap() {
                    if !view.contains(e) {
                        if next.contains(e) {
                            start = (e, set.get(e).unwrap());
                            break;
                        }
                        next.push(*e);
                    }
                }
            }
        }
    }
    Some(*start.0 as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    // let set: HashMap<u32, Vec<u32>> = build_coordinates(input);
    //let corners: Vec<(&u32, &Vec<u32>)> = set.iter().filter(|(_, v)| v.len() == 2).collect();

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
