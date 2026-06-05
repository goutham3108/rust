fn main() {
    let proceed =true;
    if proceed {
        println!("Proceeding...");
    } else {
        println!("Not proceeding.");
    }

    let height = 190;
    if height > 180 {
        println!("You are tall!");
    } else if height < 160 {
        println!("You are short.");
    } else {
        println!("You are average height.");
    }
}
