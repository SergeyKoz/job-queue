fn main() {
    let string = "string";
    let result: Result<i32, &str> = Ok(10);
    let error : Result<i32, &str>= Err("error");
    let some = Some("existing value");
    let none: Option<&str> = None;

    match string {
        "string" => {
            println!("Match pattern on string")
        }
        _ => {
            println!("Goes other way")
       }
    }

    match result {
        Ok(value) => {
            println!("Match on result: {}", value)
        }
        Err(_) => {
            println!("Won't happen")
        }
    }

    match error {
        Ok(_) => {
            println!("Won't happen")
        }
        Err(e) => {
            println!("Hit an error: {}", e)
        }
    }


    match some {
        Some(value) => {
            println!("Match on option: {}", value)
        }
        None => {
            println!("Won't happen")
        }
    }


    match none {
        Some(value) => {
            println!("Won't happen")
        }
        None => {
            println!("Hit ;one")
        }
    }
}
