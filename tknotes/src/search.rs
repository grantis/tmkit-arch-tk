use fuzzy_matcher::skim::SkimMatcherV2;
use fuzzy_matcher::FuzzyMatcher;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub note_idx: usize,
    pub title: String,
    pub path: std::path::PathBuf,
    pub matching_line: String,
    pub line_number: usize,
    pub score: i64,
}

pub fn search(query: &str, notes: &[crate::notes::Note]) -> Vec<SearchResult> {
    if query.is_empty() {
        return Vec::new();
    }

    let matcher = SkimMatcherV2::default();
    let mut results = Vec::new();

    for (idx, note) in notes.iter().enumerate() {
        let content = match std::fs::read_to_string(&note.path) {
            Ok(c) => c,
            Err(_) => continue,
        };

        // Score title match highly
        let title_score = matcher
            .fuzzy_match(&note.title, query)
            .map(|s| s * 3)
            .unwrap_or(0);

        // Find best matching line in content
        let mut best_line = String::new();
        let mut best_line_score: i64 = 0;
        let mut best_line_num = 0;

        for (line_num, line) in content.lines().enumerate() {
            if let Some(score) = matcher.fuzzy_match(line, query) {
                if score > best_line_score {
                    best_line_score = score;
                    best_line = line.trim().to_string();
                    best_line_num = line_num + 1;
                }
            }
        }

        let total_score = title_score + best_line_score;
        if total_score > 0 {
            results.push(SearchResult {
                note_idx: idx,
                title: note.title.clone(),
                path: note.path.clone(),
                matching_line: if best_line.is_empty() {
                    note.preview.clone()
                } else {
                    best_line
                },
                line_number: best_line_num,
                score: total_score,
            });
        }
    }

    results.sort_by(|a, b| b.score.cmp(&a.score));
    results
}

/// Plain text search for CLI output (tknotes search "query").
pub fn search_plain(query: &str, notes: &[crate::notes::Note]) -> Vec<String> {
    search(query, notes)
        .into_iter()
        .map(|r| format!("{} ({}:{})", r.title, r.path.display(), r.line_number))
        .collect()
}
