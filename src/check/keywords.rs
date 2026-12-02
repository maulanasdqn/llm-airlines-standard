use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

use super::finding::Finding;
use super::inline;
use super::markdown;
use crate::spec::dictionary::ProseWords;

static STATEMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bRFC\s?2119\b|\bBCP\s?14\b").expect("the pattern is a valid regex"));
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new("[A-Za-z]+").expect("the pattern is a valid regex"));

pub fn list_words(prose: &ProseWords) -> BTreeSet<String> {
    prose.keywords.iter().filter_map(|entry| entry.word.split_whitespace().next()).map(ToString::to_string).collect()
}

fn find_first_use(text: &str, keywords: &BTreeSet<String>) -> Option<(usize, String)> {
    let state = markdown::parse(text);
    if state.is_ignored {
        return None;
    }
    state.blocks.iter().flat_map(|block| block.lines.iter()).find_map(|(number, line)| {
        let cleaned = inline::strip(line);
        let found = WORD.find_iter(&cleaned).map(|word| word.as_str()).find(|word| keywords.contains(*word));
        found.map(|word| (*number, word.to_string()))
    })
}

pub fn find_missing_statement(text: &str, keywords: &BTreeSet<String>) -> Vec<Finding> {
    if STATEMENT.is_match(text) {
        return Vec::new();
    }
    let Some((line, word)) = find_first_use(text, keywords) else {
        return Vec::new();
    };
    let message = format!(
        "This file uses the keyword \"{word}\", but it does not name RFC 2119. Add one statement near the top: \"The key words MUST, MUST NOT, SHOULD, SHOULD NOT, and MAY in this file have the meanings in RFC 2119 and RFC 8174.\""
    );
    vec![Finding::new(line, "W5.8", message)]
}
