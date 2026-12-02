use std::path::Path;

use regex::{Regex, RegexBuilder};

use super::code_rules::SourceView;
use super::files::{build_glob, to_root_path};
use super::finding::Finding;
use super::name_rules::CodeContext;

const INLINE_TEST_MESSAGE: &str = "This source file has a test. A test is a different topic from the code that it tests. Move the test to a separate test file that the language profile names.";

fn is_test_file(path: &Path, context: &CodeContext) -> bool {
    let text = format!("/{}", to_root_path(path, &context.standard.root));
    context.profile.test_files.iter().filter_map(|pattern| build_glob(pattern)).any(|glob| glob.is_match(&text))
}

fn build_marker(pattern: &str) -> Option<Regex> {
    RegexBuilder::new(pattern).multi_line(true).build().ok()
}

pub fn find(view: &SourceView, path: &Path, context: &CodeContext) -> Vec<Finding> {
    if is_test_file(path, context) {
        return Vec::new();
    }
    let first_offset = context
        .profile
        .test_markers
        .iter()
        .filter_map(|pattern| build_marker(pattern))
        .filter_map(|marker| marker.find(&view.code_text).map(|found| found.start()))
        .min();
    first_offset
        .map(|offset| Finding::new(view.get_line_number(offset), "C5.8", INLINE_TEST_MESSAGE.to_string()))
        .into_iter()
        .collect()
}
