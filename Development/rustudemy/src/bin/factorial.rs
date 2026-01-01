fn main () {
    let n = 5;
    let mut i = 1;
    let mut k = 1;

    while i <= n
    {
        k = k * i;
        i += 1
    }
    println!("Factorial result is {k}");
}
