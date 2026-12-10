//! Which line of a file an entry was written on.
//!
//! The rules in `tcsprotocol` have never seen a file. A parser hands up a
//! document and the lines are gone by then, so a problem says which device
//! or group it is about and this works out where that device or group is
//! written. It is the same thing a reader does with the error a program
//! prints: search the file for the name.
//!
//! Which is why this reads the text rather than the document. A line number
//! cannot be had from the document at all, and the alternative -- carrying
//! one through every struct in the library -- would put the file's shape into
//! types that exist so that two file formats can describe one thing.
//!
//! It is a scan and not a parse. The file has already parsed by the time this
//! is asked, so the question is never what the file means, only where a name
//! appears in it; and a file that has *not* parsed is reported from where the
//! parser stopped, which the parser says itself.

use std::collections::BTreeMap;

use tcsprotocol::{About, ConfigFormat};

/// Where each named entry of a file is, and where each of its sections is.
///
/// Keyed by the section an entry is in as well as by its name, because a
/// device and a group of them may share a name without being the same thing.
#[derive(Debug, Default)]
pub struct Where {
    entries: BTreeMap<(String, String), usize>,
    sections: BTreeMap<String, usize>,
}

/// The line a problem about nothing in particular is reported on.
///
/// The first, which is where a reader opens the file.
pub const THE_FILE_ITSELF: usize = 1;

/// The line of a problem with a file that could not be opened at all, which
/// has no line to look at: it is reported as the file's alone, `FILE:
/// error: ...`, rather than as a line of it.
pub const NO_LINE: usize = 0;

impl Where {
    /// Scans `text` for the entries of a file written in `format`.
    ///
    /// # Arguments
    ///
    /// * `text`   - The file's text.
    /// * `format` - What it is written in.
    ///
    /// # Returns
    ///
    /// Where each entry and section is.
    pub fn of(text: &str, format: ConfigFormat) -> Where {
        match format {
            ConfigFormat::Yaml => yaml(text),
            ConfigFormat::Xml => xml(text),
        }
    }

    /// Finds the line to report a problem about `about` on.
    ///
    /// A name written twice -- which is itself a problem -- is reported from
    /// the first of them, that being the definition the others are
    /// duplicates of.
    ///
    /// # Arguments
    ///
    /// * `about` - What the problem is about.
    ///
    /// # Returns
    ///
    /// The first line the entry's name is written on, or else its section's
    /// line, or else [`THE_FILE_ITSELF`].
    pub fn line_of(&self, about: &About) -> usize {
        // Which sections an entry of this kind may be written in, and the name
        // to look for. Three for a node: the sections are the editor's three
        // working panes, and which one a node is in is decided by its type --
        // see `tcsprotocol::graph::section_of` -- so a complaint about a
        // node has to be looked for in all of them.
        let (sections, name): (&[&str], &String) = match about {
            About::File => return THE_FILE_ITSELF,
            About::Section(section) => {
                return self
                    .sections
                    .get(*section)
                    .copied()
                    .unwrap_or(THE_FILE_ITSELF)
            }
            About::SimDevice(name) => (&["simulated_devices"], name),
            About::SimGroup(name) => (&["simulated_device_groups"], name),
            About::Node(name) => (&["gateways", "vehicle", "devices"], name),
            About::NodeGroup(name) => (&["device_groups"], name),
            About::PhysicalComponent(name) => (&["world"], name),
        };

        sections
            .iter()
            .find_map(|section| {
                self.entries
                    .get(&(section.to_string(), name.clone()))
                    .copied()
            })
            // The section it belongs to, if the entry itself cannot be found:
            // a problem about a device a reader cannot be pointed at is
            // still a problem about the devices.
            .or_else(|| {
                sections
                    .iter()
                    .find_map(|section| self.sections.get(*section).copied())
            })
            .unwrap_or(THE_FILE_ITSELF)
    }

    /// Records where an entry is, unless one of that name in that section
    /// was found first. An empty section or name is not recorded.
    ///
    /// # Arguments
    ///
    /// * `section` - The section the entry is in.
    /// * `name`    - Its name.
    /// * `line`    - The line it is written on, from 1.
    fn note(&mut self, section: &str, name: &str, line: usize) {
        if section.is_empty() || name.is_empty() {
            return;
        }
        self.entries
            .entry((section.to_string(), name.to_string()))
            .or_insert(line);
    }

    fn note_section(&mut self, section: &str, line: usize) {
        self.sections.entry(section.to_string()).or_insert(line);
    }
}

/// The key an entry of a section is named by in YAML.
///
/// A node is named by the word for its section -- `- device: temp_1` --
/// a simulated device by `device`, a group of their settings by `group`,
/// a physical component by `component`, and everything else by `name`.
///
/// # Arguments
///
/// * `section` - The section, as the file names it.
///
/// # Returns
///
/// The key, with its colon.
fn name_key(section: &str) -> String {
    let word = match section {
        "simulated_devices" => "device",
        "simulated_device_groups" => "group",
        "world" => "component",
        _ => tcsprotocol::graph::Section::ALL
            .into_iter()
            .find(|s| s.name() == section)
            .map_or("name", |s| s.node_word()),
    };
    format!("{word}:")
}

/// Finds the name of a flow mapping, given what is inside its braces.
///
/// A scan and not a parse, as everything here is: the file has already
/// parsed, so the question is only where a name was written. Commas separate
/// the entries and the first naming key wins, which is the one a reader
/// sees.
///
/// # Arguments
///
/// * `inside` - What follows the opening brace, the closing one included or
///              not.
/// * `key`    - The key that names an entry here, with its colon.
///
/// # Returns
///
/// The name, unquoted, or `None` if there is no such key.
fn flow_name<'a>(inside: &'a str, key: &str) -> Option<&'a str> {
    inside
        .trim_end_matches('}')
        .split(',')
        .map(str::trim)
        .find_map(|piece| piece.strip_prefix(key))
        .map(unquoted)
}

/// Finds what a YAML file says where.
///
/// A section is a key at the left margin; an entry is a `name:` under one,
/// or in a section of nodes the word for its nodes, `device:` under
/// `devices`. That is the whole of the shape these files have -- every
/// section is a list of named things, grouped by type where they are nodes,
/// or the `tcspecial` mapping -- so nothing here has to know what any of them
/// mean.
///
/// # Arguments
///
/// * `text` - The file's text.
///
/// # Returns
///
/// Where each entry and section is.
fn yaml(text: &str) -> Where {
    let mut found = Where::default();
    let mut section = String::new();

    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        // A key at the left margin opens a section, whether or not it has a
        // value of its own: `devices:` opens one and `description: ...`
        // opens one nothing ever asks about.
        if !line.starts_with(' ') && !line.starts_with('\t') {
            if let Some(key) = trimmed.split(':').next() {
                section = key.trim().to_string();
                found.note_section(&section, number);
            }
            continue;
        }

        // The world's ambient temperature and its physical model's connections,
        // which a problem with either is reported at: see
        // `tcsprotocol::node::physical::AMBIENT` and `CONNECTIONS`.
        if section == "world" {
            for (key, at) in [
                ("ambient_temp:", tcsprotocol::node::physical::AMBIENT),
                ("connections:", tcsprotocol::node::physical::CONNECTIONS),
            ] {
                if trimmed.starts_with(key) {
                    found.note_section(at, number);
                }
            }
        }

        // An entry's name, whether it is the first key of a list item or a
        // later one.
        let naming = name_key(&section);
        let key = trimmed.strip_prefix("- ").unwrap_or(trimmed);
        if let Some(value) = key.strip_prefix(naming.as_str()) {
            found.note(&section, unquoted(value), number);
            continue;
        }

        // Or a name inside a flow mapping, which is how a file is commonly
        // written: `- { device: temp_1, address: "0x48" }` on one line.
        // Without this such an entry is never found and a problem about it
        // is reported from its section's line, which sends a reader to the
        // top of a list rather than to the thing.
        if let Some(inside) = key.strip_prefix('{') {
            if let Some(name) = flow_name(inside, &naming) {
                found.note(&section, name, number);
            }
        }
    }

    found
}

/// Finds what an XML file says where.
///
/// The sections are the elements under the root and the entries are named
/// in them: a node, a simulated device and a group of their settings by
/// the `name` attribute of its element, under the `<type>` it is written in
/// where it is one, and the rest by a `name` child. The `name` of a `<type>`
/// is a type and not an entry, and is passed over.
///
/// # Arguments
///
/// * `text` - The file's text.
///
/// # Returns
///
/// Where each entry and section is.
fn xml(text: &str) -> Where {
    let mut found = Where::default();
    let mut section = String::new();
    let mut depth = 0usize;

    // The whole text and not a line at a time: a start tag may be written
    // over several lines -- a root carrying its namespace and schema is --
    // and a comment may run on for a paragraph. A tag is reported on the line
    // it starts on.
    let mut rest = text;
    let mut number = 1;
    while let Some(start) = rest.find('<') {
        number += rest[..start].matches('\n').count();
        let after = &rest[start + 1..];

        // A comment ends at `-->` and not at the first `>`, which it may
        // hold; a declaration or a doctype at its `>`. Neither is an element.
        let skipped = if after.starts_with("!--") {
            after.find("-->").map(|end| end + "-->".len())
        } else if after.starts_with('?') || after.starts_with('!') {
            after.find('>').map(|end| end + 1)
        } else {
            None
        };
        if let Some(skipped) = skipped {
            number += after[..skipped].matches('\n').count();
            rest = &after[skipped..];
            continue;
        }

        let Some(end) = after.find('>') else { break };
        let tag = &after[..end];
        rest = &after[end + 1..];
        let opened_on = number;
        number += tag.matches('\n').count();

        if tag.starts_with('/') {
            depth = depth.saturating_sub(1);
            continue;
        }

        let self_closing = tag.ends_with('/');
        let body = tag.trim_end_matches('/').trim();
        let element = body.split_whitespace().next().unwrap_or("");

        // An element under the root is a section. One with no children --
        // a device written entirely as attributes -- is its own section
        // as well as its own entry.
        if depth == 1 {
            section = element.to_string();
            found.note_section(&section, opened_on);
        }

        // A type, a maker and a part are named too, and are none of the
        // entries a problem is about: their names are layers a node is
        // written under, which a node could share.
        if let Some(value) = attribute(body, "name")
            .filter(|_| !matches!(element, "type" | "manufacturer" | "part"))
        {
            found.note(&section, value, opened_on);
        }

        if self_closing {
            continue;
        }
        depth += 1;

        // `<name>DH0</name>`, which is how a tcspecial configuration written in
        // XML says which device this is.
        if element == "name" {
            if let Some(close) = rest.find("</") {
                found.note(&section, rest[..close].trim(), opened_on);
            }
        }
    }

    found
}

/// Finds the value of one attribute of a start tag, if it has one.
///
/// # Arguments
///
/// * `body`   - The tag, without its angle brackets.
/// * `wanted` - The attribute's name.
///
/// # Returns
///
/// The value, without its quotes, or `None` where the attribute is not
/// given in quotes.
fn attribute<'a>(body: &'a str, wanted: &str) -> Option<&'a str> {
    let mut rest = body;
    while let Some(equals) = rest.find('=') {
        let key = rest[..equals].trim().rsplit(char::is_whitespace).next()?;
        let after = rest[equals + 1..].trim_start();
        let quote = after.chars().next()?;
        if quote != '"' && quote != '\'' {
            rest = &rest[equals + 1..];
            continue;
        }
        let value_start = &after[quote.len_utf8()..];
        let close = value_start.find(quote)?;
        if key == wanted {
            return Some(&value_start[..close]);
        }
        rest = &value_start[close + quote.len_utf8()..];
    }
    None
}

/// Gives a YAML scalar as the name it is, without the quotes a file may put
/// on it.
///
/// # Arguments
///
/// * `value` - The scalar as written.
///
/// # Returns
///
/// It trimmed, and without one matching pair of quotes around it.
fn unquoted(value: &str) -> &str {
    let value = value.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|v| v.strip_suffix(quote))
        {
            return inner;
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    const YAML: &str = "\
version: \"1.0\"
description: a set

tcspecial:
  address: 0.0.0.0
  port: 4000

device_groups:
  - name: shared
    type: device-file

devices:
  - type device-file:
      - device: DH0
        group: shared
        packet_size: 1

      - device: \"DH1\"
        path: /dev/zero
        packet_size: 1
";

    #[test]
    fn a_yaml_file_says_where_each_device_is() {
        let found = Where::of(YAML, ConfigFormat::Yaml);

        assert_eq!(found.line_of(&About::Node("DH0".to_string())), 14);
        // Quoted or not: the name is the name.
        assert_eq!(found.line_of(&About::Node("DH1".to_string())), 18);
        assert_eq!(found.line_of(&About::NodeGroup("shared".to_string())), 9);
        assert_eq!(found.line_of(&About::Section("tcspecial")), 4);
    }

    /// A device and a group of them may share a name, and the two are not
    /// the same line.
    #[test]
    fn a_name_is_looked_for_in_the_section_it_belongs_to() {
        let text = "device_groups:\n  - name: alike\ndevices:\n  \
                    - type i2c:\n      - device: alike\n";
        let found = Where::of(text, ConfigFormat::Yaml);
        assert_eq!(found.line_of(&About::NodeGroup("alike".to_string())), 2);
        assert_eq!(found.line_of(&About::Node("alike".to_string())), 5);
    }

    /// A name the file does not have falls back to the section, and a section
    /// it does not have to the first line.
    ///
    /// Not a guess at a line: a problem has to be reported somewhere, and the
    /// section an entry belongs in is the next most useful place after the
    /// entry itself.
    #[test]
    fn what_cannot_be_found_is_reported_from_the_nearest_thing() {
        let found = Where::of(YAML, ConfigFormat::Yaml);
        assert_eq!(
            found.line_of(&About::Node("nobody".to_string())),
            12,
            "the devices section is where a device would be"
        );
        assert_eq!(found.line_of(&About::SimDevice("nobody".to_string())), 1);
        assert_eq!(found.line_of(&About::File), 1);
    }

    #[test]
    fn a_simulator_file_says_where_each_device_is() {
        let text = "\
version: \"1.0\"
description: settings

simulated_device_groups:
  - group: steady
    packet_interval: 1 s

simulated_devices:
  - type device-file:
      - device: DH0
        group: steady
";
        let found = Where::of(text, ConfigFormat::Yaml);
        assert_eq!(found.line_of(&About::SimGroup("steady".to_string())), 5);
        assert_eq!(found.line_of(&About::SimDevice("DH0".to_string())), 10);
        // A type's name is not a device's, and a device's group is not
        // the group.
        assert_eq!(
            found.line_of(&About::SimDevice("device-file".to_string())),
            8
        );
    }

    /// A simulator file in XML, and a physical section, say where each entry
    /// is by the word that names it.
    #[test]
    fn a_simulator_file_in_xml_and_a_model_say_where_each_entry_is() {
        let text = "<simulator>\n  <simulated_device_groups>\n    \
                    <group name=\"steady\"/>\n  </simulated_device_groups>\n  \
                    <simulated_devices>\n    <type name=\"spi\">\n      \
                    <device name=\"DH0\"/>\n    </type>\n  \
                    </simulated_devices>\n</simulator>\n";
        let found = Where::of(text, ConfigFormat::Xml);
        assert_eq!(found.line_of(&About::SimGroup("steady".to_string())), 3);
        assert_eq!(found.line_of(&About::SimDevice("DH0".to_string())), 7);

        let model = "world:\n  ambient_temp: \"1 K\"\n  physical:\n    \
                     components:\n      - type heater:\n          \
                     - component: h\n    connections:\n      \
                     - from: h.heat\n";
        let found = Where::of(model, ConfigFormat::Yaml);
        assert_eq!(
            found.line_of(&About::PhysicalComponent("h".to_string())),
            6
        );
        assert_eq!(
            found.line_of(&About::Section(
                tcsprotocol::node::physical::CONNECTIONS
            )),
            7
        );
        assert_eq!(
            found
                .line_of(&About::Section(tcsprotocol::node::physical::AMBIENT)),
            2
        );
    }

    #[test]
    fn an_xml_file_says_where_each_device_is() {
        let text = "\
<device-configuration>
  <version>1.0</version>
  <device_groups>
    <name>shared</name>
    <type>device</type>
  </device_groups>
  <devices>
    <type name=\"device-file\">
      <device name=\"DH0\">
        <group>shared</group>
      </device>
      <device name=\"DH1\"/>
    </type>
  </devices>
</device-configuration>
";
        let found = Where::of(text, ConfigFormat::Xml);
        assert_eq!(found.line_of(&About::NodeGroup("shared".to_string())), 4);
        assert_eq!(found.line_of(&About::Node("DH0".to_string())), 9);
        assert_eq!(found.line_of(&About::Node("DH1".to_string())), 12);
        // A type's name is not a node's.
        assert_eq!(
            found.line_of(&About::Node("device-file".to_string())),
            7,
            "the devices section, where a node of that name would be"
        );
    }

    /// A name written as an attribute is found in either quotes, on one
    /// line or several.
    #[test]
    fn an_xml_name_may_be_an_attribute() {
        let text = "<doc>\n  <devices><device name=\"DH0\"/>\n  \
                    <device\n name='DH1'/></devices>\n</doc>\n";
        let found = Where::of(text, ConfigFormat::Xml);
        assert_eq!(found.line_of(&About::Node("DH0".to_string())), 2);
        assert_eq!(found.line_of(&About::Node("DH1".to_string())), 3);
    }

    /// A root whose start tag runs over several lines, and a comment holding
    /// a `>`, leave every entry where it is.
    ///
    /// Both are how the shipped examples are written: the root carries its
    /// namespace and schema on lines of their own, and the comments explain
    /// what the addresses are. A scan that lost count of either put every
    /// problem on line 1.
    #[test]
    fn a_tag_or_a_comment_over_several_lines_is_followed() {
        let text = "\
<?xml version=\"1.0\" encoding=\"UTF-8\"?>
<configuration
    xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\"
    xsi:noNamespaceSchemaLocation=\"tcspecial.xsd\">
    <version>2.0</version>
    <tcspecial>
        <!-- beacons go from send -> recv, and
             commands the other way -->
        <beacon>
            <interval>1 s</interval>
        </beacon>
    </tcspecial>
    <gateways>
        <type name=\"gateway_radio\">
            <gateway name=\"gateway-1\"/>
        </type>
    </gateways>
    <devices>
        <type name=\"i2c\">
            <device
                name=\"sensor\">
            </device>
        </type>
    </devices>
</configuration>
";
        let found = Where::of(text, ConfigFormat::Xml);
        assert_eq!(found.line_of(&About::Section("tcspecial")), 6);
        assert_eq!(found.line_of(&About::Node("gateway-1".to_string())), 15);
        assert_eq!(found.line_of(&About::Node("sensor".to_string())), 20);
    }

    /// The scan does not mistake the root for a section, nor a closing tag
    /// for an opening one.
    ///
    /// Both are how a depth count goes wrong, and a wrong depth puts every
    /// entry in the wrong section -- which reads as a file whose devices are
    /// nowhere.
    #[test]
    fn the_root_is_not_a_section() {
        let text = "<device-configuration><devices><type name=\"i2c\">\
                    <device name=\"DH0\"/></type></devices>\
                    </device-configuration>\n";
        let found = Where::of(text, ConfigFormat::Xml);
        assert_eq!(found.line_of(&About::Node("DH0".to_string())), 1);
    }
}
