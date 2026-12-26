pub fn fetch_status(id: u32) -> Result<String, Box<dyn std::error::Error>> {
    let url = format!("https://orders.example/orders/{id}/status");
    let response = reqwest::blocking::get(url)?.error_for_status()?;
    Ok(response.text()?)
}
