advent_of_code::solution!(5);
use std::collections::HashSet;

use regex::Regex;
use regex::RegexSet;

#[derive(Debug, Clone, Copy)]
enum Operator {
    Num(u32),
    Mul(u32),
    Div(u32),
    Rep(u32, u32),
    Oct,
    Bks,
}
impl Operator {
    pub fn apply_operator(self, lhs: u32) -> u32 {
        match self {
            Operator::Num(rhs) => lhs * 10 + rhs,
            Operator::Mul(rhs) => rhs * lhs,
            Operator::Div(rhs) => lhs / rhs,
            Operator::Rep(rhs1, rhs2) => lhs
                .to_string()
                .replace(&rhs1.to_string(), &rhs2.to_string())
                .parse::<u32>()
                .unwrap(),
            Operator::Oct => format!("{lhs:o}").parse::<u32>().unwrap(),
            Operator::Bks => lhs / 10,
        }
    }
}

fn parse_buttons(input: &str) -> Operator {
    let my_regex = [
        r"\[(?<num>\d)\]",
        r"\[\*(?<num>\d)\]",
        r"\[/(?<num>\d)\]",
        r"\[(?<num1>\d)->(?<num2>\d)\]",
        r"\[oct\]",
        r"\[bksp\]",
    ];
    let set = RegexSet::new(my_regex).unwrap();
    let matches: Vec<_> = set.matches(input).into_iter().collect();
    let re = Regex::new(my_regex[matches[0]]).unwrap();
    let hay = re.captures(input);
    match matches[0] {
        0 => match hay {
            Some(c) => Operator::Num(c["num"].parse::<u32>().unwrap()),
            None => panic!(),
        },
        1 => match hay {
            Some(c) => Operator::Mul(c["num"].parse::<u32>().unwrap()),
            None => panic!(),
        },
        2 => match hay {
            Some(c) => Operator::Div(c["num"].parse::<u32>().unwrap()),
            None => panic!(),
        },
        3 => match hay {
            Some(c) => Operator::Rep(
                c["num1"].parse::<u32>().unwrap(),
                c["num2"].parse::<u32>().unwrap(),
            ),
            None => panic!(),
        },
        4 => Operator::Oct,
        5 => Operator::Bks,
        _ => panic!(),
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let s = input.split(" ");
    let mut buttons: Vec<Operator> = Vec::new();
    for a in s {
        buttons.push(parse_buttons(a));
    }
    let mut sol = HashSet::new();
    sol.insert(0);

    for _ in 0..3 {
        let step = sol.clone();
        step.iter().for_each(|n| {
            buttons.iter().for_each(|op| {
                //println!("--- {n}  op {:?}", op);
                sol.insert(op.apply_operator(*n));
            });
        });
    }

    Some(sol.iter().sum::<u32>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let s = input.split(" ");
    let mut buttons: Vec<Operator> = Vec::new();
    for a in s {
        buttons.push(parse_buttons(a));
    }
    let mut sol = HashSet::new();
    sol.insert(0);
    let mut step = HashSet::new();
    while step != sol {
        step = sol.clone();
        step.iter().for_each(|n| {
            buttons.iter().for_each(|op| {
                //println!("--- {n}  op {:?}", op);
                let res = op.apply_operator(*n);
                if res.to_string().len() <= 4 {
                    sol.insert(res);
                }
            });
        });
        //println!("{:?}",sol.iter().sum::<u32>());
    }

    Some(sol.iter().sum::<u32>() as u64)
    // None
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
