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
}