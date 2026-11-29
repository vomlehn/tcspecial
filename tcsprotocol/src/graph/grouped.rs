//! How a file writes its nodes: under three sections, and within each by
//! type.
//!
//! A section -- `gateways`, `vehicle` or `payloads` -- holds its nodes in
//! groups, one for each type, and a node says its name and what it is told
//! but not its type, which is the group's:
//!
//! ```yaml
//! payloads:
//!   - type i2c:
//!       - payload: temp_1
//!         address: "0x48"
//! ```
//!
//! ```xml
//! <payloads>
//!     <type name="i2c">
//!         <payload name="temp_1">
//!             <address>0x48</address>
//!         </payload>
//!     </type>
//! </payloads>
//! ```
//!
//! A node of the gateways section is a `gateway`, of the vehicle section a
//! `compute` whatever its type, and of the payloads section a `payload`. The
//! type is said once for every node of it, and a type that is not one of its
//! section's is refused where it is written, so a node cannot be in the wrong
//! section at all.
//!
//! The order of the groups, of the nodes in a group and of the attributes of
//! a node means nothing: a configuration is the same configuration whichever
//! order it is written in. See [`crate::config_digest`], which digests it in
//! one order, and [`crate::graph::telemetry::ids`], which numbers its nodes
//! in that order.
//!
//! The editor's own section is grouped the same way: a node's position is a
//! `node` entry naming it, `- { node: temp_1, x: 34, y: 34 }` in YAML and
//! `<node name="temp_1" x="34" y="34"/>` in XML, and so is a concern set
//! aside.
//!
//! The two languages give the one shape differently -- a YAML section is a
//! list of entries, each a mapping of one key, `type`, a space and the type,
//! whose value is the list of nodes; an XML section is an element of
//! `<type>` elements, each named by an attribute -- so each is read by its
//! own reader: see [`super::handler`]. What is here is what the two share.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde::Deserializer;

use super::{section_of, types_in, NodeFile, Placed, Section};
use crate::endpoint_config::Scalar;

/// One type's nodes, as a section groups them.
#[derive(Debug, Clone, PartialEq)]
pub struct Typed {
    /// The type, as the group names it.
    pub node_type: String,
    /// Its nodes, each with this type.
    pub nodes: Vec<NodeFile>,
}

/// Says what is wrong with a type a section names, if anything.
///
/// # Arguments
///
/// * `section` - The section it is written in.
/// * `named`   - The type, as the file wrote it.
///
/// # Returns
///
/// `Ok(())` for one of the section's types.
///
/// # Errors
///
/// A message for an empty type, a type with a space in it, a type of another
/// section, saying which, and a type there is none of, listing the section's.
pub fn type_of_section(section: Section, named: &str) -> Result<(), String> {
    if named.is_empty() {
        return Err(format!(
            "a type in {} names no type: write the type after the word",
            section.name()
        ));
    }
    if named.chars().any(char::is_whitespace) {
        return Err(format!(
            "\"{named}\" is not a type: a type is one word, with no space in \
             it"
        ));
    }
    if types_in(section).contains(&named) {
        return Ok(());
    }
    let belongs = section_of(named);
    if belongs != section && types_in(belongs).contains(&named) {
        return Err(format!(
            "{named} is a type of the {} section, and is written under {} \
             rather than {}",
            belongs.name(),
            belongs.name(),
            section.name()
        ));
    }
    // The null node is gone, and a file written before it went names it:
    // it is told what replaced it, it being the one type a file can name
    // that once was one.
    let was_null = if named == "null" {
        " The null node, which took both streams, is gone: write null-gateway \
         or null-payload for a node that drops the one stream it takes, or \
         tee-gateway or tee-payload for one that sends it on both ways."
    } else {
        ""
    };
    Err(format!(
        "{named} is not a type of node the {} section holds, which are {}.\
         {was_null}",
        section.name(),
        types_in(section).join(", ")
    ))
}

/// Which language a section is written in, as its shape shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Language {
    Yaml,
    Xml,
}

/// Says how a key read from an XML element was written, for a message.
///
/// # Arguments
///
/// * `key` - The key, as quick-xml gives it.
///
/// # Returns
///
/// `the attribute x`, `text` or `<x>`.
fn shown(key: &str) -> String {
    if let Some(attribute) = key.strip_prefix('@') {
        format!("the attribute {attribute}")
    } else if key == "$text" || key == "$value" {
        "text".to_string()
    } else {
        format!("<{key}>")
    }
}

/// Reads where the editor drew each component: the `nodes` of a simulator
/// file's `tcs-cfge` section.
///
/// A simulator file is read with serde, in either language, and its
/// positions are written as a configuration's are; a configuration's own are
/// read by its readers, in [`super::handler`]. The rules the two hold an
/// entry to are stated once, there.
///
/// # Arguments
///
/// * `d` - The deserializer, at the list's value.
///
/// # Returns
///
/// Each node's place.
///
/// # Errors
///
/// An entry that does not name a node and give two whole numbers, and a node
/// placed twice.
pub fn layout<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Vec<Placed>, D::Error> {
    let entries = d.deserialize_any(Entries {
        what: "nodes",
        names: &["x", "y"],
    })?;
    let mut placed = Vec::new();
    for (name, mut said) in entries {
        let mut at = |axis: &str| -> Result<i32, D::Error> {
            let text = said.remove(axis).unwrap_or_default();
            super::handler::coordinate(&name, axis, &text)
                .map_err(de::Error::custom)
        };
        let x = at("x")?;
        let y = at("y")?;
        placed.push(Placed { name, x, y });
    }
    Ok(placed)
}

/// The entries of a list in the editor's section, each naming a node and
/// saying some words about it.
///
/// In YAML a list of mappings, `- { node: temp_1, x: 34, y: 34 }`; in XML an
/// element of `<node>` elements, the same words as attributes,
/// `<node name="temp_1" x="34" y="34"/>`.
struct Entries {
    /// The list's name, for the messages.
    what: &'static str,
    /// The words each entry says beside the node it names, all required.
    names: &'static [&'static str],
}

impl<'de> Visitor<'de> for Entries {
    type Value = Vec<(String, BTreeMap<String, String>)>;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "the entries of {}, each naming a node", self.what)
    }

    fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(Vec::new())
    }

    fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
        Ok(Vec::new())
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
        if v.trim().is_empty() {
            return Ok(Vec::new());
        }
        Err(E::custom(format!(
            "{} holds entries naming nodes, not \"{v}\"",
            self.what
        )))
    }

    /// YAML: a list of mappings.
    fn visit_seq<A: SeqAccess<'de>>(
        self,
        mut seq: A,
    ) -> Result<Self::Value, A::Error> {
        let mut all = Vec::new();
        while let Some(one) = seq.next_element_seed(Entry {
            what: self.what,
            names: self.names,
            language: Language::Yaml,
        })? {
            once(self.what, &all, &one)?;
            all.push(one);
        }
        Ok(all)
    }

    /// XML: an element of `<node>` elements.
    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> Result<Self::Value, A::Error> {
        let mut all = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if key != "node" {
                return Err(de::Error::custom(format!(
                    "<{}> holds <node name=\"...\"> elements and nothing \
                     else, and this one has {}",
                    self.what,
                    shown(&key)
                )));
            }
            let one = map.next_value_seed(Entry {
                what: self.what,
                names: self.names,
                language: Language::Xml,
            })?;
            once(self.what, &all, &one)?;
            all.push(one);
        }
        Ok(all)
    }
}

/// Refuses an entry of the editor's section that says again what one before
/// it said.
///
/// # Arguments
///
/// * `what` - The list's name, for the message.
/// * `all`  - The entries read so far.
/// * `one`  - The next.
///
/// # Errors
///
/// A message for a node placed twice, or a concern set aside twice.
fn once<E: de::Error>(
    what: &str,
    all: &[(String, BTreeMap<String, String>)],
    one: &(String, BTreeMap<String, String>),
) -> Result<(), E> {
    let again = all.iter().any(|(name, said)| {
        name == &one.0 && (what == "nodes" || said == &one.1)
    });
    if again {
        return Err(E::custom(super::handler::entry_twice(what, &one.0)));
    }
    Ok(())
}

/// One entry of a list in the editor's section.
struct Entry {
    what: &'static str,
    names: &'static [&'static str],
    language: Language,
}

impl<'de> DeserializeSeed<'de> for Entry {
    type Value = (String, BTreeMap<String, String>);

    fn deserialize<D: Deserializer<'de>>(
        self,
        d: D,
    ) -> Result<Self::Value, D::Error> {
        d.deserialize_map(self)
    }
}

impl<'de> Visitor<'de> for Entry {
    type Value = (String, BTreeMap<String, String>);

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "an entry of {} naming a node", self.what)
    }

    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> Result<Self::Value, A::Error> {
        let name_key = match self.language {
            Language::Yaml => "node",
            Language::Xml => "@name",
        };
        let spelled = || match self.language {
            Language::Yaml => format!(
                "`- {{ node: <name>, {} }}`",
                self.names
                    .iter()
                    .map(|n| format!("{n}: ..."))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Language::Xml => format!(
                "<node name=\"...\" {}/>",
                self.names
                    .iter()
                    .map(|n| format!("{n}=\"...\""))
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        };
        let mut name: Option<String> = None;
        let mut said: BTreeMap<String, String> = BTreeMap::new();
        while let Some(key) = map.next_key::<String>()? {
            let value = map.next_value::<Scalar>()?.as_str().to_string();
            let word = match self.language {
                Language::Yaml => Some(key.as_str()),
                Language::Xml => key.strip_prefix('@'),
            };
            let fresh = if key == name_key {
                name.replace(value).is_none()
            } else if let Some(word) = word.filter(|w| self.names.contains(w)) {
                said.insert(word.to_string(), value).is_none()
            } else {
                return Err(de::Error::custom(format!(
                    "an entry of {} is written {}, and this one says {}",
                    self.what,
                    spelled(),
                    match self.language {
                        Language::Xml => shown(&key),
                        Language::Yaml => key.clone(),
                    }
                )));
            };
            if !fresh {
                return Err(de::Error::custom(format!(
                    "an entry of {} says {key} twice",
                    self.what
                )));
            }
        }
        let name = name.filter(|n| !n.trim().is_empty()).ok_or_else(|| {
            de::Error::custom(format!(
                "an entry of {} names no node: write it as {}",
                self.what,
                spelled()
            ))
        })?;
        if let Some(missing) =
            self.names.iter().find(|n| !said.contains_key(**n))
        {
            return Err(de::Error::custom(format!(
                "the entry of {} for \"{name}\" says no {missing}: write it \
                 as {}",
                self.what,
                spelled()
            )));
        }
        Ok((name, said))
    }
}

/// Finds the line a node of a name is written on, for a complaint about it.
///
/// A scan and not a parse, as [`super::renamed`]'s is: the file has been
/// read, and this only points at a node in it. A node is named in YAML by its
/// first key, the word for its section, and in XML by the name attribute of
/// the element that word is.
///
/// # Arguments
///
/// * `path` - The file.
/// * `name` - The node's name.
/// * `nth`  - Which of the nodes of that name, from nought.
///
/// # Returns
///
/// The line, from 1, or `None` where the file cannot be read or the node is
/// not found.
pub fn line_of_node(
    path: &std::path::Path,
    name: &str,
    nth: usize,
) -> Option<usize> {
    let text = tcsos::fs::read_to_string(path).ok()?;
    let words = [Section::Gateway, Section::Vehicle, Section::Payloads]
        .map(Section::node_word);
    let unquoted =
        |said: &str| said.trim().trim_matches(['"', '\'']).to_string();
    let names = |line: &str| -> bool {
        let line = super::renamed::uncommented(line);
        words.iter().any(|word| {
            // YAML: `- payload: temp_1`, or in a flow mapping.
            let yaml = line
                .split(['{', ',', '}'])
                .filter_map(|part| {
                    let part = part.trim_start().trim_start_matches("- ");
                    part.split_once(':')
                })
                .any(|(key, value)| {
                    unquoted(key) == *word && unquoted(value) == name
                });
            // XML: `<payload name="temp_1"`.
            let xml = line.contains(&format!("<{word} name=\"{name}\""));
            yaml || xml
        })
    };
    text.lines()
        .enumerate()
        .filter(|(_, line)| names(line))
        .nth(nth)
        .map(|(at, _)| at + 1)
}

#[cfg(test)]
mod tests {
    use super::super::{Graph, GraphFile};
    use crate::format::ConfigFormat;

    /// Reads a file's text, saying what is refused in it.
    ///
    /// # Arguments
    ///
    /// * `format` - Its language.
    /// * `text`   - The text.
    ///
    /// # Returns
    ///
    /// The file as read, or the refusal as text.
    fn read(format: ConfigFormat, text: &str) -> Result<GraphFile, String> {
        crate::graph::handler::parse(format, text).map_err(|e| e.to_string())
    }

    /// Says that a text is refused, and that the refusal says each of some
    /// words.
    ///
    /// # Arguments
    ///
    /// * `format` - Its language.
    /// * `text`   - The text.
    /// * `words`  - What the refusal must say.
    ///
    /// # Panics
    ///
    /// If the text is read, or the refusal does not say every word.
    fn refused(format: ConfigFormat, text: &str, words: &[&str]) {
        let why = match read(format, text) {
            Ok(file) => panic!("{text}\nwas read: {file:?}"),
            Err(why) => why,
        };
        for word in words {
            assert!(why.contains(word), "{word:?} not in: {why}\n{text}");
        }
    }

    /// The XML of a configuration whose payloads section holds this.
    ///
    /// # Arguments
    ///
    /// * `inside` - What `<payloads>` holds.
    ///
    /// # Returns
    ///
    /// The text.
    fn xml(inside: &str) -> String {
        format!("<configuration><payloads>{inside}</payloads></configuration>")
    }

    /// A file in the new shape is read in both languages, the same.
    #[test]
    fn the_new_shape_is_read_alike_in_both_languages() {
        let yaml = read(
            ConfigFormat::Yaml,
            "gateways:\n  - type gateway_radio:\n      - gateway: g\n        \
             address: \"127.0.0.1\"\n\
             payloads:\n  - type i2c:\n      - payload: t1\n        \
             address: \"0x48\"\n      - payload: t2\n  \
             - type network:\n      - { payload: n, address: \"h:1\" }\n\
             tcs-cfge:\n  nodes:\n    - { node: t1, x: 1, y: 2 }\n  \
             set-aside:\n    - { node: t1, concern: c }\n",
        )
        .expect("YAML");
        let xml = read(
            ConfigFormat::Xml,
            "<configuration><gateways><type name=\"gateway_radio\">\
             <gateway name=\"g\"><address>127.0.0.1</address></gateway>\
             </type></gateways><payloads><type name=\"i2c\">\
             <payload name=\"t1\"><address>0x48</address></payload>\
             <payload name=\"t2\"/></type><type name=\"network\">\
             <payload name=\"n\"><address>h:1</address></payload></type></payloads>\
             <tcs-cfge><nodes><node name=\"t1\" x=\"1\" y=\"2\"/></nodes>\
             <set-aside><node name=\"t1\" concern=\"c\"/></set-aside>\
             </tcs-cfge></configuration>",
        )
        .expect("XML");
        assert_eq!(yaml.gateways, xml.gateways);
        assert_eq!(yaml.payloads, xml.payloads);
        assert_eq!(yaml.tcs_cfge, xml.tcs_cfge);
        assert_eq!(yaml.payloads.len(), 2);
        assert_eq!(yaml.payloads[0].node_type, "i2c");
        assert_eq!(yaml.payloads[0].nodes[1].node.name, "t2");
        assert_eq!(yaml.payloads[0].nodes[1].node.node_type, "i2c");
    }

    /// A type that is not one of its section's is refused, told where it
    /// belongs, in either language.
    #[test]
    fn a_type_of_another_section_is_refused() {
        refused(
            ConfigFormat::Yaml,
            "vehicle:\n  - type i2c:\n      - compute: a\n",
            &["i2c is a type of the payloads section"],
        );
        refused(
            ConfigFormat::Xml,
            "<configuration><vehicle><type name=\"i2c\">\
             <compute name=\"a\"/></type></vehicle></configuration>",
            &["i2c is a type of the payloads section"],
        );
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type bogus:\n      - payload: a\n",
            &["bogus is not a type of node the payloads section holds"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"bogus\"><payload name=\"a\"/></type>"),
            &["bogus is not a type of node the payloads section holds"],
        );
    }

    /// The key that names a type is the word, one space, and the type.
    #[test]
    fn a_type_key_is_type_one_space_and_a_name() {
        for key in ["type  i2c", "typei2c", "Type i2c", "type i2c x", "kind"] {
            refused(
                ConfigFormat::Yaml,
                &format!("payloads:\n  - \"{key}\":\n      - payload: a\n"),
                &[],
            );
        }
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - \"type \":\n      - payload: a\n",
            &["names no type"],
        );
    }

    /// A node says no type of its own, in either language.
    #[test]
    fn a_node_with_a_type_of_its_own_is_refused() {
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - payload: a\n        type: i2c\n",
            &["says a type of its own"],
        );
        refused(
            ConfigFormat::Xml,
            &xml(
                "<type name=\"i2c\"><payload name=\"a\" type=\"i2c\"/></type>",
            ),
            &["says a type of its own"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload name=\"a\"><type>i2c</type>\
                 </payload></type>"),
            &["says a type of its own"],
        );
    }

    /// Every node is named, and not with an empty name.
    #[test]
    fn a_node_without_a_name_is_refused() {
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - address: \"0x48\"\n",
            &["has no name", "- payload: <name>"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload><address>1</address></payload>\
                  </type>"),
            &["has no name"],
        );
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - payload: \"\"\n",
            &["empty name"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload name=\" \"/></type>"),
            &["empty name"],
        );
        // And named by the word for its section and nothing else.
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - name: a\n",
            &["not by `name:`"],
        );
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - compute: a\n",
            &["written `- payload: <name>`"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload name=\"a\"><name>a</name>\
                  </payload></type>"),
            &["not by <name>"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><compute name=\"a\"/></type>"),
            &["<compute>"],
        );
    }

    /// A word a node says twice is refused, in either language; a link and
    /// a listed attribute repeat in XML, which is how XML writes a list.
    #[test]
    fn a_word_said_twice_is_refused() {
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - payload: a\n        \
             address: \"1\"\n        address: \"2\"\n",
            &["address"],
        );
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - payload: a\n        \
             payload: b\n",
            &["payload"],
        );
        refused(
            ConfigFormat::Xml,
            &xml(
                "<type name=\"i2c\"><payload name=\"a\"><address>1</address>\
                  <address>2</address></payload></type>",
            ),
            &["states <address> twice"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload name=\"a\"><group>g</group>\
                  <group>h</group></payload></type>"),
            &["states <group> twice"],
        );
        let file = read(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload name=\"a\">\
                 <world-out>b.a</world-out>\
                 <world-out>c.a</world-out>\
                 </payload></type>"),
        )
        .expect("a link to two places");
        assert_eq!(file.payloads[0].nodes[0].world_out, ["b.a", "c.a"]);
    }

    /// A type grouped twice in one section is refused: its nodes go under
    /// one.
    #[test]
    fn a_type_grouped_twice_is_refused() {
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n      - payload: a\n  \
             - type i2c:\n      - payload: b\n",
            &["type i2c is written twice in payloads"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload name=\"a\"/></type>\
                  <type name=\"i2c\"><payload name=\"b\"/></type>"),
            &["type i2c is written twice in payloads"],
        );
        // And a type with nothing in it says nothing.
        refused(
            ConfigFormat::Yaml,
            "payloads:\n  - type i2c:\n",
            &["has no nodes"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"/>"),
            &["has no nodes"],
        );
    }

    /// An attribute an XML node element does not have is refused.
    #[test]
    fn an_xml_node_has_a_name_attribute_and_no_other() {
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\"><payload name=\"a\" address=\"1\"/>\
                  </type>"),
            &["the attribute address"],
        );
        refused(
            ConfigFormat::Xml,
            &xml("<type name=\"i2c\" x=\"1\"><payload name=\"a\"/></type>"),
            &["the attribute x"],
        );
    }

    /// The editor's entries name their nodes as the sections do.
    #[test]
    fn a_position_names_its_node() {
        refused(
            ConfigFormat::Yaml,
            "tcs-cfge:\n  nodes:\n    - { x: 1, y: 2 }\n",
            &["names no node"],
        );
        refused(
            ConfigFormat::Yaml,
            "tcs-cfge:\n  nodes:\n    - { node: a, x: 1 }\n",
            &["says no y"],
        );
        refused(
            ConfigFormat::Yaml,
            "tcs-cfge:\n  nodes:\n    - { node: a, x: 1, y: up }\n",
            &["not a whole number"],
        );
        refused(
            ConfigFormat::Yaml,
            "tcs-cfge:\n  nodes:\n    - { node: a, x: 1, y: 2 }\n    \
             - { node: a, x: 3, y: 4 }\n",
            &["twice"],
        );
        refused(
            ConfigFormat::Xml,
            "<configuration><tcs-cfge><nodes><node x=\"1\" y=\"2\"/></nodes>\
             </tcs-cfge></configuration>",
            &["names no node"],
        );
    }

    /// Every file of `tests/refused` is refused. The Python reader is held
    /// to the same files by `python/tests/test_configuration.py`, so the
    /// two refuse the same things.
    #[test]
    fn every_file_the_two_readers_refuse_is_refused() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../tests/refused");
        let mut files: Vec<std::path::PathBuf> = tcsos::fs::read_dir(&dir)
            .expect("tests/refused")
            .map(|entry| entry.expect("an entry").path())
            .collect();
        files.sort();
        assert!(files.len() > 20, "{files:?}");
        for file in files {
            let why = Graph::load(&file)
                .map(|_| ())
                .expect_err(&format!("{} is read", file.display()));
            assert!(
                why.to_string().contains("line"),
                "{}: {why}",
                file.display()
            );
        }
    }

    /// A node's name is one across the whole configuration: two nodes of
    /// one name are refused, in one file or across an include.
    #[test]
    fn a_name_is_one_across_the_configuration() {
        let dir = tempfile::tempdir().expect("a directory");
        let top = dir.path().join("top.ytcs");
        tcsos::fs::write(
            &top,
            "payloads:\n  - type i2c:\n      - payload: a\n  \
             - type spi:\n      - payload: a\n",
        )
        .expect("written");
        let why = Graph::load(&top).expect_err("twice").to_string();
        assert!(why.contains("\"a\" twice in this file"), "{why}");

        tcsos::fs::write(
            &top,
            "include:\n  - subdiagram: other\n    path: other\npayloads:\n  - type i2c:\n      \
             - payload: a\n",
        )
        .expect("written");
        tcsos::fs::write(
            dir.path().join("other.ytcs"),
            "vehicle:\n  - type ping:\n      - compute: a\n",
        )
        .expect("written");
        let why = Graph::load(&top).expect_err("across").to_string();
        assert!(why.contains("other.ytcs"), "{why}");
        assert!(why.contains("\"a\" here and in"), "{why}");
    }
}
