// TODO Reviewed ??-??-2026.

//! Shared offline checks for the ownership workshop.

mod exercise;

use exercise::Reading;
use exercise::first_token;
use exercise::inspect;
use exercise::valid_prefix;

/// Returning the same allocation rules out copying the owner and dropping it.
#[test]
fn keeps_the_original_owner() {
    let message = String::from("café");
    let original = message.as_ptr();
    let (mut owner, count) = inspect(message);
    assert_eq!(owner, "café");
    assert_eq!(count, 5);
    assert_eq!(owner.as_ptr(), original);
    owner.push('!');
    assert_eq!(owner, "café!");
}

/// A token is a subslice of the input, even after leading Unicode whitespace.
#[test]
fn token_borrows_the_input() {
    let select: fn(&str) -> Option<&str> = first_token;
    let mut owner = String::from("blue sky");
    let token = select(&owner).expect("two words have a first token");
    assert_eq!(token, "blue");
    assert_eq!(token.as_ptr(), owner.as_ptr());
    owner.push('!');
    assert_eq!(owner, "blue sky!");

    let words = "　café\tthé";
    let token = select(words).expect("a word follows the leading space");
    assert_eq!(token, "café");
    assert_eq!(token.as_ptr(), words.trim_start().as_ptr());
}

/// Empty and whitespace-only input contain no token.
#[test]
fn handles_absent_tokens() {
    assert_eq!(first_token(""), None);
    assert_eq!(first_token(" \n\t　"), None);
    assert_eq!(first_token("one"), Some("one"));
}

/// The first invalid entry ends the prefix, even if a later record is valid.
#[test]
fn prefix_borrows_the_original_records() {
    let select: fn(&[Reading]) -> &[Reading] = valid_prefix;
    let mut records = vec![
        Reading { valid: true },
        Reading { valid: false },
        Reading { valid: true },
    ];
    let prefix = select(&records);
    assert_eq!(prefix, &records[..1]);
    assert_eq!(prefix.as_ptr(), records.as_ptr());
    records[1].valid = true;
    assert_eq!(select(&records), records.as_slice());
    records[0].valid = false;
    assert!(select(&records).is_empty());
    assert!(select(&[]).is_empty());
}
