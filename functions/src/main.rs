fn main() {
    println!("{:?}", apply_to_jobs(35, "Developer"));
    println!("{}", is_even(2));
    println!("{:?}", alphabets("aardvark"));
}

fn apply_to_jobs(number: i32, title: &str) -> () {
    println!("I'm applying to {number} {title} jobs");
}

fn is_even(number: i32) -> bool {
    if number%2 == 0{
        true
    }else{
        false
    }
}

fn alphabets(text: &str) -> (bool, bool){
    let vol_check: bool = if text.contains("a"){true}else{false};
    let z_check = if text.contains("z"){true}else{false};
    (vol_check, z_check)
}