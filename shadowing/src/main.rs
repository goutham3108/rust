fn main(){
    let mut height = 190;
    height = height - 20;
    let result = if height > 180 {
        "You are tall!"
    } else if height < 160 {
        "You are short."
    } else {
        "You are average height."
    };
    println!("{}", result);
    //Shadowing to different type
    //string to boolean
    let health= if height>180 {"good"} else {"unknown"};
    let health =if height>180 {true} else {false};
    println!("Health is {}", health);
}