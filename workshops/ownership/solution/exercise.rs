// TODO Reviewed ??-??-2026.

/// One reading in arrival order.
#[derive(Debug, PartialEq)]
pub struct Reading {
    /// Whether this reading passed validation.
    pub valid: bool,
}

/// Count the bytes in a message.
fn byte_count(message: &str) -> usize {
    message.len()
}

/// Return the original message and its byte count.
pub fn inspect(message: String) -> (String, usize) {
    let count = byte_count(&message);
    (message, count)
}

/// Borrow the first nonempty token separated by Unicode whitespace.
pub fn first_token(message: &str) -> Option<&str> {
    message.split_whitespace().next()
}

/// Borrow the longest prefix before the first invalid reading.
pub fn valid_prefix(readings: &[Reading]) -> &[Reading] {
    let end = readings
        .iter()
        .position(|reading| !reading.valid)
        .unwrap_or(readings.len());
    &readings[..end]
}
