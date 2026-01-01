fn main() {
    let v = vec![1,2,3];

    println!("vector = {:?}", v[0]);

    let mut even = vec![2,4,6,8,10];
    println!("Original Even Vector: {:?}", even);

    //Let us ad new elements to the vector
    even.push(12);
    even.push(34);
    even.push(56);
    even.push(78);

    println!("Updated Even Vector: {:?}", even);
}
