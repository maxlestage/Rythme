fn made(n: usize, a: usize, b: usize) -> Vec<f64> {
    (0..n * n).map(|k| ((k * a + b) % 10) as f64).collect()
}

fn times(a: &[f64], b: &[f64], n: usize) -> Vec<f64> {
    let mut c = Vec::new();
    for i in 0..n {
        for j in 0..n {
            let mut s = 0.0;
            for k in 0..n {
                s += a[i * n + k] * b[k * n + j];
            }
            c.push(s);
        }
    }
    c
}

fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let c = times(&made(n, 7, 1), &made(n, 3, 2), n);
    println!("{} {} {}", c[0] as i64, c[n * n - 1] as i64, c.iter().sum::<f64>() as i64);
}
