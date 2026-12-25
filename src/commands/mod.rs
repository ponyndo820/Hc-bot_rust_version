mod ping;
pub fn handle(text: &str) -> Option<String> {
  match text.trim() {
    "ping" => Some(ping::run()),
    _ => None,
  }
}