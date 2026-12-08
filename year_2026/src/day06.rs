use aoc_utils::Position;
use petgraph::algo::dijkstra;
use petgraph::graphmap::UnGraphMap;
use std::collections::HashMap;

#[derive(Debug)]
struct Griddy {
    origin: Position,
    u: Position,
    v: Position,
}

impl Griddy {
    fn from_coords_ref(refs: [(Position, Position); 3]) -> Self {
        let from = refs.map(|(pos, _)| pos);
        let to = refs.map(|(_, pos)| pos);

        let delta_f_1 = from[1] - from[0];
        let delta_f_2 = from[2] - from[0];

        let delta_t_1 = to[1] - to[0];
        let delta_t_2 = to[2] - to[0];
        /*println!(
            "Refs:{:?}\n{:?}, {:?}, {:?}, {:?}",
            refs, delta_f_1, delta_f_2, delta_t_1, delta_t_2
        );*/

        let det = delta_t_1.x * delta_t_2.y - delta_t_2.x * delta_t_1.y;

        // Matrix (detl1,delf2) * (delt
        let u = Position::new(
            (delta_f_1.x * delta_t_2.y + delta_f_2.x * -delta_t_1.y) / det,
            (delta_f_1.y * delta_t_2.y + delta_f_2.y * -delta_t_1.y) / det,
        );
        /*println!(
            "{}, {}",
            delta_f_1.x * delta_t_2.y + delta_f_2.x * -delta_t_1.y,
            delta_f_1.y * delta_t_2.y + delta_f_2.y * -delta_t_1.y
        );*/
        let v = Position::new(
            (delta_f_1.x * -delta_t_2.x + delta_f_2.x * delta_t_1.x) / det,
            (delta_f_1.y * -delta_t_2.x + delta_f_2.y * delta_t_1.x) / det,
        );
        /*println!(
            "{}, {}",
            delta_f_1.x * -delta_t_2.x + delta_f_2.x * delta_t_1.x,
            delta_f_1.y * -delta_t_2.x + delta_f_2.y * delta_t_1.x
        );*/
        //println!("Det:{}, u:{:?}, v:{:?}", det, u, v);
        // P0 - to0.x * ->u - to0.y * ->v  (
        let origin = Position::new(
            from[0].x - to[0].x * u.x - to[0].y * v.x,
            from[0].y - to[0].x * u.y - to[0].y * v.y,
        );

        Griddy { origin, u, v }
    }

    // pos (x,y) -> pos(x,y) * u->  = pos.x*u.x + pos.y*u.y
    fn translate_coord(&self, pos: Position) -> Position {
        let sub_orig = pos - self.origin;
        Position::new(
            sub_orig.x * self.u.x + sub_orig.y * self.u.y,
            sub_orig.x * self.v.x + sub_orig.y * self.v.y,
        )
    }
}

fn get_edges(s: &str) -> Vec<(usize, usize)> {
    let nbs: Vec<usize> = s
        .split('-')
        .flat_map(|x| x.split(','))
        .map(|nb| nb.parse::<usize>().expect("A Number"))
        .collect();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    nbs.iter().for_each(|&nb| {
        if nbs[0] != nb {
            edges.push((nbs[0], nb))
        }
    });
    //println!("{}, {:?}", s, edges);

    edges
}

pub fn part1(input: &str) -> usize {
    let mut graph = UnGraphMap::<_, ()>::from_edges(input.lines().flat_map(|line| get_edges(line)));
    while graph.node_count() > 1 {
        //println!("{:?}", graph);
        let to_remove: Vec<usize> = graph
            .nodes()
            .filter_map(|node| {
                if graph.neighbors(node).count() < 4 {
                    Some(node)
                } else {
                    None
                }
            })
            .collect();
        for node in to_remove {
            graph.remove_node(node);
        }
    }
    graph.nodes().next().expect("The last One")
}

pub fn part2(input: &str) -> usize {
    let mut coords: HashMap<usize, Position> = HashMap::new();
    //need to find orientation
    let graph = UnGraphMap::<_, ()>::from_edges(input.lines().flat_map(|line| get_edges(line)));
    let corners: Vec<usize> = graph
        .nodes()
        .filter_map(|node| {
            if graph.neighbors(node).count() == 2 {
                Some(node)
            } else {
                None
            }
        })
        .collect();
    let corner = corners[0];
    let dist_from_corner_1 = dijkstra(&graph, corner, None, |_| 1usize);
    let other_corner = corners
        .iter()
        .copied()
        .filter(|&node| node != corner)
        .min_by_key(|node| dist_from_corner_1[node])
        .expect("MIN CORNER");
    let dist_from_corner_2 = dijkstra(&graph, other_corner, None, |_| 1usize);
    let diff_1_2 = dist_from_corner_1[&other_corner];
    graph.nodes().for_each(|node| {
        let r = (dist_from_corner_1[&node] + dist_from_corner_2[&node] - diff_1_2) / 2;
        let c = (dist_from_corner_1[&node] + diff_1_2 - dist_from_corner_2[&node]) / 2;
        coords.insert(node, Position::new(r as i32, c as i32));
    });

    let reference: [(Position, Position); 3] = [
        (coords[&1usize], Position::new(47, 30)),
        (coords[&2usize], Position::new(29, 59)),
        (coords[&3usize], Position::new(56, 35)),
    ];
    /*let reference: [(Position, Position); 3] = [
        (coords[&1usize], Position::new(11, 20)),
        (coords[&2usize], Position::new(10, 22)),
        (coords[&3usize], Position::new(12, 20)),
    ];*/
    let grid = Griddy::from_coords_ref(reference);
    //println!("{:?}, {:?}", coords, grid);
    let result = grid.translate_coord(coords[&2026usize]);
    //let result = grid.translate_coord(coords[&7usize]);
    println!("{:?}", result);

    (result.x + result.y) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_example1() {
        let input = r#"
paste
input
here
"#
        .trim();
        let result = part1(input);
        assert_eq!(result, 0);
    }

    #[test]
    fn test_part2_example1() {
        let input = r#"
paste
input
here
"#
        .trim();
        let result = part2(input);
        assert_eq!(result, 0);
    }
}
