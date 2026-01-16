/// Default words per minute for speed reading
pub const DEFAULT_WPM: u32 = 360;

/// Common section titles found in academic papers
pub const COMMON_SECTIONS: &[&str] = &[
    "Abstract",
    "Introduction",
    "Related Work",
    "Methodology",
    "Methods",
    "Results",
    "Discussion",
    "Conclusion",
    "References",
    "Bibliography",
    "Acknowledgments",
    "Appendix",
];

/// Number of words per chunk in text preview
pub const PREVIEW_CHUNK_SIZE: usize = 20;

/// Maximum words to include in a section title
pub const MAX_SECTION_TITLE_WORDS: usize = 5;

/// Maximum section number length (e.g., "1", "12", "123")
pub const MAX_SECTION_NUMBER_LENGTH: usize = 3;
