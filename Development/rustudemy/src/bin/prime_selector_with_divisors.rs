fn main() {
    let x = 8;
    let mut is_prime =true;
    let mut divisors = Vec::new(); // A list to store the divisors we find
    //Check out numbers less than 2 because they are never prime
    if x < 2
    {
        is_prime = false;
    }
    else {
    //We use a 'loop' to try dividing x by every number
        //starting from 2 up until x-1
        for i in 2..x {
            if x%i == 0 {
                //If the remainder is 0, we found a divisor!
                //Let us save the divisor to our list
                divisors.push(i);
                is_prime = false;
            }
        }
    }
    if divisors.is_empty() {
        println!("{x} is prime");
    } else {
        println!("{x} is not prime, divisors are: {:?}", divisors);
    }
}