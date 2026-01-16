use crate::app::{constants::COMMON_SECTIONS, models::Section};

/// Removes references section and cleans up text
#[cfg(feature = "ssr")]
pub fn remove_references(text: &str) -> String {
    use regex::Regex;

    let mut cleaned = text.to_string();

    // Remove references section header and everything after it
    if let Ok(ref_regex) = Regex::new(
        r"(?i)(?:^|\n)\s*(?:References|Bibliography|Works\s+Cited|Literature\s+Cited)\s*(?:\n|$)",
    ) {
        if let Some(mat) = ref_regex.find(&cleaned) {
            cleaned.truncate(mat.start());
            cleaned = cleaned.trim_end().to_string();
        }
    }

    // Remove inline citations like [1], [2-5], etc.
    if let Ok(citation_regex) = Regex::new(r"\[\d+(?:[-\s,]\d+)*\]") {
        cleaned = citation_regex.replace_all(&cleaned, "").to_string();
    }

    // Clean up multiple spaces
    if let Ok(space_regex) = Regex::new(r"[ \t]+") {
        cleaned = space_regex.replace_all(&cleaned, " ").to_string();
    }

    // Clean up multiple newlines
    if let Ok(newline_regex) = Regex::new(r"\n\s*\n\s*\n+") {
        cleaned = newline_regex.replace_all(&cleaned, "\n\n").to_string();
    }

    cleaned.trim().to_string()
}

#[cfg(not(feature = "ssr"))]
pub fn remove_references(text: &str) -> String {
    // Client-side: just return the text as-is
    // Reference removal happens on the server
    text.to_string()
}

/// Detects sections in the text based on common patterns
pub fn detect_sections(words: &[String]) -> Vec<Section> {
    use crate::app::constants::MAX_SECTION_TITLE_WORDS;

    if words.is_empty() {
        return vec![Section::new("Document".to_string(), 0)];
    }

    let mut sections = Vec::new();
    let mut current_section_start = 0;
    let mut current_section_title = "Introduction".to_string();

    // Look for section patterns
    for idx in 0..words.len() {
        let word = &words[idx];

        // Pattern 1: Numbered sections (e.g., "1", "2", "3" followed by a title)
        if idx > 0 && idx < words.len() - 1 {
            let prev_word = &words[idx - 1];
            let next_word = &words[idx + 1];

            if is_section_number(prev_word) && starts_with_capital(next_word) {
                let title = build_section_title(words, idx - 1, MAX_SECTION_TITLE_WORDS);

                if current_section_start < idx {
                    sections.push(Section::new(
                        current_section_title.clone(),
                        current_section_start,
                    ));
                }
                current_section_start = idx;
                current_section_title = title;
                continue;
            }
        }

        // Pattern 2: "Section" or "§" followed by number
        if idx < words.len() - 1 {
            let next_word = &words[idx + 1];
            if (word.eq_ignore_ascii_case("section") || word == "§")
                && next_word.chars().all(|c| c.is_ascii_digit())
            {
                if current_section_start < idx {
                    sections.push(Section::new(
                        current_section_title.clone(),
                        current_section_start,
                    ));
                }
                current_section_start = idx;
                let title = format!("Section {}", next_word);
                current_section_title = build_section_title_after(words, idx + 1, title);
                continue;
            }
        }

        // Pattern 3: Common section titles (standalone capitalized words)
        if starts_with_capital(word) && is_common_section(word) {
            let is_likely_header = idx == 0
                || (idx > 0 && words[idx - 1].ends_with('.'))
                || (idx > 0 && words[idx - 1].ends_with('\n'));

            if is_likely_header && current_section_start < idx {
                sections.push(Section::new(
                    current_section_title.clone(),
                    current_section_start,
                ));
                current_section_start = idx;
                current_section_title = word.clone();
                continue;
            }
        }
    }

    // Add the last section
    if current_section_start < words.len() {
        sections.push(Section::new(current_section_title, current_section_start));
    }

    // If no sections found, create a single section
    if sections.is_empty() {
        sections.push(Section::new("Document".to_string(), 0));
    }

    sections
}

/// Checks if a word is a section number
fn is_section_number(word: &str) -> bool {
    word.chars().all(|c| c.is_ascii_digit())
        && word.len() <= crate::app::constants::MAX_SECTION_NUMBER_LENGTH
}

/// Checks if a word starts with a capital letter
fn starts_with_capital(word: &str) -> bool {
    word.chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
}

/// Checks if a word matches a common section title
fn is_common_section(word: &str) -> bool {
    COMMON_SECTIONS.iter().any(|&s| word.eq_ignore_ascii_case(s))
}

/// Builds a section title from words starting at a given index
fn build_section_title(words: &[String], start_idx: usize, max_words: usize) -> String {
    let mut title_parts = vec![words[start_idx].clone()];
    let end = (start_idx + max_words + 1).min(words.len());

    for i in (start_idx + 1)..end {
        let word = &words[i];
        if starts_with_capital(word) && title_parts.len() < max_words {
            title_parts.push(word.clone());
        } else {
            break;
        }
    }

    title_parts.join(" ")
}

/// Builds a section title after a given index, prepending a prefix
fn build_section_title_after(words: &[String], start_idx: usize, prefix: String) -> String {
    let mut title_parts = vec![prefix];
    let end = (start_idx + 7).min(words.len());

    for i in (start_idx + 1)..end {
        let word = &words[i];
        if starts_with_capital(word) {
            title_parts.push(word.clone());
        } else {
            break;
        }
    }

    title_parts.join(" ")
}

/// Parses text into a vector of words
pub fn parse_words(text: &str) -> Vec<String> {
    text.split_whitespace().map(|s| s.to_string()).collect()
}
