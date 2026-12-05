// https://github.com/maiks1989/AtcoderRust

use proconio::input;

fn main() {
    input! {
        a: f64,
        b: f64,
    }
    let a: f64 = a * 2.54;

    dbg!(a, b);

    if a > b {
        println!("A");
    } else {
        println!("B");
    }
}
