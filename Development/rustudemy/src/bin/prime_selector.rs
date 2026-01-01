fn main() {
    let x = 7;
    let mut is_prime =true;

    //Check out numbers less than 2 because they are never prime
    if x < 2 {
        is_prime = false;
    }
    else {
        //We use a 'loop' to try dividing x by every number
        //starting from 2 up until x-1
        for i in 2..x {
            if x%i == 0 {
                //If the remainder is 0, we found a divisor!
                //That means it is NOT prime
                is_prime = false;
                break;
            }
        }
    }
    if is_prime{
        println!("{x} is a prime number");
    } else{
        println!("{x} is not a prime number");
    }
}