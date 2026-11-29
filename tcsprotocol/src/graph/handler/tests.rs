//! The readers' own tests: that the tree each makes is the one file both
//! spellings say, that a handler of a program's own is given the parts the
//! tree is made of, and that a handler's refusal stops the reading where it
//! is.

use std::path::{Path, PathBuf};

use super::{parse, xml, yaml};
use crate::format::ConfigFormat;
use crate::TcsError;

/// Lists the configurations under a directory, recursively.
///
/// # Arguments
///
/// * `dir` - The directory.
///
/// # Returns
///
/// Every `.ytcs` file under it, sorted.
fn yaml_files(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in tcsos::fs::read_dir(&at).expect("a directory") {
            let path = entry.expect("an entry").path();
            if tcsos::fs::metadata(&path).is_ok_and(|m| m.is_dir()) {
                // The refused fixtures are each refused for something of
                // their own, and their two spellings need not agree.
                if path
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("refused"))
                {
                    continue;
                }
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "ytcs") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Reads a file's text as a configuration in its own language, without the
/// checks that come before the reader in `read_one`.
///
/// # Arguments
///
/// * `path` - The file.
///
/// # Returns
///
/// What the tree reader makes of it.
fn read(path: &Path) -> crate::TcsResult<super::super::GraphFile> {
    let text = tcsos::fs::read_to_string(path).expect("the file");
    parse(ConfigFormat::of_file(path).expect("a configuration"), &text)
}

/// Every shipped pair of spellings reads to one file, the XML's schema
/// attributes apart, and a pair is refused in both spellings or in neither;
/// the refused fixtures apart, which `tests/refused` holds to their own.
#[test]
fn the_two_trees_make_one_file_of_each_pair() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut pairs = 0;
    for dir in ["examples", "tests"] {
        for yaml_path in yaml_files(&root.join(dir)) {
            let xml_path = yaml_path.with_extension("xtcs");
            if !tcsos::fs::exists(&xml_path).unwrap_or(false) {
                continue;
            }
            pairs += 1;
            match (read(&yaml_path), read(&xml_path)) {
                (Ok(yaml), Ok(mut xml)) => {
                    xml.xml_schema_namespace = None;
                    xml.xml_schema_location = None;
                    assert_eq!(yaml, xml, "{}", yaml_path.display());
                }
                (Err(_), Err(_)) => {}
                (yaml, xml) => panic!(
                    "{}: {:?} but {:?}",
                    yaml_path.display(),
                    yaml.map(|_| "read").map_err(|e| e.to_string()),
                    xml.map(|_| "read").map_err(|e| e.to_string())
                ),
            }
        }
    }
    assert!(pairs > 20, "{pairs} pairs");
}

/// A file with nothing in it is a file that says nothing, in either
/// language.
#[test]
fn an_empty_file_says_nothing() {
    let yaml = parse(ConfigFormat::Yaml, "").expect("empty YAML");
    let xml = parse(ConfigFormat::Xml, "<configuration/>").expect("empty XML");
    assert_eq!(yaml, xml);
    assert!(yaml.payloads.is_empty() && yaml.exports.is_none());
    let bare = parse(ConfigFormat::Yaml, "exports:\npayloads: \"\"\n")
        .expect("bare sections");
    assert_eq!(bare, yaml);
}

/// A handler that keeps the names of the nodes of one section and nothing
/// else, and refuses a node of one name: what a program reading a file for
/// its own ends would write, and which builds no tree.
struct Names {
    /// The section whose nodes are kept.
    section: crate::graph::Section,
    /// The node to refuse, if any.
    refuse: Option<&'static str>,
    /// Each node's line, where the language says.
    lines: Vec<usize>,
}

impl Names {
    /// Keeps a node's name, or refuses it.
    ///
    /// # Arguments
    ///
    /// * `section` - The section it is in.
    /// * `name`    - Its name.
    ///
    /// # Returns
    ///
    /// The name, for a node of the section kept, or nothing.
    ///
    /// # Errors
    ///
    /// For the node to refuse.
    fn keep(
        &self,
        section: crate::graph::Section,
        name: String,
    ) -> Result<Option<String>, String> {
        if self.refuse == Some(name.as_str()) {
            return Err(format!("{name} is not wanted here"));
        }
        Ok((section == self.section).then_some(name))
    }
}

impl yaml::Handler for Names {
    type Include = ();
    type Exports = ();
    type Setting = ();
    type Group = ();
    type Node = Option<String>;
    type Typed = Vec<String>;
    type Command = ();
    type Placed = ();
    type Aside = ();
    type Editor = ();
    type File = Vec<String>;

    fn include(&mut self, _: yaml::IncludeParts) -> yaml::Made<()> {
        Ok(())
    }
    fn exports(&mut self, _: yaml::ExportsParts) -> yaml::Made<()> {
        Ok(())
    }
    fn setting(&mut self, _: yaml::SettingParts) -> yaml::Made<()> {
        Ok(())
    }
    fn group(&mut self, _: yaml::GroupParts) -> yaml::Made<()> {
        Ok(())
    }
    fn node(&mut self, parts: yaml::NodeParts) -> yaml::Made<Option<String>> {
        self.keep(parts.section, parts.name)
    }
    fn typed(
        &mut self,
        parts: yaml::TypedParts<Self>,
    ) -> yaml::Made<Vec<String>> {
        Ok(parts.nodes.into_iter().flatten().collect())
    }
    fn command(&mut self, _: yaml::CommandParts) -> yaml::Made<()> {
        Ok(())
    }
    fn placed(&mut self, _: yaml::PlacedParts) -> yaml::Made<()> {
        Ok(())
    }
    fn aside(&mut self, _: yaml::AsideParts) -> yaml::Made<()> {
        Ok(())
    }
    fn editor(&mut self, _: yaml::EditorParts<Self>) -> yaml::Made<()> {
        Ok(())
    }
    fn file(
        &mut self,
        parts: yaml::FileParts<Self>,
    ) -> yaml::Made<Vec<String>> {
        let mut all: Vec<String> =
            [parts.gateways, parts.vehicle, parts.payloads]
                .into_iter()
                .flatten()
                .flatten()
                .collect();
        all.sort();
        Ok(all)
    }
}

impl xml::Handler for Names {
    type Include = ();
    type Exports = ();
    type Setting = ();
    type Group = ();
    type Node = Option<String>;
    type Typed = Vec<String>;
    type Command = ();
    type Placed = ();
    type Aside = ();
    type Editor = ();
    type File = Vec<String>;

    fn include(&mut self, _: xml::IncludeParts) -> xml::Made<()> {
        Ok(())
    }
    fn exports(&mut self, _: xml::ExportsParts) -> xml::Made<()> {
        Ok(())
    }
    fn setting(&mut self, _: xml::SettingParts) -> xml::Made<()> {
        Ok(())
    }
    fn group(&mut self, _: xml::GroupParts) -> xml::Made<()> {
        Ok(())
    }
    fn node(&mut self, parts: xml::NodeParts) -> xml::Made<Option<String>> {
        self.lines.push(parts.at.line);
        self.keep(parts.section, parts.name)
    }
    fn typed(
        &mut self,
        parts: xml::TypedParts<Self>,
    ) -> xml::Made<Vec<String>> {
        Ok(parts.nodes.into_iter().flatten().collect())
    }
    fn command(&mut self, _: xml::CommandParts) -> xml::Made<()> {
        Ok(())
    }
    fn placed(&mut self, _: xml::PlacedParts) -> xml::Made<()> {
        Ok(())
    }
    fn aside(&mut self, _: xml::AsideParts) -> xml::Made<()> {
        Ok(())
    }
    fn editor(&mut self, _: xml::EditorParts<Self>) -> xml::Made<()> {
        Ok(())
    }
    fn file(&mut self, parts: xml::FileParts<Self>) -> xml::Made<Vec<String>> {
        let mut all: Vec<String> =
            [parts.gateways, parts.vehicle, parts.payloads]
                .into_iter()
                .flatten()
                .flatten()
                .collect();
        all.sort();
        Ok(all)
    }
}

/// The thermostat example's shared file, in either spelling.
///
/// # Arguments
///
/// * `extension` - `ytcs` or `xtcs`.
///
/// # Returns
///
/// Its text.
fn thermostat(extension: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../examples/thermostat-common/thermostat")
        .with_extension(extension);
    tcsos::fs::read_to_string(path).expect("the example")
}

/// A handler of a program's own is given each node, in either language,
/// and what it makes of them is what it is handed back: the names the tree
/// holds, without the tree.
#[test]
fn a_handler_of_its_own_is_given_every_node() {
    let payloads = crate::graph::Section::Payloads;
    let mut tree_names: Vec<String> =
        parse(ConfigFormat::Yaml, &thermostat("ytcs"))
            .expect("the tree")
            .payloads
            .iter()
            .flat_map(|typed| typed.nodes.iter())
            .map(|node| node.node.name.clone())
            .collect();
    tree_names.sort();
    assert!(!tree_names.is_empty());

    let mut names = Names {
        section: payloads,
        refuse: None,
        lines: Vec::new(),
    };
    let from_yaml =
        yaml::parse(&thermostat("ytcs"), &mut names).expect("the YAML");
    let from_xml = xml::parse(&thermostat("xtcs"), &mut names).expect("XML");
    assert_eq!(from_yaml, tree_names);
    assert_eq!(from_xml, tree_names);
    // And each XML node said where it is, on the line that names it.
    let text = thermostat("xtcs");
    let lines: Vec<&str> = text.lines().collect();
    assert!(!names.lines.is_empty());
    for line in &names.lines {
        let said = lines[line - 1];
        assert!(said.contains(" name=\""), "line {line}: {said}");
    }
}

/// A handler's refusal stops the reading, and is reported where the thing
/// refused is: at its element's line in XML, and with its path of keys and
/// its line in YAML.
#[test]
fn a_handlers_refusal_stops_the_reading_where_it_is() {
    let yaml_text =
        "payloads:\n  - type device-file:\n      - payload: a\n      - payload: b\n";
    let xml_text = "<configuration>\n<payloads>\n<type name=\"device-file\">\n\
                    <payload name=\"a\"/>\n<payload name=\"b\"/>\n\
                    </type>\n</payloads>\n</configuration>\n";
    let mut names = Names {
        section: crate::graph::Section::Payloads,
        refuse: Some("b"),
        lines: Vec::new(),
    };
    let said = yaml::parse(yaml_text, &mut names).expect_err("refused");
    let TcsError::Yaml(error) = &said else {
        panic!("{said}")
    };
    assert!(said.to_string().contains("b is not wanted here"), "{said}");
    assert!(
        said.to_string().contains("payloads[0].type device-file[1]"),
        "{said}"
    );
    assert_eq!(error.location().map(|at| at.line()), Some(4), "{said}");

    let said = xml::parse(xml_text, &mut names).expect_err("refused");
    let TcsError::Xml { line, column, .. } = &said else {
        panic!("{said}")
    };
    assert!(said.to_string().contains("b is not wanted here"), "{said}");
    assert_eq!((*line, *column), (5, 1), "{said}");
}

/// What the reader refuses, a handler is never given: a node with no name
/// stops the reading before any callback for it.
#[test]
fn a_handler_is_given_only_what_is_well_formed() {
    let mut names = Names {
        section: crate::graph::Section::Payloads,
        refuse: None,
        lines: Vec::new(),
    };
    let said = xml::parse(
        "<configuration><payloads><type name=\"device-file\">\
         <payload><address>1</address></payload>\
         </type></payloads></configuration>",
        &mut names,
    )
    .expect_err("no name");
    assert!(said.to_string().contains("has no name"), "{said}");
    assert!(names.lines.is_empty());
}

/// XML text is read as XML writes it: the five entities, character
/// references and CDATA are the characters they stand for, and anything else
/// after an ampersand is refused by name.
#[test]
fn xml_text_is_unescaped() {
    let file = parse(
        ConfigFormat::Xml,
        "<configuration><description>a &amp; b &#65; \
         <![CDATA[<c>]]></description></configuration>",
    )
    .expect("read");
    assert_eq!(file.description.as_deref(), Some("a & b A <c>"));
    let said = parse(
        ConfigFormat::Xml,
        "<configuration><description>&bogus;</description></configuration>",
    )
    .expect_err("refused");
    assert!(said.to_string().contains("&bogus;"), "{said}");
}

/// A value holds a value: a mapping in YAML and an element in XML, where a
/// node's attribute is, is refused rather than read for whatever text is in
/// it.
#[test]
fn a_value_with_more_inside_it_is_refused() {
    let said = parse(
        ConfigFormat::Yaml,
        "payloads:\n  - type device-file:\n      - payload: a\n        \
         address: {x: 1}\n",
    )
    .expect_err("a mapping");
    assert!(said.to_string().contains("address is one value"), "{said}");
    let said = parse(
        ConfigFormat::Xml,
        "<configuration><payloads><type name=\"device-file\"><payload name=\"a\">\
         <address><x>1</x></address></payload></type></payloads>\
         </configuration>",
    )
    .expect_err("an element");
    assert!(said.to_string().contains("not the element <x>"), "{said}");
}

/// A configuration is one `<configuration>` element.
#[test]
fn an_xml_configuration_is_one_configuration_element() {
    for (text, says) in [
        ("<other/>", "this one is <other>"),
        ("<configuration/><configuration/>", "nothing follows"),
        ("<configuration>text</configuration>", "not the text"),
        ("<configuration foo=\"x\"/>", "the attribute foo"),
    ] {
        let said = parse(ConfigFormat::Xml, text).expect_err(text);
        assert!(said.to_string().contains(says), "{text}: {said}");
    }
}

/// A section nothing reads is refused by name, with the sections there
/// are, and one that was a section once is told where its contents went.
#[test]
fn a_section_there_is_none_of_is_refused_by_name() {
    let said = parse(ConfigFormat::Yaml, "payload-groups: []\n")
        .expect_err("misspelled");
    assert!(
        said.to_string().contains("spelled payload_groups"),
        "{said}"
    );
    let said =
        parse(ConfigFormat::Xml, "<configuration><links/></configuration>")
            .expect_err("gone");
    assert!(
        said.to_string().contains("no links section any more"),
        "{said}"
    );
}

/// An observer that keeps each node's name as it is made, and refuses one.
#[derive(Default)]
struct Seen {
    /// The names seen, in the order made.
    names: Vec<String>,
    /// The lines the XML's nodes start on.
    lines: Vec<usize>,
    /// The name it refuses, if any.
    refuse: Option<&'static str>,
}

impl Seen {
    /// Keeps a node's name, or refuses it.
    ///
    /// # Arguments
    ///
    /// * `node` - The node just made.
    ///
    /// # Returns
    ///
    /// Nothing, where it is kept.
    ///
    /// # Errors
    ///
    /// The node is the one this refuses.
    fn saw(&mut self, node: &crate::graph::NodeFile) -> yaml::Made<()> {
        if self.refuse == Some(node.node.name.as_str()) {
            return Err(format!("{} is not wanted here", node.node.name));
        }
        self.names.push(node.node.name.clone());
        Ok(())
    }
}

impl yaml::Observer for Seen {
    fn node(&mut self, v: &crate::graph::NodeFile) -> yaml::Made<()> {
        self.saw(v)
    }
}

impl xml::Observer for Seen {
    fn node(
        &mut self,
        v: &crate::graph::NodeFile,
        at: xml::Position,
    ) -> xml::Made<()> {
        self.lines.push(at.line);
        self.saw(v)
    }
}

/// An observer is shown every node of the tree as it is made, and the tree
/// it is handed back is the one [`parse`] makes.
#[test]
fn an_observer_sees_the_tree_being_made() {
    for (extension, format) in
        [("ytcs", ConfigFormat::Yaml), ("xtcs", ConfigFormat::Xml)]
    {
        let text = thermostat(extension);
        let tree = parse(format, &text).expect("the tree");
        let mut every: Vec<String> = [&tree.gateways, &tree.vehicle]
            .into_iter()
            .chain([&tree.payloads])
            .flatten()
            .flat_map(|typed| typed.nodes.iter())
            .map(|node| node.node.name.clone())
            .collect();
        let (seen, observed) = match format {
            ConfigFormat::Yaml => {
                let mut h = yaml::Observing(Seen::default());
                let file = yaml::parse(&text, &mut h).expect("observed");
                (h.0, file)
            }
            ConfigFormat::Xml => {
                let mut h = xml::Observing(Seen::default());
                let file = xml::parse(&text, &mut h).expect("observed");
                assert_eq!(h.0.lines.len(), h.0.names.len());
                (h.0, file)
            }
        };
        assert_eq!(observed, tree);
        let mut names = seen.names;
        names.sort();
        every.sort();
        assert_eq!(names, every);
    }
}

/// An observer's refusal stops the reading where the thing it refuses is.
#[test]
fn an_observers_refusal_stops_the_reading() {
    let yaml_text =
        "payloads:\n  - type device-file:\n      - payload: a\n      - payload: b\n";
    let mut h = yaml::Observing(Seen {
        refuse: Some("b"),
        ..Seen::default()
    });
    let said = yaml::parse(yaml_text, &mut h).expect_err("refused");
    assert!(said.to_string().contains("b is not wanted here"), "{said}");
    assert_eq!(h.0.names, ["a"]);
}
