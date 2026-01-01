#[derive(Debug)]
struct Person
{
    name: String,
    age: i32,
    height: u8,
    is_student: bool
}
fn main()
{
   let person1 = Person {
       name: String::from("Alice"),
       age: 25,
       height: 168,
       is_student: true,
   };
    let person2 = Person {
        name: String::from("Benjamin"),
        age: 29,
        height: 160,
        is_student: false,
    };

    println!("Name: {}", person1.name);
    println!("age: {}", person1.age);
    println!("height: {}", person1.height);
    println!("is_student: {}", person1.is_student);

    println!("{:#?}", person1);
    println!("{:?}", person2);

}