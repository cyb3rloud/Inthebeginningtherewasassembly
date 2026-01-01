fn main()
{
    let a = [10, 20, 30, 40, 50];
    for index in 0..5
    {
        println!("Index {index} contains {}", a[index]);

        }
    let a = [100, 200, 300, 400, 500];

    // .iter() goes through the values, .enumerate() adds the index
    for (index, value) in a.iter().enumerate() {
        println!("Index {index} contains {value}");
    }
}