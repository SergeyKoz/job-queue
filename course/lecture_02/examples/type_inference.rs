use std::any::type_name_of_val;

fn main() {
    let condition = 10;
    let opt = if condition > 10 {
        Some(1)
    } else {
        None
    };
    println!("{:?}", type_name_of_val(&opt));
}
