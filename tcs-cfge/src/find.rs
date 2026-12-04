//! Edit > Find: which node a search for part of a name comes to next.
//!
//! Every node of the configuration, on every page, in one order -- by its
//! whole name, the top page's first, so that a search goes through a page
//! before the next -- and the next one after the last found whose own name
//! has what was typed in it, whatever the case, round to the first again
//! after the last. Apart from the window, so that what a search finds is
//! tested without one.

use crate::document::Document;
use crate::subdiagram::Qualified;

/// What a search came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The node, by its whole name, as the errors list goes to one.
    pub node: String,
    /// Which of the matches it is, from one.
    pub place: usize,
    /// How many there are.
    pub of: usize,
}

/// The next node whose name has some text in it.
///
/// # Arguments
///
/// * `document` - The configuration.
/// * `wanted`   - What was typed; any case.
/// * `after`    - The node last found, by its whole name, or `None` to
///                start from the first.
///
/// # Returns
///
/// The node found, or `None` where no name has it, or nothing was typed.
pub fn next(
    document: &Document,
    wanted: &str,
    after: Option<&str>,
) -> Option<Found> {
    let wanted = wanted.trim().to_lowercase();
    if wanted.is_empty() {
        return None;
    }
    let mut matches: Vec<String> = document
        .nodes
        .iter()
        .filter(|node| node.name.to_lowercase().contains(&wanted))
        .map(|node| Qualified::of(&node.name, &node.home).absolute())
        .collect();
    matches.sort();
    let place = after
        .and_then(|after| matches.iter().position(|m| m.as_str() > after))
        .unwrap_or(0);
    Some(Found {
        node: matches.get(place)?.clone(),
        place: place + 1,
        of: matches.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::thermostat_example;

    /// A search goes through every match in name order, whatever the case,
    /// and round to the first after the last; it finds nothing where no
    /// name has the text, or no text is given.
    #[test]
    fn a_search_goes_round_the_matches() {
        let document = thermostat_example();
        let every: Vec<String> = {
            let mut names: Vec<String> = document
                .nodes
                .iter()
                .filter(|n| n.name.to_lowercase().contains("heater"))
                .map(|n| Qualified::of(&n.name, &n.home).absolute())
                .collect();
            names.sort();
            names
        };
        assert!(every.len() >= 2, "the example has heaters: {every:?}");
        let first = next(&document, "HEATER", None).expect("a match");
        assert_eq!((first.node.as_str(), first.place), (every[0].as_str(), 1));
        assert_eq!(first.of, every.len());
        let second =
            next(&document, "heater", Some(&first.node)).expect("a match");
        assert_eq!(second.node, every[1]);
        let last = every.last().expect("one");
        let round = next(&document, "heater", Some(last)).expect("a match");
        assert_eq!(round.place, 1, "round to the first");
        assert_eq!(next(&document, "no such node", None), None);
        assert_eq!(next(&document, "  ", None), None);
    }
}
