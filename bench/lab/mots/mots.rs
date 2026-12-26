use std::collections::HashMap;

fn main() {
    let n: i64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut counts: HashMap<String, i64> = HashMap::new();
    let mut x: i64 = 42;
    for _ in 0..n {
        x = (x * 1103515245 + 12345) % 2147483648;
        *counts.entry(format!("mot{}", x / 65536 % 5000)).or_insert(0) += 1;
    }
    let (mut best, mut most) = ("", 0);
    for (word, &c) in &counts {
        if c > most || c == most && word.as_str() < best {
            best = word;
            most = c;
        }
    }
    println!("{} {best} {most}", counts.len());
}
