use base64::Engine;

/// Converts PNG avatar bytes into a base64 data URL for <img> tag display.
pub fn avatar_to_data_url(avatar: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(avatar);
    format!("data:image/png;base64,{}", b64)
}
