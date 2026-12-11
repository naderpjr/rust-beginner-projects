use reqwest::blocking::Client;
use serde_json::Value;
use std::error::Error;
use std::io::{self, Write};

fn main() -> Result<(), Box<dyn Error>> {
    println!("Weather CLI");

    print!("\nEnter city: ");
    io::stdout().flush()?;

    let mut city = String::new();
    io::stdin().read_line(&mut city)?;

    let city = city.trim();

    if city.is_empty() {
        println!("Please enter a city name.");
        return Ok(());
    }

    let client = Client::new();

    let geo: Value = client
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query(&[
            ("name", city),
            ("count", "1"),
            ("language", "en"),
            ("format", "json"),
        ])
        .send()?
        .error_for_status()?
        .json()?;

    let location = match geo["results"]
        .as_array()
        .and_then(|results| results.first())
    {
        Some(location) => location,
        None => {
            println!("City not found.");
            return Ok(());
        }
    };

    let city_name = location["name"].as_str().unwrap_or(city);
    let country = location["country"].as_str().unwrap_or("Unknown");

    let latitude = location["latitude"].as_f64().ok_or("Invalid latitude")?;

    let longitude = location["longitude"].as_f64().ok_or("Invalid longitude")?;

    let weather: Value = client
        .get("https://api.open-meteo.com/v1/forecast")
        .query(&[
            ("latitude", latitude.to_string()),
            ("longitude", longitude.to_string()),
            (
                "current",
                "temperature_2m,relative_humidity_2m,apparent_temperature,weather_code,wind_speed_10m".to_string(),
            ),
            ("timezone", "auto".to_string()),
        ])
        .send()?
        .error_for_status()?
        .json()?;

    let current = &weather["current"];

    let temperature = current["temperature_2m"]
        .as_f64()
        .ok_or("Temperature unavailable")?;

    let feels_like = current["apparent_temperature"]
        .as_f64()
        .ok_or("Feels-like temperature unavailable")?;

    let humidity = current["relative_humidity_2m"]
        .as_u64()
        .ok_or("Humidity unavailable")?;

    let wind_speed = current["wind_speed_10m"]
        .as_f64()
        .ok_or("Wind speed unavailable")?;

    let weather_code = current["weather_code"].as_u64().unwrap_or(0);

    let condition = match weather_code {
        0 => "Clear Sky",
        1 => "Mainly Clear",
        2 => "Partly Cloudy",
        3 => "Overcast",
        45 | 48 => "Foggy",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        71..=77 => "Snow",
        80..=82 => "Rain Showers",
        85..=86 => "Snow Showers",
        95..=99 => "Thunderstorm",
        _ => "Unknown",
    };

    let time = current["time"].as_str().unwrap_or("Unknown");

    println!("\nWeather in {}, {}\n", city_name, country);

    println!("Temperature: {:.1}°C", temperature);
    println!("Condition: {}", condition);
    println!("Feels like: {:.1}°C", feels_like);
    println!("Humidity: {}%", humidity);
    println!("Wind speed: {:.1} km/h", wind_speed);

    println!("\nUpdated: {}", time);
    println!("Weather data: Open-Meteo");

    Ok(())
}
