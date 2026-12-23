mod config;
mod constants;
mod parser;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let values = config::get_values()?;
    println!("{values:#?}");
    Ok(())
}
