use proconio::input;
use std::collections::HashSet;

fn main() {
    input! {
        n: usize,
        m: usize,
        a: [usize; n],
    }

    let s: HashSet<usize> = a.iter().copied().collect();

    let mut ans = 0;
    println!("{}", ans);
}
