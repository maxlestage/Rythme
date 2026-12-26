fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut prime = vec![true; n + 1];
    for i in 2..=n {
        if prime[i] && i * i <= n {
            let mut j = i * i;
            while j <= n {
                prime[j] = false;
                j += i;
            }
        }
    }
    let (mut found, mut greatest) = (0, 0);
    for i in 2..=n {
        if prime[i] {
            found += 1;
            greatest = i;
        }
    }
    println!("{found} {greatest}");
}
