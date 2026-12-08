advent_of_code::solution!(7);
use std::collections::HashMap;
use::good_lp::*;
use regex::Regex;

#[derive(Debug, Clone)]

pub enum Node {
    ATOM(u32, u32),
    BTWN(String, String),
    FROM((i32, i32, String)),
}

pub enum Node2 {
    ATOM(u32, u32),
    BTWN(String, String),
    EXT(String,String),
    FROM((i32, i32, String)),

}

fn parse_node(input: &str) -> (String, Node) {
    let re_n = Regex::new(r"[A-Z]+").unwrap();
    let re_p = Regex::new(r"-?[0-9]\d*").unwrap();
    if input.contains("at") {
        let cap_name = re_n.captures(input).unwrap();
        let cap_pos: Vec<_> = re_p
            .find_iter(input)
            .map(|m| m.as_str().parse::<u32>().unwrap())
            .collect();
        (
            cap_name.get(0).unwrap().as_str().to_string(),
            Node::ATOM(cap_pos[0], cap_pos[1]),
        )
    } else if input.contains("from") {
        let cap_name: Vec<_> = re_n.find_iter(input).map(|m| m.as_str()).collect();
        let cap_pos: Vec<_> = re_p
            .find_iter(input)
            .map(|m| m.as_str().parse::<i32>().unwrap())
            .collect();
        (
            cap_name[0].to_string(),
            Node::FROM((cap_pos[0], cap_pos[1], cap_name[1].to_string())),
        )
    } else {
        let cap_name: Vec<_> = re_n.find_iter(input).map(|m| m.as_str()).collect();
        (
            cap_name[0].to_string(),
            Node::BTWN(cap_name[1].to_string(), cap_name[2].to_string()),
        )
    }
}


fn find_shovel(node: &Node, graph: &HashMap<String, Node>) -> (u32, u32) {
    match node {
        Node::ATOM(x, y) => (*x, *y),
        Node::FROM((dx, dy, pred)) => {
            let (x1, y1) = find_shovel(graph.get(pred).unwrap(), graph);
            ((x1 as i32 + dx) as u32, (y1 as i32 + dy) as u32)
        }
        Node::BTWN(pred1, pred2) => {
            let (x1, y1) = find_shovel(graph.get(pred1).unwrap(), graph);
            let (x2, y2) = find_shovel(graph.get(pred2).unwrap(), graph);
            let x = if x1 > x2 {
                x2 + (x1 - x2) / 2
            } else {
                x1 + (x2 - x1) / 2
            };
            let y = if y1 > y2 {
                y2 + (y1 - y2) / 2
            } else {
                y1 + (y2 - y1) / 2
            };
            (x, y)
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let graph: HashMap<String, Node> = input.lines().fold(HashMap::new(), |mut set, l| {
        let node = parse_node(l);
        set.insert(node.0, node.1);
        set
    });
    let shovel_node = graph.get("SHOVEL").unwrap();

    let pos = find_shovel(shovel_node, &graph);
    println!("{:?}", pos);
    Some((pos.0+pos.1) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
       let mut vars = variables!();
       let xa = vars.add(variable().initial(10606));
       let ya = vars.add(variable().initial(13707));
       let xe = vars.add(variable().initial(10379));
       let ye = vars.add(variable().initial(13888));
       let xb = vars.add(variable().integer());
       let yb = vars.add(variable().integer());
       let xc = vars.add(variable().integer());
       let yc = vars.add(variable().integer());
       let xd = vars.add(variable().integer());
       let yd = vars.add(variable().integer());
       let xf = vars.add(variable().initial(9960));
       let yf = vars.add(variable().initial(13817));
       let xsh = vars.add(variable().integer());
       let ysh = vars.add(variable().integer());


       let  model = vars
        .maximise( xsh  - (xc + (xf -xc)/2))
        .using(default_solver)
        .with(constraint!(xb == xa +17))
        .with(constraint!(xc == xd -91))
        .with(constraint!(xd == xe + (xb-xe)/2))
        .solve()
        ;

       match model{
        Ok(_) => println!("OK"),
        Err(_) => println!("err"),
           }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(23982));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
