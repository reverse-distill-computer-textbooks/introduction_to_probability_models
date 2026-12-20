fn renewal(outcomes: &[(usize, i64)], horizon: usize) -> Option<(i64, i64)> {
    let m = outcomes.len() as i64;
    if !(1..=4).contains(&m) || horizon > 20
        || outcomes.iter().any(|&(d,r)| !(1..=100).contains(&d) || !(-10_000..=10_000).contains(&r))
    {
        return None;
    }
    let mut total = vec![0; horizon + 1];
    for t in 1..=horizon {
        total[t] = outcomes.iter().filter(|&&(d,_)| d <= t).map(|&(d,r)|
            r * m.pow((t - 1) as u32) + total[t - d] * m.pow((d - 1) as u32)
        ).sum();
    }
    Some((total[horizon], m.pow(horizon as u32)))
}

fn literal(outcomes: &[(usize, i64)], horizon: usize) -> i64 {
    let n = outcomes.len();
    (0..n.pow(horizon as u32)).map(|mut trace| {
        let (mut time, mut reward) = (0, 0);
        for _ in 0..horizon {
            let (d, r) = outcomes[trace % n];
            trace /= n;
            time += d;
            if time > horizon {
                break;
            }
            reward += r;
        }
        reward
    }).sum()
}

fn main() {
    let mut fixtures = 0;
    for count in 1_usize..=3 {
        for mut sequence in 0..9_usize.pow(count as u32) {
            let outcomes = (0..count).map(|_| {
                let digit = sequence % 9;
                sequence /= 9;
                (1 + digit / 3, [-2, 0, 3][digit % 3])
            }).collect::<Vec<_>>();
            for h in 0..6 {
                assert_eq!(renewal(&outcomes, h), Some((literal(&outcomes, h), (count as i64).pow(h as u32))));
                fixtures += 1;
            }
        }
    }
    assert_eq!(renewal(&[], 0), None);
    assert_eq!(renewal(&[(0, 1)], 3), None);
    assert_eq!(renewal(&[(1, 10001)], 0), None);
    assert_eq!(renewal(&[(1, 1)], 21), None);
    let (a, b) = renewal(&[(1, 2), (3, 5)], 4).unwrap();
    println!("renewal fixtures={fixtures} example={a}/{b}");
}
