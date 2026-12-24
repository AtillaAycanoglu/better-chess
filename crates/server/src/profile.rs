//! Cleaning what players say about themselves before others see it.

use protocol::Profile;

const MAX_NAME: usize = 20;
const MAX_LOOKS: usize = 8;
const MAX_LOOK_ID: usize = 32;

/// The name may come out empty. The database then shows `Player 0042`.
pub fn clean(profile: Profile) -> Profile {
    let words: Vec<&str> = profile.name.split_whitespace().collect();
    let name: String = words.join(" ").chars().filter(|&c| !is_hidden(c)).take(MAX_NAME).collect();
    let mut looks: Vec<(String, String)> = Vec::new();
    for (key, value) in profile.looks {
        let taken = looks.iter().any(|(k, _)| *k == key);
        if looks.len() < MAX_LOOKS && !taken && is_look_id(&key) && is_look_id(&value) {
            looks.push((key, value));
        }
    }
    Profile { name: name.trim().to_owned(), looks }
}

/// Characters that show nothing, or turn the text around them. With them a
/// name could look empty or like somebody else's.
fn is_hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{ad}' | '\u{34f}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{3164}')
        || matches!(c, '\u{180b}'..='\u{180f}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}')
        || matches!(c, '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{ffa0}')
        || matches!(c, '\u{e0000}'..='\u{e0fff}')
}

fn is_look_id(id: &str) -> bool {
    (1..=MAX_LOOK_ID).contains(&id.len())
        && id.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_cleaned() {
        let name = |s: &str| clean(Profile { name: s.into(), looks: vec![] }).name;
        assert_eq!(name("  Ada \n\t Lovelace "), "Ada Lovelace");
        assert_eq!(name("a\u{0}b\u{202e}c\u{200b}"), "abc");
        assert_eq!(name(" \u{200b} \u{3164} "), "");
        assert_eq!(name("Şampiyon Öğretmen İsmail"), "Şampiyon Öğretmen İs");
        assert_eq!(name("aaaaaaaaaaaaaaaaaaa bbb"), "aaaaaaaaaaaaaaaaaaa");
    }

    #[test]
    fn looks_are_limited() {
        let pair = |k: &str, v: &str| (k.to_owned(), v.to_owned());
        let mut looks = vec![
            pair("avatar", "rook-2"),
            pair("avatar", "again"),
            pair("Frame", "gold"),
            pair("frame", ""),
            pair("frame", &"x".repeat(33)),
        ];
        assert_eq!(
            clean(Profile { name: String::new(), looks: looks.clone() }).looks,
            [pair("avatar", "rook-2")]
        );
        looks.extend((0..20).map(|i| pair(&format!("k{i}"), "v")));
        assert_eq!(clean(Profile { name: String::new(), looks }).looks.len(), MAX_LOOKS);
    }
}
