use dotenv::dotenv;
use reqwest::Error;
use std::env;

pub fn api() -> Result<(), Error> {
    println!("Type a location: ");
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");
    let input = input.trim();

    dotenv().ok();
    let api_key = env::var("WEATHER_API_KEY").expect("WEATHER_API_KEY not set");
    let request_url = format!("http://api.weatherapi.com/v1/current.json?key={api_key}&q={input}");

    let response = reqwest::blocking::get(request_url)?.text()?;

    println!("API CALLED");
    println!("{}", response);
    Ok(())
}
