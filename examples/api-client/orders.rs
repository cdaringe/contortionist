pub fn status(id: u32) -> Result<String, Box<dyn std::error::Error>> {
    crate::api_client::fetch_status(id)
}
