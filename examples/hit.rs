fn hit(edges: &[[usize; 2]], start: usize, goal: usize, horizon: usize) -> Option<(u64, u64)> {
    let n = edges.len();
    if !(1..=16).contains(&n) || start >= n || goal >= n || horizon > 30
        || edges.iter().flatten().any(|&j| j >= n)
    {
        return None;
    }
    let mut wins = vec![0; n];
    wins[goal] = 1;
    for step in 1..=horizon {
        wins = edges.iter().enumerate().map(|(i, &[a,b])|
            if i == goal { 1 << step } else { wins[a] + wins[b] }
        ).collect();
    }
    Some((wins[start], 1 << horizon))
}

fn literal(edges: &[[usize; 2]], start: usize, goal: usize, horizon: usize) -> u64 {
    (0..1 << horizon).map(|bits| {
        let mut at = start;
        let mut seen = at == goal;
        for k in 0..horizon {
            at = edges[at][(bits >> k) & 1];
            seen |= at == goal;
        }
        u64::from(seen)
    }).sum()
}

fn main() {
    let mut fixtures = 0;
    for mut trace in 0..729 {
        let mut edges = [[0; 2]; 3];
        for entry in edges.iter_mut().flatten() {
            *entry = trace % 3;
            trace /= 3;
        }
        for start in 0..3 {
            for goal in 0..3 {
                for h in 0..6 {
                    assert_eq!(hit(&edges, start, goal, h), Some((literal(&edges, start, goal, h), 1 << h)));
                    fixtures += 1;
                }
            }
        }
    }
    assert_eq!(hit(&[], 0, 0, 0), None);
    assert_eq!(hit(&[[0, 1]], 0, 0, 0), None);
    assert_eq!(hit(&[[0, 0]], 0, 0, 31), None);
    let (a, b) = hit(&[[0, 1], [0, 2], [0, 0]], 0, 2, 3).unwrap();
    println!("hitting fixtures={fixtures} example={a}/{b}");
}
