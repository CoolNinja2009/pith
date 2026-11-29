use pith_core::next_word;

use crate::common;

const TAIL_CHARS: usize = 40;

pub(crate) fn tail(text: &str) -> String {
    common::tail(text, TAIL_CHARS)
}

pub(crate) fn word_count(text: &str) -> usize {
    let mut rest = text;
    let mut count = 0;
    loop {
        let word = next_word(rest);
        if word.trim().is_empty() {
            return count;
        }
        count += 1;
        rest = &rest[word.len()..];
    }
}

pub(crate) fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}
