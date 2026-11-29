//! The words a configuration used to say, and the words it says now.
//!
//! The side of the graph that commands tcspecial and takes its telemetry was
//! called `moc` while the ground was the only thing that could be there. It is
//! the gateway now, because a cFS or an F´ flight computer can stand where the
//! ground stood -- see "Gateways: what the vehicle answers to" in
//! `docs/tcspecial-design.rst` -- and every word a file wrote for that side was
//! renamed with it.
//!
//! Then the terminals: `payload-` and `gateway-` became `world-` and `moc-`,
//! for the two sides of the graph each stream travels between -- the world a
//! payload reads, and the MOC that commands it -- and their shape changed
//! with them. A sink lists names, a link is written to one, and a file in the
//! old words is told both.
//!
//! Then the programs: tcsgui and tcssim became tcs-gui and tcs-sim, a hyphen
//! after `tcs` for every program and library that neither flies nor is a
//! library a station or the vehicle runs on, so the sections named for them
//! were renamed too; and then tcs-gui became tcs-cfge, the configuration
//! editor, and its section with it. A configuration has a `tcs-cfge`
//! section; a simulator file has that and a `tcs-sim` section, and is held
//! to its own list, [`SIMULATOR_RENAMED`], since nothing else a
//! configuration renamed is in it.
//!
//! A file still written in the old words is refused here, by line, and told
//! the word to write instead. Refused rather than read as before, because one
//! word for two things is what the rename was for, and a reader that took
//! both would leave every file free to say either for good. And here rather
//! than in serde's words, because "unknown field `moc`" says what is wrong and
//! not what to do about it, and a node type nothing knows reads as a typing
//! mistake when it is a file that was right once.
//!
//! What a file says is read as the format reads it, so that a word in a
//! comment or inside a description is not taken for a key; the text is
//! searched only for the line to point at.

use quick_xml::events::Event;

use crate::format::ConfigFormat;

/// Where in a file an old word was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// A section of its own, at the top of the file.
    Section,
    /// A type a section groups its nodes by.
    NodeType,
    /// A key of a node: one of its links, or what it is told.
    Key,
}

/// One old word, where it was written, and the word for it now.
struct Renamed {
    old: &'static str,
    place: Place,
    new: &'static str,
    /// What else changed with the word, said after it, where anything did.
    then: &'static str,
    /// Whether the word was folded into `new` rather than renamed to it:
    /// `port` into `address`, which writes the host and the port together.
    /// `then` then says how to write it.
    merged: bool,
}

/// What a sink holds now, said after its new name.
const SINK: &str = ", and list under it the names a line may arrive by, as \
                    `[readings]`";

/// And what a source holds: each line as the node it reaches and the name
/// it arrives by.
const SOURCE: &str = ", and write each line under it as the node it reaches \
                      and a name that node lists, as `[gateway.readings]`";

/// Every word that was renamed, and the word it is now: the one list, which
/// the reader and its tests both read.
const RENAMED: &[Renamed] = &[
    Renamed {
        old: "moc",
        place: Place::Section,
        new: "gateways",
        then: "",
        merged: false,
    },
    Renamed {
        old: "moc",
        place: Place::NodeType,
        new: "gateway_radio",
        then: "",
        merged: false,
    },
    Renamed {
        old: "tee-moc",
        place: Place::NodeType,
        new: "tee-gateway",
        then: "",
        merged: false,
    },
    Renamed {
        old: "null-moc",
        place: Place::NodeType,
        new: "null-gateway",
        then: "",
        merged: false,
    },
    Renamed {
        old: "app_moc_veh",
        place: Place::NodeType,
        new: "app_gateway_veh",
        then: "",
        merged: false,
    },
    // The four terminals, named for the side of the graph each stream
    // belongs to: the world a payload reads, and the MOC that commands it.
    // Their shape changed with them: a sink lists the names a line may
    // arrive by, and a link is written to one of those.
    Renamed {
        old: "payload-in",
        place: Place::Key,
        new: "world-in",
        then: SINK,
        merged: false,
    },
    Renamed {
        old: "payload-out",
        place: Place::Key,
        new: "world-out",
        then: SOURCE,
        merged: false,
    },
    Renamed {
        old: "gateway-in",
        place: Place::Key,
        new: "moc-in",
        then: SINK,
        merged: false,
    },
    Renamed {
        old: "gateway-out",
        place: Place::Key,
        new: "moc-out",
        then: SOURCE,
        merged: false,
    },
    // One type of discrete lines with a direction became three, each with
    // the terminals of what its lines are, and the type says the direction
    // now. A file is told the three, and to take direction out.
    Renamed {
        old: "gpio",
        place: Place::NodeType,
        new: "gpio_in",
        then: " where its lines are watched, or gpio_out where they are \
               driven, or gpio_inout where they are driven and reported to \
               the ground -- and take direction out, which the type says now",
        merged: false,
    },
    Renamed {
        old: "app-moc-arg",
        place: Place::Key,
        new: "app-gateway-arg",
        then: "",
        merged: false,
    },
    // Named for the configuration editor, whose name had a hyphen put in,
    // and then was tcs-cfge.
    Renamed {
        old: "tcsgui",
        place: Place::Section,
        new: "tcs-cfge",
        then: "",
        merged: false,
    },
    Renamed {
        old: "tcs-gui",
        place: Place::Section,
        new: "tcs-cfge",
        then: "",
        merged: false,
    },
    Renamed {
        old: "port",
        place: Place::Key,
        new: "address",
        then: "write the host and the port together, as \
               address: \"<host>:<port>\", as ground_base is; \
               tools/convert-format.py rewrites a file so",
        merged: true,
    },
];

/// Every word a simulator file used to say, and the word it is now: the
/// sections named for the two programs that read it, renamed with them.
const SIMULATOR_RENAMED: &[Renamed] = &[
    Renamed {
        old: "tcsgui",
        place: Place::Section,
        new: "tcs-cfge",
        then: "",
        merged: false,
    },
    Renamed {
        old: "tcs-gui",
        place: Place::Section,
        new: "tcs-cfge",
        then: "",
        merged: false,
    },
    Renamed {
        old: "tcssim",
        place: Place::Section,
        new: "tcs-sim",
        then: "",
        merged: false,
    },
    Renamed {
        old: "payload_port",
        place: Place::Key,
        new: "payload_address",
        then: "write the host and the port together, as \
               payload_address: \"<host>:<port>\", a host alone for any \
               port and 0.0.0.0:<port> for any interface; \
               tools/convert-format.py rewrites a file so",
        merged: true,
    },
];

/// The renamed word, if any, a word in this place is.
///
/// # Arguments
///
/// * `table` - The words renamed in this kind of file.
/// * `place` - Where the word was written.
/// * `word`  - The word.
///
/// # Returns
///
/// The entry for it, or `None` for a word that was never renamed.
fn renamed(
    table: &'static [Renamed],
    place: Place,
    word: &str,
) -> Option<&'static Renamed> {
    table.iter().find(|r| r.place == place && r.old == word)
}

/// Says what a file must call something it still calls by its old name.
///
/// # Arguments
///
/// * `text`   - The file's text.
/// * `format` - What it is written in.
///
/// # Returns
///
/// A sentence naming the line the first old word is on, the word, and the
/// word to write instead; or `None` for a file that writes none of them, or
/// that does not parse, which the parser has its own words for.
pub fn refused(text: &str, format: ConfigFormat) -> Option<String> {
    refused_from(text, format, RENAMED)
}

/// Says what a simulator file must call a section it still calls by its old
/// name.
///
/// # Arguments
///
/// * `text`   - The file's text.
/// * `format` - What it is written in.
///
/// # Returns
///
/// A sentence naming the line the first old section is on, the section, and
/// its name now; or `None` for a file that has none of them, or that does
/// not parse.
pub fn refused_in_simulator(
    text: &str,
    format: ConfigFormat,
) -> Option<String> {
    refused_from(text, format, SIMULATOR_RENAMED)
}

/// Says what a file must call the first thing it calls by an old name.
///
/// # Arguments
///
/// * `text`   - The file's text.
/// * `format` - What it is written in.
/// * `table`  - The words renamed in this kind of file.
///
/// # Returns
///
/// A sentence naming the line, the old word, and the word to write instead;
/// or `None` for a file that writes none of them, or that does not parse.
fn refused_from(
    text: &str,
    format: ConfigFormat,
    table: &'static [Renamed],
) -> Option<String> {
    let (line, said) = match format {
        ConfigFormat::Yaml => in_yaml(text, table),
        ConfigFormat::Xml => in_xml(text, table),
    }?;
    let what = match said.place {
        Place::Section => format!("the {} section", said.old),
        Place::NodeType => format!("the node type {}", said.old),
        Place::Key => said.old.to_string(),
    };
    if said.merged {
        return Some(format!(
            "at line {line}, {what} is part of {} now: {}",
            said.new, said.then
        ));
    }
    Some(format!(
        "at line {line}, {what} is called {} now: rename it{}",
        said.new, said.then
    ))
}

/// Finds the first old word a YAML file writes, by line.
///
/// # Arguments
///
/// * `text`  - The file's text.
/// * `table` - The words renamed in this kind of file.
///
/// # Returns
///
/// The line, from 1, and the word; or `None` where there is none or the
/// text is not YAML.
fn in_yaml(
    text: &str,
    table: &'static [Renamed],
) -> Option<(usize, &'static Renamed)> {
    let file: serde_norway::Value = serde_norway::from_str(text).ok()?;
    let sections = file.as_mapping()?;
    let mut found: Vec<&'static Renamed> = Vec::new();
    for (key, value) in sections {
        if let Some(said) =
            key.as_str().and_then(|k| renamed(table, Place::Section, k))
        {
            found.push(said);
        }
        // Every section of nodes is a list of types, each an entry of one
        // key, `type` and the type, holding a list of nodes; anything else in
        // the file has neither types nor links.
        let entries = value.as_sequence().into_iter().flatten();
        for entry in entries.filter_map(serde_norway::Value::as_mapping) {
            // An entry that is not a type is a group of a simulator file,
            // whose keys are its settings.
            found.extend(
                entry
                    .keys()
                    .filter_map(|key| key.as_str())
                    .filter_map(|k| renamed(table, Place::Key, k)),
            );
            for (key, nodes) in entry {
                let typed = key.as_str().and_then(|k| k.strip_prefix("type "));
                if let Some(said) = typed
                    .and_then(|t| renamed(table, Place::NodeType, t.trim()))
                {
                    found.push(said);
                }
                let nodes = nodes.as_sequence().into_iter().flatten();
                for node in nodes.filter_map(serde_norway::Value::as_mapping) {
                    let keys = node.keys().filter_map(|key| key.as_str());
                    found.extend(
                        keys.filter_map(|k| renamed(table, Place::Key, k)),
                    );
                }
            }
        }
    }
    found
        .into_iter()
        .map(|said| (yaml_line(text, said), said))
        .min_by_key(|(line, _)| *line)
}

/// Finds the line of a YAML file an old word is written on.
///
/// A scan and not a parse: the parse has already said the word is there, and
/// this only points at it. A comment is passed over, so that a line that only
/// talks about the word is not the one pointed at.
///
/// # Arguments
///
/// * `text` - The file's text.
/// * `said` - The old word, and where it is written.
///
/// # Returns
///
/// The first line it is on, from 1; or the first line of the file where it
/// cannot be found, which is where a reader opens it.
fn yaml_line(text: &str, said: &Renamed) -> usize {
    let quoted = |rest: &str, word: &str| -> Option<usize> {
        let rest = rest.trim_start_matches(['"', '\'']);
        let after = rest.strip_prefix(word)?;
        let after = after.trim_start_matches(['"', '\'']);
        Some(rest.len() - after.len())
    };
    for (at, line) in text.lines().enumerate() {
        let line = uncommented(line);
        let hit = match said.place {
            // A section is a key at the top, flush with the margin.
            Place::Section => quoted(line, said.old)
                .is_some_and(|n| line[n..].trim_start().starts_with(':')),
            // A key, anywhere a node writes one: after the margin, a list's
            // dash, or a flow mapping's brace or comma.
            Place::Key => keys(line).any(|key| key == said.old),
            // An entry's key: `- type moc:`, quoted or not.
            Place::NodeType => {
                let entry = line.trim_start().trim_start_matches("- ");
                entry.trim_end().strip_suffix(':').is_some_and(|key| {
                    unquoted(key)
                        .strip_prefix("type ")
                        .is_some_and(|t| t.trim() == said.old)
                })
            }
        };
        if hit {
            return at + 1;
        }
    }
    1
}

/// A line of YAML without its comment, if it has one.
///
/// # Arguments
///
/// * `line` - The line.
///
/// # Returns
///
/// What is before a `#` that begins a comment: one at the start of the line
/// or after a space, and outside quotes.
pub(crate) fn uncommented(line: &str) -> &str {
    let mut quote = None;
    let mut before = ' ';
    for (at, c) in line.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '#') if before.is_whitespace() => return &line[..at],
            _ => {}
        }
        before = c;
    }
    line
}

/// The keys a line of YAML writes, and what each says, where it says it on
/// the same line, unquoted.
///
/// # Arguments
///
/// * `line` - The line, without its comment.
///
/// # Returns
///
/// Each key and the value after it, which is empty for a key whose value is
/// on the lines below.
pub(crate) fn keys_and_values(
    line: &str,
) -> impl Iterator<Item = (&str, &str)> {
    line.split(['{', ',', '}'])
        .filter_map(|part| {
            let part = part.trim_start().trim_start_matches("- ").trim_start();
            let (key, value) = part.split_once(':')?;
            Some((unquoted(key), unquoted(value)))
        })
        .filter(|(key, _)| !key.is_empty() && !key.contains(' '))
}

/// A word without the quotes and the spaces around it.
///
/// # Arguments
///
/// * `word` - The word, as a line writes it.
///
/// # Returns
///
/// The word itself.
fn unquoted(word: &str) -> &str {
    word.trim().trim_matches(['"', '\'']).trim()
}

/// The keys a line of YAML writes.
///
/// # Arguments
///
/// * `line` - The line, without its comment.
///
/// # Returns
///
/// Each key.
fn keys(line: &str) -> impl Iterator<Item = &str> {
    keys_and_values(line).map(|(key, _)| key)
}

/// Finds the first old word an XML file writes, by line.
///
/// The configuration is the root element; its sections are the elements in
/// it, their types the `<type>` elements in those, named by an attribute,
/// and a node's links and attributes the elements in the node.
///
/// # Arguments
///
/// * `text`  - The file's text.
/// * `table` - The words renamed in this kind of file.
///
/// # Returns
///
/// The line, from 1, and the word; or `None` where there is none or the
/// text is not well-formed XML.
fn in_xml(
    text: &str,
    table: &'static [Renamed],
) -> Option<(usize, &'static Renamed)> {
    let mut reader = quick_xml::Reader::from_str(text);
    reader.config_mut().trim_text(true);
    let line_at = |at: u64| {
        let at = usize::try_from(at).unwrap_or(usize::MAX).min(text.len());
        text.as_bytes()[..at]
            .iter()
            .filter(|b| **b == b'\n')
            .count()
            + 1
    };
    let mut depth = 0usize;
    loop {
        let event = reader.read_event().ok()?;
        let at = line_at(reader.buffer_position());
        // A section is a child of the root, a type a child of a section, a
        // node a child of a type, and a node's links and attributes children
        // of the node.
        let element = |tag: &quick_xml::events::BytesStart, depth: usize| {
            let name = tag.name().as_ref().to_string();
            match depth {
                2 => renamed(table, Place::Section, &name),
                3 if name == "type" => {
                    tag.attributes().flatten().find_map(|attribute| {
                        (attribute.key.as_ref() == "name")
                            .then(|| {
                                renamed(
                                    table,
                                    Place::NodeType,
                                    attribute.value.trim(),
                                )
                            })
                            .flatten()
                    })
                }
                // A node's keys; and, a level up, a simulator file's
                // group's, whose settings are children of the group.
                4 | 5 => renamed(table, Place::Key, &name),
                _ => None,
            }
        };
        match event {
            Event::Start(tag) => {
                depth += 1;
                if let Some(said) = element(&tag, depth) {
                    return Some((at, said));
                }
            }
            Event::Empty(tag) => {
                if let Some(said) = element(&tag, depth + 1) {
                    return Some((at, said));
                }
            }
            Event::End(_) => {
                depth = depth.saturating_sub(1);
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A configuration in the words it has now, in YAML, with `old` put in
    /// place of `new` on the line that says it.
    ///
    /// # Arguments
    ///
    /// * `new` - A line of the file as it is written now.
    /// * `old` - The same line in the old words.
    ///
    /// # Returns
    ///
    /// The file's text.
    fn yaml_with(new: &str, old: &str) -> String {
        let text = "description: a file\n\
                    gateways:\n  \
                    - type gateway_radio:\n      \
                    - gateway: down\n        \
                    world-in: [readings, switch]\n        \
                    moc-out:\n          \
                    - sensor.asked\n          \
                    - echo.asked\n          \
                    - drop.asked\n          \
                    - app.asked\n\
                    payloads:\n  \
                    - type device-file:\n      \
                    - { payload: sensor, moc-in: [asked] }\n      \
                    - payload: switch\n        \
                    path: /dev/gpiochip0\n        \
                    world-out: [down.switch]\n  \
                    - type gpio_in:\n      \
                    - manufacturer unknown:\n          \
                    - part unk-1:\n              \
                    - { payload: lines, lines: \"0\", path: /dev/gpiochip1 }\n\
                    vehicle:\n  \
                    - type tee-gateway:\n      \
                    - { compute: echo, moc-in: [asked] }\n  \
                    - type null-gateway:\n      \
                    - { compute: drop, moc-in: [asked] }\n  \
                    - type app_gateway_veh:\n      \
                    - compute: app\n        \
                    moc-in: [asked]\n        \
                    world-out: [down.readings]\n        \
                    app-gateway-arg: \"1\"\n";
        assert!(text.contains(new), "{new}");
        text.replacen(new, old, 1)
    }

    /// The same in XML.
    ///
    /// # Arguments
    ///
    /// * `new` - A piece of the file as it is written now.
    /// * `old` - The same in the old words.
    ///
    /// # Returns
    ///
    /// The file's text.
    fn xml_with(new: &str, old: &str) -> String {
        let text = "<?xml version=\"1.0\"?>\n\
                    <configuration>\n\
                    <description>a file</description>\n\
                    <gateways>\n\
                    <type name=\"gateway_radio\">\n\
                    <gateway name=\"down\">\n\
                    <world-in>readings</world-in>\n\
                    <world-in>switch</world-in>\n\
                    <moc-out>sensor.asked</moc-out>\n\
                    <moc-out>echo.asked</moc-out>\n\
                    <moc-out>drop.asked</moc-out>\n\
                    <moc-out>app.asked</moc-out>\n\
                    </gateway>\n\
                    </type>\n\
                    </gateways>\n\
                    <payloads>\n\
                    <type name=\"device-file\">\n\
                    <payload name=\"sensor\">\n\
                    <moc-in>asked</moc-in>\n\
                    </payload>\n\
                    <payload name=\"switch\">\n\
                    <path>/dev/gpiochip0</path>\n\
                    <world-out>down.switch</world-out>\n\
                    </payload>\n\
                    </type>\n\
                    <type name=\"gpio_in\">\n\
                    <manufacturer name=\"unknown\"><part name=\"unk-1\">\n\
                    <payload name=\"lines\"><lines>0</lines>\
                    <path>/dev/gpiochip1</path></payload>\n\
                    </part></manufacturer>\n\
                    </type>\n\
                    </payloads>\n\
                    <vehicle>\n\
                    <type name=\"tee-gateway\"><compute name=\"echo\">\
                    <moc-in>asked</moc-in></compute></type>\n\
                    <type name=\"null-gateway\"><compute name=\"drop\">\
                    <moc-in>asked</moc-in></compute></type>\n\
                    <type name=\"app_gateway_veh\"><compute name=\"app\">\n\
                    <moc-in>asked</moc-in>\n\
                    <world-out>down.readings</world-out>\n\
                    <app-gateway-arg>1</app-gateway-arg></compute></type>\n\
                    </vehicle>\n\
                    </configuration>\n";
        assert!(text.contains(new), "{new}");
        text.replace(new, old)
    }

    /// The line a piece of text is on, from 1.
    ///
    /// # Arguments
    ///
    /// * `text`  - The whole text.
    /// * `piece` - What to find in it, which must be there.
    ///
    /// # Returns
    ///
    /// The line it starts on.
    fn line_of(text: &str, piece: &str) -> usize {
        text[..text.find(piece).expect("it is there")]
            .matches('\n')
            .count()
            + 1
    }

    /// The files as written now are not refused, in either spelling: the
    /// check is for the old words and nothing else.
    #[test]
    fn a_file_in_the_new_words_is_taken() {
        assert_eq!(refused(&yaml_with("", ""), ConfigFormat::Yaml), None);
        assert_eq!(refused(&xml_with("", ""), ConfigFormat::Xml), None);

        // And loads, so that a file that does not is refused for its old word
        // and for nothing else.
        let dir = tempfile::tempdir().expect("a directory");
        for (extension, text) in
            [("ytcs", yaml_with("", "")), ("xtcs", xml_with("", ""))]
        {
            let path = dir.path().join(format!("new.{extension}"));
            tcsos::fs::write(&path, text).expect("written");
            crate::graph::Graph::load(&path)
                .unwrap_or_else(|e| panic!("{extension}: {e}"));
        }
    }

    /// Each old word, in YAML, is refused at its line with the new word.
    #[test]
    fn each_old_word_is_refused_in_yaml_with_the_new_one() {
        for (new, old, word, now) in [
            ("gateways:\n", "moc:\n", "the moc section", "gateways"),
            (
                "type gateway_radio:",
                "type moc:",
                "the node type moc",
                "gateway_radio",
            ),
            (
                "type tee-gateway:",
                "\"type tee-moc\":",
                "the node type tee-moc",
                "tee-gateway",
            ),
            (
                "type null-gateway:",
                "type null-moc:",
                "the node type null-moc",
                "null-gateway",
            ),
            (
                "type app_gateway_veh:",
                "type app_moc_veh:",
                "the node type app_moc_veh",
                "app_gateway_veh",
            ),
            (
                "moc-in: [asked] }",
                "gateway-in: [asked] }",
                "gateway-in",
                "moc-in",
            ),
            ("moc-out:", "gateway-out:", "gateway-out", "moc-out"),
            ("world-in:", "payload-in:", "payload-in", "world-in"),
            ("world-out:", "payload-out:", "payload-out", "world-out"),
            (
                "app-gateway-arg:",
                "app-moc-arg:",
                "app-moc-arg",
                "app-gateway-arg",
            ),
        ] {
            let text = yaml_with(new, old);
            let said = refused(&text, ConfigFormat::Yaml)
                .unwrap_or_else(|| panic!("{old} should be refused"));
            let line = line_of(&text, old);
            assert!(
                said.starts_with(&format!(
                    "at line {line}, {word} is called {now} now"
                )),
                "{said}"
            );
            assert!(said.contains("now: rename it"), "{said}");
        }
    }

    /// Each old word, in XML, is refused at its line with the new word.
    #[test]
    fn each_old_word_is_refused_in_xml_with_the_new_one() {
        for (new, old, word, now) in [
            ("gateways>", "moc>", "the moc section", "gateways"),
            (
                "<type name=\"gateway_radio\">",
                "<type name=\"moc\">",
                "the node type moc",
                "gateway_radio",
            ),
            (
                "<type name=\"tee-gateway\">",
                "<type name=\" tee-moc \">",
                "the node type tee-moc",
                "tee-gateway",
            ),
            (
                "<type name=\"null-gateway\">",
                "<type name=\"null-moc\">",
                "the node type null-moc",
                "null-gateway",
            ),
            (
                "<type name=\"app_gateway_veh\">",
                "<type name=\"app_moc_veh\">",
                "the node type app_moc_veh",
                "app_gateway_veh",
            ),
            ("moc-in>", "gateway-in>", "gateway-in", "moc-in"),
            ("moc-out>", "gateway-out>", "gateway-out", "moc-out"),
            ("world-in>", "payload-in>", "payload-in", "world-in"),
            ("world-out>", "payload-out>", "payload-out", "world-out"),
            (
                "app-gateway-arg>",
                "app-moc-arg>",
                "app-moc-arg",
                "app-gateway-arg",
            ),
        ] {
            let text = xml_with(new, old);
            let said = refused(&text, ConfigFormat::Xml)
                .unwrap_or_else(|| panic!("{old} should be refused"));
            let line = line_of(&text, old);
            assert!(
                said.starts_with(&format!(
                    "at line {line}, {word} is called {now} now"
                )),
                "{said}"
            );
        }
    }

    /// An old word that is only talked about -- in a comment, a description
    /// or a node's name -- is not a word the file writes, and is taken.
    #[test]
    fn an_old_word_only_talked_about_is_taken() {
        let yaml = format!(
            "# moc: was the section, and type: moc the radio\n\
             description: \"moc: type: moc, gateway-in: true\"\n{}",
            yaml_with("gateway: down", "gateway: moc")
        );
        assert_eq!(refused(&yaml, ConfigFormat::Yaml), None);

        let xml = xml_with("<gateway name=\"down\">", "<gateway name=\"moc\">")
            .replace(
                "<description>a file</description>",
                "<!-- <moc><type>moc</type><gateway-in/></moc> -->\n\
             <description>&lt;moc&gt; type moc</description>",
            );
        assert_eq!(refused(&xml, ConfigFormat::Xml), None);
    }

    /// Every old word, in both spellings, stops the file from loading, and
    /// the complaint names the file, the line and the word to write: the
    /// whole of the rule, as a program reading a configuration meets it.
    #[test]
    fn a_file_in_an_old_word_does_not_load_and_is_told_the_new_one() {
        let dir = tempfile::tempdir().expect("a directory");
        let mut asked = 0;
        for said in RENAMED {
            for (extension, text) in
                [("ytcs", yaml_with_old(said)), ("xtcs", xml_with_old(said))]
            {
                let path = dir.path().join(format!("old.{extension}"));
                tcsos::fs::write(&path, &text).expect("written");
                let why = crate::graph::Graph::load(&path)
                    .expect_err("an old word is refused")
                    .to_string();
                assert!(why.contains(&path.display().to_string()), "{why}");
                assert!(
                    why.contains(&format!(
                        "at line {}, ",
                        line_of(&text, &old_piece(said, extension))
                    )),
                    "{why}"
                );
                let told = if said.merged {
                    format!(" is part of {} now: {}", said.new, said.then)
                } else {
                    format!(
                        " is called {} now: rename it{}",
                        said.new, said.then
                    )
                };
                assert!(why.contains(&told), "{why}");
                asked += 1;
            }
        }
        assert_eq!(asked, 2 * RENAMED.len());
    }

    /// A simulator file is held to its own list: a section named for a
    /// program by its old name is refused, in both spellings, at its line,
    /// and told the name now; and a simulator file that is read is read
    /// through the same refusal.
    #[test]
    fn a_simulator_file_with_an_old_section_is_told_the_new_one() {
        let sections = SIMULATOR_RENAMED
            .iter()
            .filter(|s| s.place == Place::Section);
        for said in sections {
            let yaml = format!(
                "description: a file\n{}:\n  ready: \"127.0.0.1:7900\"\n",
                said.old
            );
            let told = format!(
                "at line 2, the {} section is called {} now: rename it",
                said.old, said.new
            );
            assert_eq!(
                refused_in_simulator(&yaml, ConfigFormat::Yaml),
                Some(told.clone())
            );
            let why = crate::sim_config::SimConfigFile::parse(
                &yaml,
                ConfigFormat::Yaml,
            )
            .expect_err("an old section is refused")
            .to_string();
            assert!(why.contains(&told), "{why}");

            let xml = format!(
                "<simulator>\n<description>a file</description>\n\
                 <{0}><ready>127.0.0.1:7900</ready></{0}>\n</simulator>\n",
                said.old
            );
            assert_eq!(
                refused_in_simulator(&xml, ConfigFormat::Xml),
                Some(told.replace("line 2", "line 3"))
            );
        }
    }

    /// A simulator file in the new names is taken, and so is a configuration
    /// word that was never a simulator file's.
    #[test]
    fn a_simulator_file_in_the_new_names_is_taken() {
        let yaml =
            "description: a file\ntcs-sim:\n  ready: \"127.0.0.1:7900\"\n\
                    tcs-cfge:\n  nodes: []\nmoc: []\n";
        assert_eq!(refused_in_simulator(yaml, ConfigFormat::Yaml), None);
    }

    /// The piece of a file that writes an old word, as the two helpers below
    /// write it.
    ///
    /// # Arguments
    ///
    /// * `said`      - The old word.
    /// * `extension` - `ytcs` or `xtcs`.
    ///
    /// # Returns
    ///
    /// The piece, to be found in the file.
    fn old_piece(said: &Renamed, extension: &str) -> String {
        match (said.place, extension) {
            (Place::Section, "ytcs") => format!("{}:", said.old),
            (Place::NodeType, "ytcs") => format!("type {}:", said.old),
            (Place::Key, "ytcs") => format!("{}:", said.old),
            (Place::Section, _) => format!("<{}>", said.old),
            (Place::NodeType, _) => format!("<type name=\"{}\">", said.old),
            (Place::Key, _) => format!("<{}", said.old),
        }
    }

    /// The YAML file with one old word in it.
    ///
    /// # Arguments
    ///
    /// * `said` - The old word.
    ///
    /// # Returns
    ///
    /// The file's text.
    fn yaml_with_old(said: &Renamed) -> String {
        match said.place {
            Place::Section if said.new == "gateways" => {
                yaml_with("gateways:\n", "moc:\n")
            }
            // A section that was renamed and kept its place: written last.
            Place::Section => format!(
                "{}{}:\n  nodes: []\n",
                yaml_with("description", "description"),
                said.old
            ),
            Place::NodeType => yaml_with(
                &format!("type {}:", said.new),
                &format!("type {}:", said.old),
            ),
            // A word folded into another is written beside what it was
            // folded into, as it was: a port under the lines' path, which is
            // where a file in the old words would have one.
            Place::Key if said.merged => yaml_with(
                "path: /dev/gpiochip0",
                &format!(
                    "{}: \"5000\"\n        path: /dev/gpiochip0",
                    said.old
                ),
            ),
            Place::Key => {
                yaml_with(&format!("{}:", said.new), &format!("{}:", said.old))
            }
        }
    }

    /// The XML file with one old word in it.
    ///
    /// # Arguments
    ///
    /// * `said` - The old word.
    ///
    /// # Returns
    ///
    /// The file's text.
    fn xml_with_old(said: &Renamed) -> String {
        match said.place {
            Place::Section if said.new == "gateways" => {
                xml_with("gateways>", "moc>")
            }
            Place::Section => xml_with(
                "</configuration>",
                &format!("<{0}></{0}>\n</configuration>", said.old),
            ),
            Place::NodeType => xml_with(
                &format!("<type name=\"{}\">", said.new),
                &format!("<type name=\"{}\">", said.old),
            ),
            Place::Key if said.merged => xml_with(
                "<path>/dev/gpiochip0</path>",
                &format!(
                    "<{0}>5000</{0}>\n<path>/dev/gpiochip0</path>",
                    said.old
                ),
            ),
            Place::Key => {
                xml_with(&format!("<{}", said.new), &format!("<{}", said.old))
                    .replace(
                        &format!("</{}", said.new),
                        &format!("</{}", said.old),
                    )
            }
        }
    }

    /// A simulated payload's setting folded into another, `payload_port`
    /// into `payload_address`, is refused at its line in both spellings and
    /// told how it is written now; and a simulator file that is read is read
    /// through the same refusal.
    #[test]
    fn a_simulator_file_with_a_folded_setting_is_told_how_to_write_it() {
        let merged = SIMULATOR_RENAMED.iter().filter(|s| s.place == Place::Key);
        let mut asked = 0;
        for said in merged {
            assert!(said.merged, "{}", said.old);
            let told = |line: usize| {
                format!(
                    "at line {line}, {} is part of {} now: {}",
                    said.old, said.new, said.then
                )
            };
            let yaml = format!(
                "simulated_payloads:\n  - type network:\n      \
                 - payload: p\n        protocol: udp\n        \
                 {}: 7000\n",
                said.old
            );
            assert_eq!(
                refused_in_simulator(&yaml, ConfigFormat::Yaml),
                Some(told(5))
            );
            let why = crate::sim_config::SimConfigFile::parse(
                &yaml,
                ConfigFormat::Yaml,
            )
            .expect_err("a folded setting is refused")
            .to_string();
            assert!(why.contains(&told(5)), "{why}");

            let xml = format!(
                "<simulator>\n<simulated_payloads>\n\
                 <type name=\"network\">\n<payload name=\"p\">\n\
                 <protocol>udp</protocol>\n<{0}>7000</{0}>\n</payload>\n\
                 </type>\n</simulated_payloads>\n</simulator>\n",
                said.old
            );
            assert_eq!(
                refused_in_simulator(&xml, ConfigFormat::Xml),
                Some(told(6))
            );

            // And in a group's settings, which its payloads take.
            let yaml = format!(
                "simulated_payload_groups:\n  - group: g\n    {}: 7000\n",
                said.old
            );
            assert_eq!(
                refused_in_simulator(&yaml, ConfigFormat::Yaml),
                Some(told(3))
            );
            let xml = format!(
                "<simulator>\n<simulated_payload_groups>\n\
                 <group name=\"g\">\n<{0}>7000</{0}>\n</group>\n\
                 </simulated_payload_groups>\n</simulator>\n",
                said.old
            );
            assert_eq!(
                refused_in_simulator(&xml, ConfigFormat::Xml),
                Some(told(4))
            );
            asked += 1;
        }
        assert!(asked > 0, "payload_port is in the list");
    }

    /// A comment that mentions the word on an earlier line does not move
    /// the line pointed at.
    #[test]
    fn a_comment_is_not_the_line_pointed_at() {
        let text = format!(
            "# Each node is told gateway-out: below\n{}",
            yaml_with("moc-out:", "gateway-out:")
        );
        let said = refused(&text, ConfigFormat::Yaml).expect("refused");
        let line = line_of(&text, "    gateway-out:");
        assert!(said.starts_with(&format!("at line {line}, ")), "{said}");
    }
}
