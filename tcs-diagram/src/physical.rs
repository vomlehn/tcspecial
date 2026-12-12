//! How the simulator file's physical model is drawn: its components as nodes
//! in the Physical pane, its connections as links between them, and each
//! simulated device's `connects` as a link between its component and the
//! device node it simulates.
//!
//! The Physical pane is left of the devices, at negative x in the
//! coordinates the configuration holds -- see `crate::pane`. A component
//! is drawn where the simulator file's `tcs-cfge` section says it was put,
//! kept inside the pane; one the section does not place is laid out here,
//! down the pane by name, so that a model nobody has arranged is drawn the
//! same every time it is opened, in the one order a model has.
//!
//! A physical node is the one shape no node of a configuration's has -- a
//! hexagon, pointed at both ends, with a dotted edge -- in the Physical pane's
//! own reddish purple, and labelled with its type as well as its name. It
//! has at most two terminals, both on its right, towards the devices: one
//! output, at the top, that every value it gives out leaves by, and one
//! input, under it, that everything it takes in arrives at. A component's
//! terminals are many and named, but a line's terminal is in the file, and
//! a box for each would leave no room for the name. A physical link
//! is dashed and drawn in that purple, where a configuration's links are
//! solid: two things, and not the colour alone, say it is the simulator's.

use crate::look::{PHYSICAL_LINE, PHYSICAL_TINT};
use crate::pane::{
    edges_of, node_ceil, Dividers, Pane, NAMES, NODE_STEP_MM, PX_PER_MM,
};
use crate::view::{LinkLook, NodeLook, OnSheet, TerminalLook};
use crate::{route, style};
use tcsprotocol::node::physical::terminal::Terminal;

/// How big a physical node is drawn, in pixels: narrower than every node of
/// a configuration's, so that its size is a second thing that tells it
/// apart, and so that the links leaving it have room beside it in the
/// Physical pane; and wide enough for a name beside its terminals.
pub const SIZE: (u32, u32) = (150, 44);

/// How far from a terminal's left a line meets it, and how far from its top:
/// the middle of its right side, where [`looks`] ends every physical line.
pub const TERMINAL_RIGHT: f32 = style::TERMINAL.0 as f32;
pub const TERMINAL_MIDDLE: f32 = style::TERMINAL.1 as f32 / 2.0;

/// The type a physical node is drawn as, for the windows' lists: never one of
/// a configuration's.
pub const NODE_TYPE: &str = "physical";

/// One component of a model, as the drawing needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component<'a> {
    /// What it is called.
    pub name: &'a str,
    /// Its type: `heater`, `thermal_mass` and so on.
    pub kind: &'a str,
    /// Whether something is wrong with it, which paints it orange.
    pub faulty: bool,
    /// Where the simulator file's `tcs-cfge` section says it was put, if it
    /// says.
    pub placed: Option<(i32, i32)>,
    /// Its terminals, as its settings make them: see
    /// `tcsprotocol::node::physical::Component::terminals`. A selector
    /// switch's outputs are named by its positions, which its type alone
    /// does not know.
    pub terminals: &'a [Terminal],
}

/// A simulated device's `connects`, as the drawing needs it: which device
/// node, and which terminal of which component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Join<'a> {
    /// The device node that is simulated.
    pub device: &'a str,
    /// The terminal it is joined to, as the file writes it:
    /// `zone.temperature`.
    pub terminal: &'a str,
}

/// A simulator file's physical model and joins, owned, as a window that reads
/// the file itself draws them: see [`of_simulator`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Drawn {
    /// Each component's name and type, in name order.
    pub components: Vec<(String, String)>,
    /// Each connection, from and to, in the order of what they join.
    pub connections: Vec<(String, String)>,
    /// Each simulated device and a terminal it is joined to.
    pub joins: Vec<(String, String)>,
    /// Where the `tcs-cfge` section put each component it places, by name.
    pub placed: std::collections::BTreeMap<String, (i32, i32)>,
    /// Each component's terminals, as its settings make them, by name; one
    /// named nowhere here has its type's.
    pub terminals: std::collections::BTreeMap<String, Vec<Terminal>>,
}

impl Drawn {
    /// The nodes and links of this model, as [`looks`] makes them.
    ///
    /// # Arguments
    ///
    /// * `nodes`    - The configuration's nodes on the page drawn.
    /// * `dividers` - Where the panes are.
    /// * `shift`    - What is added to every x: see [`looks`].
    ///
    /// # Returns
    ///
    /// The nodes, and the links.
    pub fn looks(
        &self,
        nodes: &[OnSheet],
        dividers: Dividers,
        shift: i32,
    ) -> (Vec<NodeLook>, Vec<LinkLook>) {
        let components: Vec<Component> = self
            .components
            .iter()
            .map(|(name, kind)| Component {
                name,
                kind,
                faulty: false,
                placed: self.placed.get(name).copied(),
                terminals: self
                    .terminals
                    .get(name)
                    .map_or_else(|| of_type(kind), Vec::as_slice),
            })
            .collect();
        let connections: Vec<(&str, &str)> = self
            .connections
            .iter()
            .map(|(from, to)| (from.as_str(), to.as_str()))
            .collect();
        let joins: Vec<Join> = self
            .joins
            .iter()
            .map(|(device, terminal)| Join { device, terminal })
            .collect();
        looks(&components, &connections, &joins, nodes, dividers, shift)
    }
}

/// What a simulator file's world draws on one page: its components that
/// the `tcs-cfge` section puts on that page -- on the top page, those it puts
/// on no subdiagram's -- its connections, and every simulated device's
/// `connects`, its group's where it states none.
///
/// # Arguments
///
/// * `sim`  - The simulator file.
/// * `page` - The page drawn: a subdiagram's name, or `None` for the top.
///
/// # Returns
///
/// What is drawn, in the one order the model has.
pub fn of_simulator(
    sim: &tcsprotocol::sim_config::SimConfigFile,
    page: Option<&str>,
) -> Drawn {
    let mut drawn = Drawn::default();
    if let Some(world) = &sim.world {
        drawn.components = world
            .physical
            .components
            .iter()
            .map(|c| (c.name().to_string(), c.type_name().to_string()))
            .collect();
        drawn.components.sort();
        drawn.terminals = world
            .physical
            .components
            .iter()
            .map(|c| (c.name().to_string(), c.terminals()))
            .collect();
        drawn.connections = world
            .physical
            .connections
            .iter()
            .map(|c| (c.from.clone(), c.to.clone()))
            .collect();
        drawn.connections.sort();
    }
    if let Some(tcs_cfge) = &sim.tcs_cfge {
        drawn.placed = tcs_cfge
            .nodes
            .iter()
            .map(|placed| (placed.name.clone(), (placed.x, placed.y)))
            .collect();
    }
    // The page's components only: one the editor put on a subdiagram's page
    // is drawn there and nowhere else, and one it put on none is the top
    // page's.
    let pages = sim.tcs_cfge.as_ref().map(|tcs_cfge| &tcs_cfge.pages);
    let page_of = |name: &String| {
        pages?
            .iter()
            .find(|(_, components)| components.contains(name))
            .map(|(page, _)| page.as_str())
    };
    drawn.components.retain(|(name, _)| page_of(name) == page);
    for device in &sim.simulated_devices {
        if let Some(said) = sim.settings_of(device).connects {
            for terminal in tcsprotocol::sim_config::terminals_of(&said) {
                drawn
                    .joins
                    .push((device.name.clone(), terminal.to_string()));
            }
        }
    }
    drawn.joins.sort();
    drawn
}

/// How much of the Physical pane right of its nodes is kept for the lanes
/// the joins run down to the devices, in pixels.
pub const LANES: i32 = 24;

/// The narrowest a node is drawn, however narrow the pane: its two
/// terminals and the hexagon's points, with the name elided to its first
/// letters. A tenth of the working width, the narrowest the pane is let be
/// (see `settings::LEAST`), less the lanes: the node and its lanes fit even
/// then, and the pane is dragged wider to read the names.
pub const NARROWEST: u32 = 72;

/// Where one component is drawn, in the coordinates the file holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    /// Its upper left corner.
    pub at: (i32, i32),
    /// Its width and height.
    pub size: (u32, u32),
}

/// How wide a physical node is drawn in a pane this wide.
///
/// As wide as [`SIZE`] where the pane has room for that and the lanes the
/// joins run down beside it, and narrower where it has not, so that a
/// narrow pane keeps its nodes in it rather than under the devices. Never
/// narrower than [`NARROWEST`], which still holds both terminals and a
/// little of the name.
///
/// # Arguments
///
/// * `dividers` - Where the panes are.
///
/// # Returns
///
/// The width, in pixels.
pub fn width_in(dividers: Dividers) -> i32 {
    let (left, right) = edges_of(Pane::Physical, dividers);
    let room = right - node_ceil(left) - LANES;
    let room = if room >= SIZE.0 as i32 {
        room
    } else {
        right - left - LANES
    };
    (SIZE.0 as i32).min(room).max(NARROWEST as i32)
}

/// Where a physical node put at `at` is drawn: inside the Physical pane, clear
/// of its heading, and left of the lanes the joins run down.
///
/// Brought back inside rather than refused, as a configuration's node is
/// (see `crate::pane::confine`): a node pushed at the edge moves along it,
/// and a position from a file written for wider panes still draws the node
/// where it can be seen and pressed.
///
/// # Arguments
///
/// * `at`       - Where it was put, its upper left corner, in the
///                coordinates the file holds.
/// * `dividers` - Where the panes are.
///
/// # Returns
///
/// Where it is drawn.
pub fn confine(at: (i32, i32), dividers: Dividers) -> (i32, i32) {
    let (left, right) = edges_of(Pane::Physical, dividers);
    let furthest = (right - LANES - width_in(dividers)).max(left);
    let top = node_ceil(NAMES.0 + NAMES.1);
    (at.0.clamp(left, furthest), at.1.max(top))
}

/// Where each component goes.
///
/// One the `tcs-cfge` section placed goes where it was put, brought inside the
/// pane by [`confine`]; one it did not goes down the pane, in name order, a
/// step apart, clear of the heading. Then, in that order, any that covers
/// one before it steps down until it is clear, as a configuration's nodes
/// do (see `crate::pane::settle`): of two in one place the first keeps it,
/// and none is drawn where it hides another.
///
/// # Arguments
///
/// * `placed`   - For each component, in the order drawn, where it was put,
///                if anywhere.
/// * `dividers` - Where the panes are, which says how wide the Physical pane
///                is.
///
/// # Returns
///
/// Each component's place.
pub fn layout(placed: &[Option<(i32, i32)>], dividers: Dividers) -> Vec<Place> {
    let (left, right) = edges_of(Pane::Physical, dividers);
    let width = width_in(dividers);
    let x = if right - node_ceil(left) - LANES >= SIZE.0 as i32 {
        node_ceil(left)
    } else {
        left
    };
    // One step of the node grid between one node and the next.
    let gap = (NODE_STEP_MM as f64 * PX_PER_MM).round() as i32;
    let size = (width as u32, SIZE.1);
    let mut y = node_ceil(NAMES.0 + NAMES.1);
    let mut places: Vec<Place> = placed
        .iter()
        .map(|placed| match placed {
            Some(at) => Place {
                at: confine(*at, dividers),
                size,
            },
            None => {
                let place = Place { at: (x, y), size };
                y = node_ceil(y + SIZE.1 as i32 + gap);
                place
            }
        })
        .collect();
    let covers = |a: (i32, i32), b: (i32, i32)| {
        a.0 < b.0 + width
            && b.0 < a.0 + width
            && a.1 < b.1 + SIZE.1 as i32
            && b.1 < a.1 + SIZE.1 as i32
    };
    for at in 1..places.len() {
        // A bound on the steps, as settle has, so that nothing a file says
        // can keep this going.
        for _ in 0..200 {
            let here = places[at].at;
            if !places[..at].iter().any(|other| covers(here, other.at)) {
                break;
            }
            places[at].at.1 = node_ceil(here.1 + 32);
        }
    }
    places
}

/// What a physical node looks like.
///
/// # Arguments
///
/// * `component` - The component.
/// * `at`        - Where its upper left corner is, in pixels.
/// * `size`      - Its width and height: [`SIZE`], or what [`layout`]
///                 makes it.
///
/// # Returns
///
/// Everything the markup needs to draw it.
pub fn node_look(
    component: &Component,
    at: (i32, i32),
    size: (u32, u32),
) -> NodeLook {
    let outline = style::Outline::Hexagon;
    let edge = style::Edge::Dotted;
    let none = TerminalLook {
        shown: false,
        x: 0.0,
        y: 0.0,
        rightward: false,
    };
    // Each terminal shown where the type has a terminal that way, its arrow
    // the way the value goes: out of the node rightwards, or into it.
    let terminal = |output: bool| {
        let (x, y) = terminal_at(size, output);
        TerminalLook {
            shown: has(component.terminals, output),
            x: x as f32,
            y: y as f32,
            rightward: output,
        }
    };
    NodeLook {
        name: component.name.to_string(),
        node_type: component.kind.to_string(),
        type_line: component.kind.to_string(),
        x: at.0 as f32,
        y: at.1 as f32,
        width: size.0 as f32,
        height: size.1 as f32,
        outline: "hexagon",
        shape: style::shape_of(outline, size),
        edge: style::edge_of(outline, edge, size),
        inner: style::inner_of(outline, edge, size),
        border: 1.0,
        face: "mono",
        label_size: 13.0,
        label_weight: 700,
        label_italic: false,
        tint: if component.faulty {
            style::ERROR_TINT
        } else {
            PHYSICAL_TINT
        }
        .to_string(),
        mark: crate::look::MARK,
        faulty: component.faulty,
        // Its type is said along its top, as every node's is: a physical
        // node's shape is the one shape for every type, so the words are
        // what tell a heater from a zone.
        summary: String::new(),
        openable: false,
        // The two on the right, in the slots of the corners they are drawn
        // in -- the output top right, the input bottom right -- so that the
        // type along the top stops short of the one there.
        moc_in: terminal(false),
        moc_out: none.clone(),
        world_in: none,
        world_out: terminal(true),
        terminal_column: (style::TERMINAL_COLUMN as i32
            + style::room_of(outline, size)) as f32,
        inset: style::room_of(outline, size) as f32,
        terminal_row: style::TERMINAL_ROW as f32,
        type_band: {
            let (left, right) = style::type_band(
                outline,
                size,
                at,
                (false, has(component.terminals, true)),
            );
            (left as f32, right as f32)
        },
    }
}

/// The terminals of a type, as a component of it has them where its
/// settings say nothing more.
///
/// # Arguments
///
/// * `kind` - The type.
///
/// # Returns
///
/// Its terminals; none for a type there is no such component of.
pub fn of_type(kind: &str) -> &'static [Terminal] {
    tcsprotocol::node::physical::terminals_of(kind).unwrap_or_default()
}

/// Whether a component has a terminal that way.
///
/// # Arguments
///
/// * `terminals` - The component's terminals.
/// * `output`    - Whether the terminal asked about is an output.
///
/// # Returns
///
/// `true` where one of them goes that way.
fn has(terminals: &[Terminal], output: bool) -> bool {
    use tcsprotocol::node::physical::terminal::Direction;
    let wanted = if output {
        Direction::Out
    } else {
        Direction::In
    };
    terminals.iter().any(|t| t.direction == wanted)
}

/// Where a physical node's output or input terminal is drawn, from its upper
/// left corner.
///
/// At the right, the output in the top row and the input in the bottom
/// one, in from the right by however far the hexagon's side is in along the
/// terminal's rows.
///
/// # Arguments
///
/// * `size`   - The node's width and height.
/// * `output` - Whether it is the output.
///
/// # Returns
///
/// The terminal's upper left corner, in pixels from the node's.
pub fn terminal_at(size: (u32, u32), output: bool) -> (i32, i32) {
    let inset = style::TERMINAL_INSET as i32;
    let tall = style::TERMINAL.1 as i32;
    let y = if output {
        inset
    } else {
        size.1 as i32 - inset - tall
    };
    let room = style::hexagon_room(size.1, y, y + tall);
    (size.0 as i32 - inset - style::TERMINAL.0 as i32 - room, y)
}

/// Every physical node and link, as the markup draws them.
///
/// Each connection joins two components; each join joins a component to the
/// device node it is joined to, and is drawn only where that node is
/// on the page drawn. A connection or join naming a component the model has
/// not is drawn nowhere: what is wrong with it is said elsewhere, by the
/// checking, and a line to nowhere would be a guess about where it went.
///
/// # Arguments
///
/// * `components`  - The model's components, in the order they are laid out.
/// * `connections` - The model's connections, each from an output to an
///                   input, as the file writes them.
/// * `joins`       - Each simulated device's `connects`.
/// * `nodes`       - The configuration's nodes on the page drawn.
/// * `dividers`    - Where the panes are.
/// * `shift`       - What is added to every x, for a window that draws the
///                   sheet with the Physical pane at its own nought.
///
/// # Returns
///
/// The nodes, and the links.
pub fn looks(
    components: &[Component],
    connections: &[(&str, &str)],
    joins: &[Join],
    nodes: &[OnSheet],
    dividers: Dividers,
    shift: i32,
) -> (Vec<NodeLook>, Vec<LinkLook>) {
    let names: Vec<&str> = components.iter().map(|c| c.name).collect();
    let placed: Vec<Option<(i32, i32)>> =
        components.iter().map(|c| c.placed).collect();
    let places = layout(&placed, dividers);
    let place_of =
        |name: &str| names.iter().position(|n| *n == name).map(|i| places[i]);

    let drawn: Vec<NodeLook> = components
        .iter()
        .zip(&places)
        .map(|(component, place)| {
            node_look(component, (place.at.0 + shift, place.at.1), place.size)
        })
        .collect();

    // Where a line leaves or arrives at a component: the right of its
    // output or its input terminal, halfway down it.
    let end_at = |place: Place, output: bool| {
        let (x, y) = terminal_at(place.size, output);
        (
            (place.at.0 + shift + x + style::TERMINAL.0 as i32) as f32,
            (place.at.1 + y + style::TERMINAL.1 as i32 / 2) as f32,
        )
    };
    let mut links = Vec::new();
    // Each connection a loop out of its output's terminal, past the right of
    // the nodes, and back into its input's, a little further out each, so
    // that two do not run down one line.
    for (n, (from, to)) in connections.iter().enumerate() {
        let (Some((a, _)), Some((b, _))) =
            (from.split_once('.'), to.split_once('.'))
        else {
            continue;
        };
        let (Some(a_at), Some(b_at)) = (place_of(a), place_of(b)) else {
            continue;
        };
        let start = end_at(a_at, true);
        let end = end_at(b_at, false);
        let right = (a_at.at.0 + a_at.size.0 as i32 + shift) as f32;
        let out = right + 8.0 + 6.0 * (n % 3) as f32;
        let points = [start, (out, start.1), (out, end.1), end];
        let tip = crate::view::tip_of(from, to, None, None);
        links.push(link(&points, tip));
    }

    // Each join between its component's terminal and the left of its
    // device's node, the arrow the way the data goes: out of the output to
    // the simulated device that reports it, and from a simulated device
    // into the input it drives.
    for (n, join) in joins.iter().enumerate() {
        let Some((component, terminal)) = join.terminal.split_once('.') else {
            continue;
        };
        let Some(place) = place_of(component) else {
            continue;
        };
        let Some(node) = nodes
            .iter()
            .find(|node| node.here && node.name == join.device)
        else {
            continue;
        };
        let terminals = components
            .iter()
            .find(|c| c.name == component)
            .map(|c| c.terminals)
            .unwrap_or_default();
        let input =
            terminals
                .iter()
                .find(|t| t.name == terminal)
                .is_some_and(|t| {
                    t.direction
                        == tcsprotocol::node::physical::terminal::Direction::In
                });
        let (_, tall) = crate::pane::size_of(node.node_type);
        let mine = end_at(place, !input);
        let theirs = (
            (node.at.0 + shift) as f32,
            (node.at.1 + tall as i32 / 2) as f32,
        );
        // Down the gap between the Physical pane and the devices, each a
        // little apart.
        let across = (shift as f32 - 6.0 - 4.0 * (n % 4) as f32).max(mine.0);
        let mut points =
            vec![mine, (across, mine.1), (across, theirs.1), theirs];
        // Named by the side the data leaves, so the tip reads the way the
        // arrow points: the terminal, which the drawing does not label, is
        // what tells heat from heater_1 where both enter one box.
        let tip = if input {
            points.reverse();
            crate::view::tip_of(join.device, join.terminal, None, None)
        } else {
            crate::view::tip_of(join.terminal, join.device, None, None)
        };
        links.push(link(&points, tip));
    }
    (drawn, links)
}

/// One physical link along `points`.
///
/// # Arguments
///
/// * `points` - The route, from where the data leaves to where it arrives.
/// * `tip`    - What a pointer resting on it is told: see `tip_of`.
///
/// # Returns
///
/// The link, dashed, with its arrowhead at the last point, and no label:
/// the lanes between the Physical pane and the devices are narrow, and a
/// terminal's name in each would be written over the next. What a link
/// joins is said by its tip, and in the physical window, by name.
fn link(points: &[(f32, f32)], tip: String) -> LinkLook {
    let last = points[points.len() - 1];
    let before = points[points.len() - 2];
    let arrives_right = last.0 >= before.0;
    let ends = route::Ends {
        from: points[0],
        to: last,
        leaves_right: points[1].0 >= points[0].0,
        arrives_right,
    };
    let (label_x, label_y) = route::label_on(ends, points);
    LinkLook {
        ink: PHYSICAL_LINE.to_string(),
        route: dashed(points),
        head: route::arrow(ends),
        marker: String::new(),
        label_x,
        label_y,
        wide: false,
        label: String::new(),
        comment: String::new(),
        tip,
    }
}

/// A route drawn as dashes, as path data: a dash of eight pixels and a gap
/// of five, the pattern carried round each corner.
///
/// # Arguments
///
/// * `points` - The route's corners, in order.
///
/// # Returns
///
/// The path data, one `M`/`L` pair a dash.
pub fn dashed(points: &[(f32, f32)]) -> String {
    const DASH: f32 = 8.0;
    const GAP: f32 = 5.0;
    let mut out = String::new();
    // How far into the pattern the next run starts, so that a dash cut by a
    // corner goes on round it.
    let mut phase = 0.0f32;
    for pair in points.windows(2) {
        let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
        let span = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
        if span < 0.5 {
            continue;
        }
        let (ux, uy) = ((x2 - x1) / span, (y2 - y1) / span);
        let mut along = 0.0f32;
        while along < span {
            if phase < DASH {
                let end = (along + DASH - phase).min(span);
                out.push_str(&format!(
                    "M {:.1} {:.1} L {:.1} {:.1} ",
                    x1 + ux * along,
                    y1 + uy * along,
                    x1 + ux * end,
                    y1 + uy * end
                ));
                phase += end - along;
                along = end;
            } else {
                let end = (along + DASH + GAP - phase).min(span);
                phase += end - along;
                along = end;
            }
            if phase >= DASH + GAP {
                phase = 0.0;
            }
        }
    }
    out.trim_end().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pane::default_dividers;

    /// A selector switch is drawn with an output, its positions' outputs,
    /// which its type alone does not have: the terminals drawn are the
    /// component's, as its settings make them.
    #[test]
    fn a_selector_is_drawn_with_its_outputs() {
        let sim = tcsprotocol::sim_config::SimConfigFile::parse(
            "world:\n  physical:\n    components:\n      \
             - type selector_switch:\n          - component: fan\n            \
             value_type: u8\n            positions: { low: 0, high: 0 }\n",
            tcsprotocol::ConfigFormat::Yaml,
        )
        .expect("the file reads");
        let (nodes, _) =
            of_simulator(&sim, None).looks(&[], default_dividers(), 0);
        assert_eq!(nodes.len(), 1);
        assert!(nodes[0].world_out.shown, "its positions' outputs");
        assert!(nodes[0].moc_in.shown, "its input");
    }

    /// Each page draws the components the `tcs-cfge` section puts on it, and
    /// the top page those it puts on none.
    #[test]
    fn each_page_draws_its_own_components() {
        let sim = tcsprotocol::sim_config::SimConfigFile::parse(
            "world:\n  physical:\n    components:\n      \
             - type heater:\n          - component: heater_1\n            \
             power: \"4 W\"\n            voltage: \"28 V\"\n          \
             - component: heater_2\n            power: \"4 W\"\n            \
             voltage: \"28 V\"\n\
             tcs-cfge:\n  nodes: []\n  pages:\n    zone: [heater_2]\n",
            tcsprotocol::ConfigFormat::Yaml,
        )
        .expect("the file reads");
        let names = |page| -> Vec<String> {
            of_simulator(&sim, page)
                .components
                .into_iter()
                .map(|(name, _)| name)
                .collect()
        };
        assert_eq!(names(None), ["heater_1"]);
        assert_eq!(names(Some("zone")), ["heater_2"]);
        assert!(names(Some("elsewhere")).is_empty());
    }

    /// The components go down the Physical pane in the order given, inside
    /// it, on the node grid, clear of its heading, and none on another.
    #[test]
    fn the_components_go_down_the_physical_pane() {
        let dividers = default_dividers();
        let places = layout(&[None, None, None], dividers);
        let (left, right) = edges_of(Pane::Physical, dividers);
        for (i, place) in places.iter().enumerate() {
            let (x, y) = place.at;
            assert_eq!(place.size, SIZE, "{places:?}");
            assert!(x >= left && x + SIZE.0 as i32 <= right, "{places:?}");
            assert!(y >= NAMES.0 + NAMES.1, "{places:?}");
            assert!(crate::pane::is_on_node_grid(y), "{places:?}");
            if i > 0 {
                assert!(y >= places[i - 1].at.1 + SIZE.1 as i32, "{places:?}");
            }
        }
        assert!(right <= 0, "the Physical pane is left of the devices");
    }

    /// Heaters that warm a zone are drawn as nodes of their own, apart from
    /// the zone, with a line from each heater's output terminal into the
    /// zone's input terminal; and a join leaves or arrives at the terminal
    /// of the component it names.
    #[test]
    fn the_heaters_stand_apart_from_the_zone_they_warm() {
        let connections = [
            ("heater_1.heat", "zone.heat"),
            ("heater_2.heat", "zone.heat"),
        ];
        let dividers = default_dividers();
        let places = layout(&[None, None, None], dividers);
        let zone = places[2];
        for pair in places.windows(2) {
            assert!(
                pair[1].at.1 >= pair[0].at.1 + pair[0].size.1 as i32,
                "none on another: {places:?}"
            );
        }

        let component = |name, kind| Component {
            name,
            kind,
            faulty: false,
            placed: None,
            terminals: of_type(kind),
        };
        let components = [
            component("heater_1", "heater"),
            component("heater_2", "heater"),
            component("zone", "thermal_mass"),
        ];
        let node = |name: &str, y| OnSheet {
            name: name.to_string(),
            node_type: "network",
            function: None,
            at: (34, y),
            here: true,
            drawn: Default::default(),
        };
        let nodes = [node("temp_1", 34), node("gpio-out-1", 200)];
        let joins = [
            Join {
                device: "temp_1",
                terminal: "zone.temperature",
            },
            Join {
                device: "gpio-out-1",
                terminal: "heater_1.on",
            },
        ];
        let (drawn, links) = looks(
            &components,
            &connections,
            &joins,
            &nodes,
            dividers,
            dividers.physical,
        );
        let order: Vec<&str> = drawn.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(order, ["heater_1", "heater_2", "zone"]);
        assert!(drawn.iter().all(|n| n.height == SIZE.1 as f32));
        // Two lines for the heat and two for the joins.
        assert_eq!(links.len(), 4);

        // The zone's temperature leaves by the zone's output terminal, and
        // heater_1's switching arrives at heater_1's input terminal: each at
        // the right of its terminal, halfway down it. A dashed line starts
        // with a dash, but may end in a gap, so the end is looked for within
        // a gap of the terminal, on its row.
        let point = |place: Place, output: bool| {
            let (x, y) = terminal_at(place.size, output);
            (
                (place.at.0 + dividers.physical + x) as f32
                    + style::TERMINAL.0 as f32,
                (place.at.1 + y) as f32 + style::TERMINAL.1 as f32 / 2.0,
            )
        };
        let parse = |said: &str| {
            let mut it = said.split(' ').map(|n| n.parse::<f32>().unwrap());
            (it.next().unwrap(), it.next().unwrap())
        };
        let first =
            |n: usize| parse(links[n].route[2..].split(" L ").next().unwrap());
        let ends = |n: usize, wanted: (f32, f32)| {
            let last = parse(links[n].route.rsplit(" L ").next().unwrap());
            assert!(
                last.1 == wanted.1
                    && (0.0..=5.0).contains(&(last.0 - wanted.0)),
                "ends at {last:?}, not at {wanted:?}: {}",
                links[n].route
            );
        };
        // Each heater's heat out of its output and into the zone's input.
        for (n, heater) in places[..2].iter().enumerate() {
            assert_eq!(first(n), point(*heater, true), "{}", links[n].route);
            ends(n, point(zone, false));
        }
        assert_eq!(first(2), point(zone, true), "{}", links[2].route);
        ends(3, point(places[0], false));
    }

    /// A physical node is a hexagon, the one outline no configuration's node
    /// has, with one output terminal and one input terminal, both inside it
    /// and clear of each other, and none of a kind its type has not.
    #[test]
    fn a_physical_node_is_a_hexagon_with_one_terminal_each_way() {
        let component = |kind| Component {
            name: "it",
            kind,
            faulty: false,
            placed: None,
            terminals: of_type(kind),
        };
        for size in [SIZE, (super::NARROWEST, SIZE.1)] {
            let look = node_look(&component("heater"), (0, 0), size);
            assert_eq!(look.outline, "hexagon");
            let shown: Vec<&TerminalLook> =
                [&look.moc_in, &look.moc_out, &look.world_in, &look.world_out]
                    .into_iter()
                    .filter(|t| t.shown)
                    .collect();
            assert_eq!(shown.len(), 2, "one each way: {look:?}");
            let (out, into) = (&look.world_out, &look.moc_in);
            assert!(out.rightward && !into.rightward);
            assert!(out.y + style::TERMINAL.1 as f32 <= into.y, "apart");
            // Both inside the hexagon at both of their corners on the right.
            let polygon = style::polygon_of(style::Outline::Hexagon, size);
            let half = size.1 as f32 / 2.0;
            for t in [out, into] {
                assert!(t.y + style::TERMINAL.1 as f32 <= size.1 as f32);
                let right = t.x + style::TERMINAL.0 as f32;
                for y in [t.y, t.y + style::TERMINAL.1 as f32] {
                    let edge =
                        polygon[2].0 - style::POINT * ((y - half).abs() / half);
                    assert!(right <= edge, "{t:?} pokes out at row {y}");
                }
            }
        }
        // A zone gives out its temperature and takes heat; a type there is
        // no such component of has neither.
        let zone = node_look(&component("thermal_mass"), (0, 0), SIZE);
        assert!(zone.world_out.shown && zone.moc_in.shown);
        let unknown = node_look(&component("nonesuch"), (0, 0), SIZE);
        assert!(!unknown.world_out.shown && !unknown.moc_in.shown);
        // And no node type is drawn as one.
        for kind in style::NodeType::ALL {
            assert_ne!(kind.appearance().outline, style::Outline::Hexagon);
        }
    }

    /// A component the `tcs-cfge` section placed is drawn where it was put,
    /// brought inside the pane when it was put outside it; one it did not
    /// place goes down the pane; and one put on top of another steps down
    /// until it is clear, the first keeping its place.
    #[test]
    fn a_placed_component_is_drawn_where_it_was_put() {
        let dividers = default_dividers();
        let (left, right) = edges_of(Pane::Physical, dividers);
        let top = node_ceil(NAMES.0 + NAMES.1);
        let put = (left + 4, 300);
        let places = layout(
            &[Some(put), None, Some((right + 500, -40)), Some(put)],
            dividers,
        );
        assert_eq!(places[0].at, put, "where it was put");
        assert_eq!(places[1].at.1, top, "the first unplaced, at the top");
        let pushed = places[2].at;
        assert!(pushed.1 >= top, "below the heading: {places:?}");
        assert!(
            pushed.0 + places[2].size.0 as i32 + LANES <= right,
            "left of the lanes: {places:?}"
        );
        // Brought in where confine brings it, and then down past the
        // unplaced one at the top, which was there first.
        let brought = confine((right + 500, -40), dividers);
        assert_eq!(brought.1, top);
        assert_eq!(pushed.0, brought.0);
        assert!(pushed.1 >= places[1].at.1 + SIZE.1 as i32, "{places:?}");
        assert_eq!(places[3].at.0, put.0);
        assert!(
            places[3].at.1 >= put.1 + SIZE.1 as i32,
            "the second in one place steps down: {places:?}"
        );

        // And what the file says reaches the drawing.
        let drawn = Drawn {
            components: vec![("zone".into(), "thermal_mass".into())],
            placed: [("zone".to_string(), put)].into_iter().collect(),
            ..Drawn::default()
        };
        let (nodes, _) = drawn.looks(&[], dividers, 0);
        assert_eq!((nodes[0].x, nodes[0].y), (put.0 as f32, put.1 as f32));
    }

    /// A narrow Physical pane keeps its nodes in it, with the joins' lanes
    /// beside them, rather than drawing them under the devices; a wide one
    /// draws them at their full width.
    #[test]
    fn a_narrow_pane_narrows_its_nodes() {
        let least = crate::pane::WORKING_WIDTH * crate::settings::LEAST / 100;
        for physical in [least, 105, 192, 400] {
            let dividers = Dividers {
                physical,
                ..default_dividers()
            };
            let (left, right) = edges_of(Pane::Physical, dividers);
            let places = layout(&[None, None], dividers);
            for place in &places {
                let end = place.at.0 + place.size.0 as i32;
                assert!(place.at.0 >= left, "{physical}: {places:?}");
                assert!(end + LANES <= right, "{physical}: {places:?}");
                assert_eq!(
                    place.size.0 == SIZE.0,
                    right - left >= SIZE.0 as i32 + LANES + 8,
                    "{physical}: {places:?}"
                );
            }
        }
    }

    /// A connection is drawn between its two components and a join between
    /// a component and its device's node, both dashed and in the Physical
    /// pane's line colour; a join to a node not on the page is not drawn.
    #[test]
    fn connections_and_joins_are_dashed_links() {
        let components = [
            Component {
                name: "heater_1",
                kind: "heater",
                faulty: false,
                placed: None,
                terminals: of_type("heater"),
            },
            Component {
                name: "zone",
                kind: "thermal_mass",
                faulty: true,
                placed: None,
                terminals: of_type("thermal_mass"),
            },
        ];
        let nodes = [OnSheet {
            name: "temp_1".to_string(),
            node_type: "network",
            function: None,
            at: (34, 34),
            here: true,
            drawn: Default::default(),
        }];
        let joins = [
            Join {
                device: "temp_1",
                terminal: "zone.temperature",
            },
            Join {
                device: "elsewhere",
                terminal: "heater_1.on",
            },
        ];
        let dividers = default_dividers();
        let (drawn, links) = looks(
            &components,
            &[("heater_1.heat", "zone.heat")],
            &joins,
            &nodes,
            dividers,
            dividers.physical,
        );
        assert_eq!(drawn.len(), 2);
        assert!(drawn[1].faulty && !drawn[0].faulty);
        assert_eq!(drawn[0].node_type, "heater");
        assert!(drawn.iter().all(|n| n.x >= 0.0), "shifted into view");
        assert_eq!(links.len(), 2, "the join to elsewhere is not drawn");
        for link in &links {
            assert_eq!(link.ink, PHYSICAL_LINE);
            assert!(link.route.matches('M').count() > 2, "dashed");
        }
        // Each tells a resting pointer what it joins, by terminal, which the
        // drawing does not say: a line into a heater's input and one into
        // the zone's heat enter one box.
        assert_eq!(links[0].tip, "heater_1.heat \u{2192} zone.heat");
        assert_eq!(links[1].tip, "zone.temperature \u{2192} temp_1");
        // The zone's temperature is an output: its join arrives at the
        // device, going right.
        assert!(links[1]
            .head
            .contains(&format!("{}", 34 + dividers.physical)));
    }

    /// Dashes go round corners, and an empty route draws nothing.
    #[test]
    fn a_dashed_route_keeps_its_pattern() {
        assert_eq!(dashed(&[(0.0, 0.0), (0.0, 0.0)]), "");
        let one = dashed(&[(0.0, 0.0), (26.0, 0.0)]);
        assert_eq!(one.matches('M').count(), 2, "{one}");
        let corner = dashed(&[(0.0, 0.0), (4.0, 0.0), (4.0, 20.0)]);
        assert!(corner.starts_with("M 0.0 0.0 L 4.0 0.0"), "{corner}");
        assert!(corner.contains("M 4.0 0.0 L 4.0 4.0"), "{corner}");
    }
}
