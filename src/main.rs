use std::env;

fn main() {
    dotenvy::dotenv().ok(); // Load form .env

    let environment = env::var("ENVIRONMENT").expect("ENVIRONMENT not set");
    let app_user = env::var("APP_USER").expect("APP_USER not set");

    println!("ENVIRONMENT = {}", environment);
    println!("USER = {}", app_user);
}
