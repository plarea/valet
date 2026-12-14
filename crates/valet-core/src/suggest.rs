//! "Did you mean …?" suggestions for misspelled names.

/// The candidate closest to `name`, if it is within two edits (ignoring case).
pub fn closest<'a>(name: &str, candidates: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let name = name.to_lowercase();
    candidates
        .into_iter()
        .map(|candidate| (edit_distance(&name, &candidate.to_lowercase()), candidate))
        .filter(|(distance, _)| *distance <= 2)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

/// Levenshtein distance between two strings, by characters.
#[must_use]
pub fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    let mut current = vec![0; b.len() + 1];
    for (i, ca) in a.chars().enumerate() {
        current[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(ca != *cb);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_distances() {
        assert_eq!(edit_distance("subtitel", "subtitle"), 2);
        assert_eq!(edit_distance("", "id"), 2);
        assert_eq!(edit_distance("title", "title"), 0);
    }

    #[test]
    fn closest_candidate() {
        let names = ["clipboard", "apps", "browser-tabs"];
        assert_eq!(closest("clipbaord", names), Some("clipboard"));
        assert_eq!(closest("CLIPBOARD", names), Some("clipboard"));
        assert_eq!(closest("weather", names), None);
    }
}
