fn main() {
    let x = 100;
    let y = 200;
    let z = 150;

    let max;

    if (x>y) && (x>z)
    {
        max = x;
    }
    else if y>x && y>z
    {
        max = y;
    }
    else
    {
        max = z;
    }
    println!("{max} is the Maximum value");
}