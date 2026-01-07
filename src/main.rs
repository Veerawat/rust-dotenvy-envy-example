use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Config {
    environment: String,
    app_user: String,
    port: u16,
}

fn main() {
    dotenvy::dotenv().ok(); // Load from .env

    let config: Config = envy::from_env().expect("Failed to load config");

    println!("{:?}", config.app_user);
    println!("{:?}", config.environment);
    println!("{:?}", config.port);
}
