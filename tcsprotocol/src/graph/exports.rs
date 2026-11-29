//! What of an included file may be joined from outside it.
//!
//! An included file is a page of the configuration -- tcs-cfge draws it as a
//! box on the page that includes it, opened into a page of its own -- and its
//! `exports` section is the box's edge: for each of the four terminals, the
//! nodes inside it whose terminal of that name a line from outside may reach.
//! A line that crosses into or out of an included file at a node it does not
//! export is refused by [`crate::graph::Graph::check`], saying which list to
//! add the node to.
//!
//! Stated in the file rather than worked out from the lines that happen to
//! cross it, because an edge is something a reader of the file can check: a
//! page whose insides anything outside may reach has no edge at all, and one
//! line drawn to the wrong node across it is a line nothing would question.
//! The links themselves are written as they always were, node to node, a
//! node's name being its own in every file; so nothing aboard reads this, and
//! the flight software runs the same graph whether a file exports or not.
//!
//! A subdiagram may hold subdiagrams of its own, and a line is held to the
//! edge of every one it crosses: one from the top page to a node two
//! subdiagrams deep is held to both files' `exports`. So a file may export a
//! node of a subdiagram inside it, at any depth, passing it on outwards;
//! that is how a deep node is reached from outside, and the outer file's
//! list says that it is. The top file has nothing around it, and a top file
//! with an `exports` section is refused as it is read.

use serde::{Deserialize, Serialize};

/// An included file's `exports`: by terminal, the nodes whose terminal of
/// that name may be reached from another file.
///
/// ```yaml
/// exports:
///   world-in: [temp1, temp2, temp3]
///   world-out: [ambient]
/// ```
///
/// A configuration file's exports are read by its language's reader -- see
/// [`crate::graph::handler`] -- and not by serde. The derives are for
/// tcs-cfge, which keeps its document, exports and all, in a form of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Exports {
    /// Nodes whose readings may arrive from another file.
    #[serde(default, rename = "world-in")]
    pub world_in: Vec<String>,
    /// Nodes whose readings may leave for another file.
    #[serde(default, rename = "world-out")]
    pub world_out: Vec<String>,
    /// Nodes another file may send what the ground sends to.
    #[serde(default, rename = "moc-in")]
    pub moc_in: Vec<String>,
    /// Nodes whose share of what the ground sends may leave for another file.
    #[serde(default, rename = "moc-out")]
    pub moc_out: Vec<String>,
}

impl Exports {
    /// The four lists, each with the terminal it is for, in the order the
    /// terminals are named everywhere else.
    ///
    /// # Returns
    ///
    /// Each terminal's name and the nodes exported at it.
    pub fn each(&self) -> [(&'static str, &[String]); 4] {
        [
            ("world-in", &self.world_in),
            ("world-out", &self.world_out),
            ("moc-in", &self.moc_in),
            ("moc-out", &self.moc_out),
        ]
    }

    /// Whether this node's terminal of this name is exported.
    ///
    /// # Arguments
    ///
    /// * `node`     - The node's name.
    /// * `terminal` - One of the four terminals.
    ///
    /// # Returns
    ///
    /// `true` if the list for that terminal names the node; `false` for a
    /// name that is not one of the four.
    pub fn exports(&self, node: &str, terminal: &str) -> bool {
        self.each().iter().any(|(at, nodes)| {
            *at == terminal && nodes.iter().any(|n| n == node)
        })
    }

    /// Whether nothing at all is exported.
    ///
    /// # Returns
    ///
    /// `true` for four empty lists.
    pub fn is_empty(&self) -> bool {
        self.each().iter().all(|(_, nodes)| nodes.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::ConfigFormat;

    /// Reads a file's exports.
    ///
    /// # Arguments
    ///
    /// * `format` - Its language.
    /// * `text`   - The file.
    ///
    /// # Returns
    ///
    /// Its exports, or why it is refused.
    fn exports_of(format: ConfigFormat, text: &str) -> Result<Exports, String> {
        crate::graph::handler::parse(format, text)
            .map(|file| file.exports.unwrap_or_default())
            .map_err(|e| e.to_string())
    }

    /// Both spellings say the same thing.
    #[test]
    fn exports_read_the_same_in_both_spellings() {
        let yaml = exports_of(
            ConfigFormat::Yaml,
            "exports:\n  world-in: [temp1, temp2]\n  world-out: [ambient]\n",
        )
        .expect("the YAML reads");
        let xml = exports_of(
            ConfigFormat::Xml,
            "<configuration><exports><world-in>temp1</world-in>\
             <world-in>temp2</world-in><world-out>ambient</world-out>\
             </exports></configuration>",
        )
        .expect("the XML reads");
        assert_eq!(yaml, xml);
        assert!(yaml.exports("temp2", "world-in"));
        assert!(!yaml.exports("temp2", "world-out"));
        assert!(!yaml.exports("ambient", "moc-out"));
        assert!(Exports::default().is_empty());
    }

    /// A misspelled terminal is refused, rather than read as a list nothing
    /// looks at, and told the spelling.
    #[test]
    fn an_unknown_terminal_is_refused() {
        let said =
            exports_of(ConfigFormat::Yaml, "exports:\n  world_in: [temp1]\n")
                .expect_err("refused");
        assert!(said.contains("spelled world-in"), "{said}");
        let said = exports_of(
            ConfigFormat::Xml,
            "<configuration><exports><world_in>t</world_in></exports>\
             </configuration>",
        )
        .expect_err("refused");
        assert!(said.contains("spelled world-in"), "{said}");
    }
}
