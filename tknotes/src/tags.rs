/// Extract all #tag occurrences from note content.
/// Tags must start with # followed by one or more word characters.
pub fn extract_tags(content: &str) -> Vec<String> {
    let mut tags = Vec::new();
    let mut chars = content.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '#' {
            let tag: String = chars
                .by_ref()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect();
            if !tag.is_empty() {
                tags.push(tag);
            }
        }
    }

    tags.sort();
    tags.dedup();
    tags
}

/// Return all unique tags across the given list of tag vecs, with note counts.
pub fn all_tags(notes_tags: &[Vec<String>]) -> Vec<(String, usize)> {
    let mut map: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for tags in notes_tags {
        for tag in tags {
            *map.entry(tag.clone()).or_insert(0) += 1;
        }
    }
    let mut result: Vec<(String, usize)> = map.into_iter().collect();
    result.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    result
}
