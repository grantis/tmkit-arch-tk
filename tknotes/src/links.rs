/// Extract all [[note name]] wiki-link targets from note content.
pub fn extract_links(content: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut i = 0;
    let bytes = content.as_bytes();
    let len = bytes.len();

    while i + 1 < len {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            i += 2;
            let start = i;
            while i + 1 < len && !(bytes[i] == b']' && bytes[i + 1] == b']') {
                i += 1;
            }
            if i + 1 < len {
                let target = &content[start..i];
                if !target.is_empty() {
                    links.push(target.to_string());
                }
                i += 2;
            }
        } else {
            i += 1;
        }
    }

    links.sort();
    links.dedup();
    links
}

/// Given a line of text, find the [[link]] target nearest to the given
/// character offset. Returns None if no link is at/near that position.
pub fn link_at_offset(line: &str, col: usize) -> Option<String> {
    let mut i = 0;
    let bytes = line.as_bytes();
    let len = bytes.len();

    while i + 1 < len {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            let link_start = i;
            i += 2;
            let target_start = i;
            while i + 1 < len && !(bytes[i] == b']' && bytes[i + 1] == b']') {
                i += 1;
            }
            let link_end = i + 2;
            let target = &line[target_start..i];
            if col >= link_start && col < link_end && !target.is_empty() {
                return Some(target.to_string());
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    None
}
