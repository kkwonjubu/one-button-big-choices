//! G14 check 3, the part the team added in part 17: the word set that the screens of Frontline
//! Swap draw. Without the Korean build option it is the English file and holds no Hangul letter,
//! so the Korean word file that the English `.wasm` carries for the glyph plan is never drawn.
//! With the Korean build option the same test checks the other way: the active set is the Korean
//! file, and it does hold Hangul letters.

use frontline_swap::board::words::{Lang, ENGLISH, KOREAN};

fn is_hangul(c: char) -> bool {
    matches!(c, '\u{1100}'..='\u{11FF}' | '\u{3130}'..='\u{318F}' | '\u{AC00}'..='\u{D7AF}')
}

#[test]
fn the_active_word_set_of_the_english_build_holds_no_hangul() {
    let active = Lang::active().file();
    let hangul = active.chars().filter(|c| is_hangul(*c)).count();
    if cfg!(feature = "korean") {
        assert_eq!(active, KOREAN, "with the Korean build option the screens draw the Korean set");
        assert!(hangul > 0, "the Korean set holds Hangul letters");
        println!("Frontline Swap, Korean build: the active word set is the Korean file, {hangul} Hangul letters");
    } else {
        assert_eq!(active, ENGLISH, "without the Korean build option the screens draw the English set");
        assert_eq!(hangul, 0, "the active word set of the English build holds no Hangul letter");
        println!("Frontline Swap, English build: the active word set is the English file, 0 Hangul letters");
    }
}
