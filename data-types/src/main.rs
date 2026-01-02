fn main() {
    let ran_num = 13_37;
    let sep_var = ran_num as i16;
    let decimal_var: f64 = 3.1455;
    let with_milk: bool = true;
    let with_sugar: bool = false;
    let is_my_type_of_coffee = with_milk && with_sugar;
    let list: [i8; 4] = [2,4,6,8];
    let tup: (i16, f64, bool, [i8; 4]) = (sep_var, decimal_var, is_my_type_of_coffee, list);
    println!("{:?}", tup);
}
