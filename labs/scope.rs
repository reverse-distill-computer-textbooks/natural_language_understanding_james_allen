//! Two scope readings of a fixed sentence over a finite relation.
fn readings(m: usize, n: usize, pairs: &[(usize, usize)]) -> (bool, bool) {
    let mut shared = vec![true; n];
    let mut separate = true;
    for i in 0..m {
        let mut any = false;
        for (j, possible) in shared.iter_mut().enumerate() {
            let choice = pairs.contains(&(i, j));
            any |= choice;
            *possible &= choice;
        }
        separate &= any;
    }
    (separate, shared.into_iter().any(|possible| possible))
}
fn test() {
    let mut cases = 0;
    for m in 0..4 {
        for n in 0..4 {
            for mask in 0..(1usize << (m*n)) {
                let pairs: Vec<_> = (0..m).flat_map(|i| (0..n).filter_map(move |j|
                    (mask & (1 << (i*n+j)) != 0).then_some((i,j)))).collect();
                let covered: std::collections::HashSet<_> =
                    pairs.iter().map(|&(i, _)| i).collect();
                let expected = (covered.len() == m,
                    (0..n).any(|k| pairs.iter().filter(|&&(_, j)| j == k).count() == m));
                let actual = readings(m,n,&pairs);
                assert_eq!(actual, expected);
                assert!(!actual.1 || actual.0);
                cases += 1;
            }
        }
    }
    println!("passed {cases} finite relations");
}
fn main() {
    if std::env::args().skip(1).eq(["--test"].into_iter()) {
        test();
    } else {
        for (label, m, n, pairs) in [
            ("split", 2, 2, &[(0,0),(1,1)][..]),
            ("empty reviewers", 0, 2, &[][..]),
            ("empty papers", 2, 0, &[][..]),
            ("both empty", 0, 0, &[][..]),
        ] {
            let (a,b) = readings(m,n,pairs);
            println!("{label}: separate={} shared={}", u8::from(a), u8::from(b));
        }
    }
}
