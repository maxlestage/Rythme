fn main() {
    let n: i64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let (mut best, mut start) = (0, 0);
    for i in 1..n {
        let (mut x, mut steps) = (i, 0);
        while x != 1 {
            x = if x % 2 == 0 { x / 2 } else { 3 * x + 1 };
            steps += 1;
        }
        if steps > best {
            best = steps;
            start = i;
        }
    }
    println!("{start} {best}");
}
