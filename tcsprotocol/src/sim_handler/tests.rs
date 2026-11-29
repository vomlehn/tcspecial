//! The simulator file readers' own tests: that every file of an old or a
//! wrong shape is refused at its line, that the documents' simulator files
//! read, that a handler of a program's own is given every payload, and that
//! a refusal stops the reading where it is.
use std::path::{Path, PathBuf};

use crate::sim_config::SimConfigFile;

/// The files of `tests/refused-sim`: simulator files, some with a
/// physical section in a shape it had before, or a wrong one.
///
/// # Returns
///
/// Each file's path, in name order.
fn refused() -> Vec<PathBuf> {
    let dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/refused-sim");
    let mut files: Vec<PathBuf> = tcsos::fs::read_dir(&dir)
        .expect("tests/refused-sim")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    files
}

/// Reads a simulator file.
///
/// # Arguments
///
/// * `file` - The file.
///
/// # Returns
///
/// What is wrong with it, or `None` where it reads.
fn read(file: &Path) -> Option<String> {
    SimConfigFile::load(file).err().map(|e| e.to_string())
}

/// Every file of `tests/refused-sim` is refused, at a line.
#[test]
fn every_file_of_the_old_or_a_wrong_shape_is_refused() {
    let files = refused();
    assert!(files.len() > 10, "{files:?}");
    for file in files {
        let why =
            read(&file).unwrap_or_else(|| panic!("{} is read", file.display()));
        assert!(why.contains("line"), "{}: {why}", file.display());
    }
}

/// Every simulator file and physical model the manuals and the designs
/// show in YAML is in the shape they are read in.
#[test]
fn the_documents_simulator_files_and_models_read() {
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs");
    let mut shown = 0;
    for name in crate::MANUALS.iter().chain(&crate::DESIGNS) {
        let text =
            tcsos::fs::read_to_string(docs.join(name)).expect("a document");
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            if line.trim() != ".. code-block:: yaml" {
                continue;
            }
            let indent = line.len() - line.trim_start().len() + 3;
            let block: Vec<&str> = lines[at + 1..]
                .iter()
                .take_while(|l| {
                    l.trim().is_empty()
                        || l.len() - l.trim_start().len() >= indent
                })
                .map(|l| l.get(indent..).unwrap_or(""))
                .collect();
            let block = block.join("\n");
            if block.trim_start().starts_with(crate::NOT_BUILT) {
                continue;
            }
            let keys = |key: &str| {
                block.lines().any(|l| l.trim_end() == format!("{key}:"))
            };
            let said = if keys("world")
                || keys("simulated_payloads")
                || keys("simulated_payload_groups")
            {
                SimConfigFile::parse(&block, crate::ConfigFormat::Yaml)
                    .map(|_| ())
            } else {
                continue;
            };
            shown += 1;
            if let Err(e) = said {
                panic!("{name}:{}: {e}\n{block}", at + 1);
            }
        }
    }
    assert!(shown >= 7, "{shown}");
}

/// A file of the old shape is told to run the converter, and the
/// converter rewrites it into a file that reads, which it then leaves
/// as it is.
#[test]
fn the_converter_rewrites_the_old_shape_into_one_that_reads() {
    let converter = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tools/convert-format.py");
    let dir = tempfile::tempdir().expect("a directory");
    for file in refused() {
        let name = file.file_name().expect("a name").to_string_lossy();
        if !name.starts_with("old-") {
            continue;
        }
        let why = read(&file).expect("refused");
        assert!(why.contains("convert-format.py"), "{name}: {why}");

        let copy = dir.path().join(name.as_ref());
        tcsos::fs::copy(&file, &copy).expect("copied");
        let convert = || {
            let ran = tcsos::process::Command::new("python3")
                .arg(&converter)
                .arg(&copy)
                .status()
                .expect("python3 runs the converter");
            assert!(ran.success(), "{name}");
            tcsos::fs::read_to_string(&copy).expect("read")
        };
        let once = convert();
        assert_eq!(read(&copy), None, "{name}: {once}");
        assert_eq!(convert(), once, "{name}: converted twice");
    }
}

use super::{xml, yaml};
use crate::TcsError;

/// Every shipped simulator file, which is YAML.
///
/// # Returns
///
/// Each `-sim.yaml` file under `examples/`, in name order.
fn shipped() -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack =
        vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples")];
    while let Some(at) = stack.pop() {
        for entry in tcsos::fs::read_dir(&at).expect("a directory") {
            let path = entry.expect("an entry").path();
            if tcsos::fs::metadata(&path).is_ok_and(|m| m.is_dir()) {
                stack.push(path);
            } else if path.to_string_lossy().ends_with("-sim.yaml") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// A handler that makes the names of the simulated payloads, and nothing
/// else, and refuses the payload of one name.
struct Names {
    /// The name it refuses, if any.
    refuse: Option<&'static str>,
    /// The line each XML payload starts on, in the order made.
    lines: Vec<usize>,
}

impl Names {
    /// Makes a payload's name, or refuses it.
    ///
    /// # Arguments
    ///
    /// * `name` - The payload's name.
    ///
    /// # Returns
    ///
    /// The name.
    ///
    /// # Errors
    ///
    /// The payload is the one this refuses.
    fn named(&self, name: String) -> yaml::Made<String> {
        if self.refuse == Some(name.as_str()) {
            return Err(format!("{name} is not wanted here"));
        }
        Ok(name)
    }
}

impl yaml::Handler for Names {
    type Settings = ();
    type Group = ();
    type Payload = String;
    type PayloadType = Vec<String>;
    type Component = ();
    type ComponentType = ();
    type Connection = ();
    type World = ();
    type Placed = ();
    type Page = ();
    type Editor = ();
    type File = Vec<String>;

    fn settings(&mut self, _: yaml::SettingsParts) -> yaml::Made<()> {
        Ok(())
    }

    fn group(&mut self, _: yaml::GroupParts) -> yaml::Made<()> {
        Ok(())
    }

    fn payload(&mut self, parts: yaml::PayloadParts) -> yaml::Made<String> {
        self.named(parts.name)
    }

    fn payload_type(
        &mut self,
        parts: yaml::PayloadTypeParts<Self>,
    ) -> yaml::Made<Vec<String>> {
        Ok(parts.payloads)
    }

    fn component(&mut self, _: yaml::ComponentParts) -> yaml::Made<()> {
        Ok(())
    }

    fn component_type(
        &mut self,
        _: yaml::ComponentTypeParts<Self>,
    ) -> yaml::Made<()> {
        Ok(())
    }

    fn connection(&mut self, _: yaml::ConnectionParts) -> yaml::Made<()> {
        Ok(())
    }

    fn world(&mut self, _: yaml::WorldParts<Self>) -> yaml::Made<()> {
        Ok(())
    }

    fn placed(&mut self, _: yaml::PlacedParts) -> yaml::Made<()> {
        Ok(())
    }

    fn page(&mut self, _: yaml::PageParts) -> yaml::Made<()> {
        Ok(())
    }

    fn editor(&mut self, _: yaml::EditorParts<Self>) -> yaml::Made<()> {
        Ok(())
    }

    fn file(
        &mut self,
        parts: yaml::FileParts<Self>,
    ) -> yaml::Made<Vec<String>> {
        Ok(parts.payloads.into_iter().flatten().collect())
    }
}

impl xml::Handler for Names {
    type Settings = ();
    type Group = ();
    type Payload = String;
    type PayloadType = Vec<String>;
    type File = Vec<String>;

    fn settings(&mut self, _: xml::SettingsParts) -> xml::Made<()> {
        Ok(())
    }

    fn group(&mut self, _: xml::GroupParts) -> xml::Made<()> {
        Ok(())
    }

    fn payload(&mut self, parts: xml::PayloadParts) -> xml::Made<String> {
        self.lines.push(parts.at.line);
        self.named(parts.name)
    }

    fn payload_type(
        &mut self,
        parts: xml::PayloadTypeParts<Self>,
    ) -> xml::Made<Vec<String>> {
        Ok(parts.payloads)
    }

    fn file(&mut self, parts: xml::FileParts<Self>) -> xml::Made<Vec<String>> {
        Ok(parts.payloads.into_iter().flatten().collect())
    }
}

/// A file of two payloads, in YAML.
const TWO_YAML: &str = "simulated_payloads:\n  - type network:\n      \
                        - payload: a\n        protocol: udp\n      \
                        - payload: b\n        protocol: udp\n";

/// The same, in XML.
const TWO_XML: &str = "<simulator>\n<simulated_payloads>\n\
                       <type name=\"network\">\n\
                       <payload name=\"a\"><protocol>udp</protocol></payload>\n\
                       <payload name=\"b\"><protocol>udp</protocol></payload>\n\
                       </type>\n</simulated_payloads>\n</simulator>\n";

/// A handler of a program's own is given every payload the tree holds, in
/// either language, and each XML payload says where it is.
#[test]
fn a_handler_of_its_own_is_given_every_payload() {
    for path in shipped() {
        let text = tcsos::fs::read_to_string(&path).expect("the file");
        let tree = super::parse(crate::ConfigFormat::Yaml, &text)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut names = Names {
            refuse: None,
            lines: Vec::new(),
        };
        let mut said = yaml::parse(&text, &mut names).expect("read");
        said.sort();
        let held: Vec<String> = tree
            .simulated_payloads
            .iter()
            .map(|p| p.name.clone())
            .collect();
        assert_eq!(said, held, "{}", path.display());
    }
    let mut names = Names {
        refuse: None,
        lines: Vec::new(),
    };
    assert_eq!(xml::parse(TWO_XML, &mut names).expect("read"), ["a", "b"]);
    assert_eq!(names.lines, [4, 5]);
}

/// A handler's refusal stops the reading where the thing refused is.
#[test]
fn a_handlers_refusal_stops_the_reading_where_it_is() {
    let mut names = Names {
        refuse: Some("b"),
        lines: Vec::new(),
    };
    let said = yaml::parse(TWO_YAML, &mut names).expect_err("refused");
    let TcsError::Yaml(error) = &said else {
        panic!("{said}")
    };
    assert!(said.to_string().contains("b is not wanted here"), "{said}");
    assert!(
        said.to_string()
            .contains("simulated_payloads[0].type network[1]"),
        "{said}"
    );
    assert_eq!(error.location().map(|at| at.line()), Some(5), "{said}");
    let said = xml::parse(TWO_XML, &mut names).expect_err("refused");
    let TcsError::Xml { line, column, .. } = &said else {
        panic!("{said}")
    };
    assert!(said.to_string().contains("b is not wanted here"), "{said}");
    assert_eq!((*line, *column), (5, 1), "{said}");
}

/// An observer that keeps each payload's name as it is made.
#[derive(Default)]
struct Seen {
    /// The names, in the order made.
    names: Vec<String>,
}

impl yaml::Observer for Seen {
    fn payload(&mut self, v: &crate::sim_config::SimPayload) -> yaml::Made<()> {
        self.names.push(v.name.clone());
        Ok(())
    }
}

impl xml::Observer for Seen {
    fn payload(
        &mut self,
        v: &crate::sim_config::SimPayload,
        _: xml::Position,
    ) -> xml::Made<()> {
        self.names.push(v.name.clone());
        Ok(())
    }
}

/// An observer is shown every payload as the tree is made, and the tree it
/// is handed back is the one [`super::parse`] makes, in either language;
/// and the two languages make one tree of one file.
#[test]
fn an_observer_sees_the_tree_being_made() {
    for path in shipped() {
        let text = tcsos::fs::read_to_string(&path).expect("the file");
        let tree = super::parse(crate::ConfigFormat::Yaml, &text).expect("it");
        let mut seen = yaml::Observing(Seen::default());
        let observed = yaml::parse(&text, &mut seen).expect("observed");
        assert_eq!(format!("{observed:?}"), format!("{tree:?}"));
        let mut names = seen.0.names;
        names.sort();
        let held: Vec<String> = tree
            .simulated_payloads
            .iter()
            .map(|p| p.name.clone())
            .collect();
        assert_eq!(names, held, "{}", path.display());
    }
    let mut seen = xml::Observing(Seen::default());
    let from_xml = xml::parse(TWO_XML, &mut seen).expect("observed");
    assert_eq!(seen.0.names, ["a", "b"]);
    let from_yaml =
        super::parse(crate::ConfigFormat::Yaml, TWO_YAML).expect("read");
    assert_eq!(format!("{from_xml:?}"), format!("{from_yaml:?}"));
}

/// What the readers refuse of a file's sections, each in the user's words
/// and at its place.
#[test]
fn a_section_there_is_none_of_is_refused_by_name() {
    for (format, text, says) in [
        (
            crate::ConfigFormat::Yaml,
            "description: x\ntcs_sim:\n  ready: 127.0.0.1:1\n",
            "it is spelled tcs-sim",
        ),
        (
            crate::ConfigFormat::Yaml,
            "description: x\nthermal_mass:\n  - name: zone\n",
            "world section",
        ),
        (
            crate::ConfigFormat::Yaml,
            "tcs-sim:\n  ready: 127.0.0.1:1\n  ready: 127.0.0.1:2\n",
            "the tcs-sim section states ready twice",
        ),
        (
            crate::ConfigFormat::Xml,
            "<simulator><tcs-cfge/></simulator>",
            "only in YAML",
        ),
        (
            crate::ConfigFormat::Xml,
            "<simulator><tcs-sim><ready>a</ready><ready>b</ready>\
             </tcs-sim></simulator>",
            "<tcs-sim> states ready twice",
        ),
        (
            crate::ConfigFormat::Xml,
            "<simulator><simulated_payload_groups><group name=\"g\">\
             <simulate value=\"true\"/></group>\
             </simulated_payload_groups></simulator>",
            "the attribute value",
        ),
        (
            crate::ConfigFormat::Xml,
            "<configuration/>",
            "a simulator file is a <simulator> element",
        ),
    ] {
        let e = super::parse(format, text).expect_err(text).to_string();
        assert!(e.contains(says), "{text}: {e}");
        assert!(e.contains("line"), "{text}: {e}");
    }
}

/// A chip's connects, written as a mapping of a terminal for each thing it
/// measures, reads the same from either language: one text, in the order
/// written; and one naming a measurement twice is refused.
#[test]
fn a_chips_connects_reads_the_same_in_both_languages() {
    use crate::format::ConfigFormat;
    let yaml = "simulated_payloads:\n  - type i2c:\n      - manufacturer ti:\n\
                \x20         - part ina226:\n              - payload: eps\n\
                \x20               connects: { current: load.current, \
                bus_voltage: battery.voltage }\n";
    let xml = "<simulator><simulated_payloads><type name=\"i2c\">\
               <manufacturer name=\"ti\"><part name=\"ina226\">\
               <payload name=\"eps\"><connects><current>load.current</current>\
               <bus_voltage>battery.voltage</bus_voltage></connects></payload>\
               </part></manufacturer></type></simulated_payloads></simulator>";
    for (format, text) in [(ConfigFormat::Yaml, yaml), (ConfigFormat::Xml, xml)]
    {
        let file = crate::sim_handler::parse(format, text).expect("it reads");
        assert_eq!(
            file.simulated_payloads[0].settings.connects.as_deref(),
            Some("current=load.current, bus_voltage=battery.voltage"),
            "{format:?}"
        );
    }
    let twice = yaml.replace(
        "current: load.current",
        "current: load.current, current: a.b",
    );
    let why = crate::sim_handler::parse(ConfigFormat::Yaml, &twice)
        .map(|_| ())
        .expect_err("twice");
    assert!(why.to_string().contains("current"), "{why}");
}
