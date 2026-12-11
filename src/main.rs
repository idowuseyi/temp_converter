use std::io;

fn main() {
    // input
    // check if it's valid and which measurement
    // run the calculation
    // return the converted value

    // enum temp_kind {
    //     C,
    //     F,
    // }

    
    // println!("Welcome to TEMPERATURE CONVERTER!!! \n Input your temperature value in this format: \n 32C or 32c - [TEMP_VALUE]C for celcius \n 58F or 58f - [TEMP_VALUE]F for Fahrenheit values")
    println!("Welcome to TEMPERATURE CONVERTER!!! \n Input F or f for conversion from Fahrenheit to Celcius \n C or c for conversion from Celcius to Fahrenheit... ");
    let mut temp_kind = String::new();

    io::stdin()
    .read_line(&mut temp_kind)
    .expect("Failed to read line");

    let temp_kind = match temp_kind.trim() {
        "C" | "c" => "°C",
        "F" | "f" => "°F",
        _ => {
            println!("Invalid temperature type selected");
            return;
        }
    };

    println!("Input your temperature value to be converted... e.g -32.4");
    let mut temp = String::new();

    io::stdin()
    .read_line(&mut temp)
    .expect("Failed to read line");

    let temp: f32 = match temp.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid temperature value! Try again");
            return;
        },
    };

    let temp_value: f32;
    if temp_kind == "°F" {
        temp_value = (temp - 32.0) / 1.8;
        println!("Your temperature value to be converted is {temp}{temp_kind}\n Your temperature in Celcius = {temp_value}°C");
    } else {
        temp_value = (temp * 1.8) + 32.0;
        println!("Your temperature value to be converted is {temp}{temp_kind}\n Your temperature in Fahrenheit = {temp_value}°F");
    }
}
