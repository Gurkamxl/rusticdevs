use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::io::{stdin, stdout, Write};

#[derive(Debug, Serialize, Deserialize)]
struct Rates {
    rates: serde_json::Map<String, f64>,
}

async fn fetch_exchange_rate(base_currency: &str, target_currency: &str) -> Result<f64, Box<dyn Error>> {
    let url = format!("https://api.exchangerate-api.com/v4/latest/{}", base_currency);
    let response = Client::new().get(&url).send().await?;
    let body = response.text().await?;
    let data: Response = serde_json::from_str(&body)?;
    Ok(*data.rates.get(target_currency).unwrap_or(&1.0))
}

async fn convert_currency(amount: f64, from_currency: &str, to_currency: &str) -> Result<f64, Box<dyn Error>> {
    let exchange_rate = fetch_exchange_rate(from_currency, to_currency).await?;
    Ok(amount * exchange_rate)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("Enter the amount to convert:");
    let mut amount_input = String::new();
    stdin().read_line(&mut amount_input).expect("Failed to read input");
    let amount: f64 = amount_input.trim().parse().expect("Invalid input");

    println!("Enter the source currency (e.g., USD):");
    let mut from_currency = String::new();
    stdin().read_line(&mut from_currency).expect("Failed to read input");
    let from_currency = from_currency.trim().to_uppercase();

    println!("Enter the target currency (e.g., INR):");
    let mut to_currency = String::new();
    stdin().read_line(&mut to_currency).expect("Failed to read input");
    let to_currency = to_currency.trim().to_uppercase();

    let converted_amount = convert_currency(amount, &from_currency, &to_currency).await?;
    println!("{} {} = {} {}", amount, from_currency, converted_amount, to_currency);

    Ok(())
}
