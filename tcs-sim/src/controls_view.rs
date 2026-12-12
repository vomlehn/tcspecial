//! The Controls and displays pane of tcs-sim's window: every control a
//! person works by hand and every display a person reads, from the world's
//! model, kept up to the world, and each control moved in the world as it is
//! worked here. See "Controls and displays" in `docs/tcs-sim-design.rst`
//! and `ui/controls.slint`.

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::rc::Rc;
use tcsos::sync::Arc;
use tcsos::time::{Duration, Instant};
use tcsprotocol::link_type::Basic;
use tcsprotocol::node::physical::{
    bar_graph, constant, indicator_light, selector_switch, slider,
    toggle_switch, typed, Resolution,
};
use tcsprotocol::sim_config::SimConfigFile;

use crate::device::DeviceConfig;
use crate::node::physical::world::World;
use crate::scale::{self, Span};
use crate::{
    ControlRowProbe, ControlView, ControlsScene, LightLook, MainWindow,
    ScaleMark,
};

/// How often the pane is brought up to the world: often enough that a
/// value the vehicle drives a display to shows as it arrives, to the eye.
const REFRESH: Duration = Duration::from_millis(50);

/// One control or display of the world.
#[derive(Clone)]
struct Shown {
    /// Its place among the world's components.
    component: usize,
    /// Its type, as the simulator file writes it.
    kind: &'static str,
    /// Its name.
    name: String,
    /// The type of its values.
    basic: Basic,
    /// The place of the output whose value the pane shows.
    out: usize,
    /// A selector switch's positions' names, clockwise; empty for any
    /// other. Kept as names, which may cross to the window's thread, and
    /// made into the pane's model there, once: see [`attach`].
    positions: Vec<SharedString>,
    /// A slider's steps from its min to its max; none for any other.
    steps: u32,
    /// A slider's or a bar graph's scale, its length still to be given
    /// it by the pane: see [`views`]; `None` for any other.
    span: Option<Span>,
    /// A bar graph's figures, which say how full it is; `None` for any
    /// other.
    bar: Option<bar_graph::Resolved>,
    /// An indicator light's colours and labels, lit and unlit; `None` for
    /// any other.
    light: Option<indicator_light::Resolved>,
}

/// The world's controls and displays.
pub struct Scene {
    /// The world.
    world: Arc<World>,
    /// Each, in the model's order.
    shown: Vec<Shown>,
}

/// Finds the world's controls and displays, if it has any.
///
/// # Arguments
///
/// * `sim_file` - The simulator file, whose model the world was made from.
/// * `configs`  - The simulated devices, one of which at least is joined to
///                the world, which is how the world is reached.
///
/// # Returns
///
/// The scene, or `None` where there is no model, it has none, or no device
/// is joined to it.
pub fn scene(
    sim_file: &SimConfigFile,
    configs: &[DeviceConfig],
) -> Option<Scene> {
    let model = sim_file.physical().ok().flatten()?;
    // The world's components are the model's, in the model's order.
    let shown: Vec<Shown> = model
        .components
        .iter()
        .enumerate()
        .filter_map(|(component, c)| {
            let mut steps = 0;
            let (mut span, mut bar, mut light) = (None, None, None);
            // A scale from one slot to another, its room still to come.
            let span_of = |basic, min, max, vertical| Span {
                basic,
                low: typed::number(basic, min),
                high: typed::number(basic, max),
                length: 0.0,
                margin: 0.0,
                breadth: 0.0,
                vertical,
                type_size: 0.0,
            };
            let (kind, basic, out, positions) = match &c.what {
                Resolution::ToggleSwitch(figures) => (
                    "toggle_switch",
                    figures.value_type,
                    toggle_switch::OUT,
                    Vec::new(),
                ),
                Resolution::SelectorSwitch(figures) => (
                    "selector_switch",
                    figures.value_type,
                    // Its first position's: what the pane shows of it is
                    // which is chosen, not a value.
                    selector_switch::IN + 1,
                    figures
                        .positions
                        .iter()
                        .map(|p| SharedString::from(p.name))
                        .collect(),
                ),
                Resolution::Constant(figures) => (
                    "constant",
                    figures.value_type,
                    constant::WORLD_OUT,
                    Vec::new(),
                ),
                Resolution::Slider(figures) => {
                    steps = figures.steps;
                    span = Some(span_of(
                        figures.value_type,
                        figures.min,
                        figures.max,
                        figures.vertical,
                    ));
                    ("slider", figures.value_type, slider::OUT, Vec::new())
                }
                Resolution::IndicatorLight(figures) => {
                    light = Some(figures.clone());
                    (
                        "indicator_light",
                        Basic::Boolean,
                        indicator_light::IN,
                        Vec::new(),
                    )
                }
                Resolution::BarGraph(figures) => {
                    bar = Some(*figures);
                    span = Some(span_of(
                        figures.value_type,
                        figures.min,
                        figures.max,
                        figures.vertical,
                    ));
                    ("bar_graph", figures.value_type, bar_graph::IN, Vec::new())
                }
                _ => return None,
            };
            Some(Shown {
                component,
                kind,
                name: c.name.clone(),
                basic,
                out,
                positions,
                steps,
                span,
                bar,
                light,
            })
        })
        .collect();
    if shown.is_empty() {
        return None;
    }
    let world = configs
        .iter()
        .find_map(|config| config.attachment.as_ref())?
        .world()
        .clone();
    Some(Scene { world, shown })
}

/// Makes room in tcs-sim's window for the pane, at the left of its device
/// panels, as wide as what it shows needs. Before the window is measured
/// itself, so that its chrome counts the pane.
///
/// # Arguments
///
/// * `ui`    - tcs-sim's window.
/// * `scene` - The world's controls and displays.
pub fn make_room(ui: &MainWindow, scene: &Scene) {
    make_room_for(ui, |pane| views(scene, pane, Instant::now()));
}

/// Makes room in tcs-sim's window for the pane as it shows some views: as
/// wide as its widest line, each measured in a [`ControlRowProbe`] that is
/// never shown, with the pane's padding, and 160 pixels at least.
///
/// # Arguments
///
/// * `ui`    - tcs-sim's window.
/// * `views` - Makes the views, given the probe's pane, which says how
///             long a scale is.
pub(crate) fn make_room_for(
    ui: &MainWindow,
    views: impl FnOnce(&ControlsScene<'_>) -> Vec<ControlView>,
) {
    ui.set_controls_width(widest(views));
}

/// How wide the pane must be to show some views: as wide as its widest
/// line, with the pane's padding, and 160 pixels at least, room for a
/// scale.
///
/// # Arguments
///
/// * `views` - Makes the views, given a probe's pane, which says how long a
///             scale is.
///
/// # Returns
///
/// The width, in logical pixels.
pub(crate) fn widest(
    views: impl FnOnce(&ControlsScene<'_>) -> Vec<ControlView>,
) -> f32 {
    // The least the pane is, and its padding each side: the `padding` of
    // its column in ui/controls.slint.
    const LEAST: f32 = 160.0;
    const PADDING: f32 = 4.0;
    let Ok(probe) = ControlRowProbe::new() else {
        return LEAST;
    };
    views(&probe.global::<ControlsScene>())
        .into_iter()
        .map(|view| {
            // The longest by its characters, which is near enough the
            // widest: a name of a few characters more is wider.
            let longest = slint::Model::iter(&view.positions)
                .max_by_key(|p| p.chars().count())
                .unwrap_or_default();
            probe.set_longest_position(longest);
            probe.set_view(view);
            probe.get_row_width() + 2.0 * PADDING
        })
        .fold(LEAST, f32::max)
}

/// What the pane shows of each control and display as it starts: each
/// with its names, its positions' names and its scale's labels made into
/// the models the pane keeps for it, and where it is now.
///
/// # Arguments
///
/// * `scene` - The world's controls and displays.
/// * `pane`  - The pane, which says how long a scale is each way.
/// * `now`   - The moment.
///
/// # Returns
///
/// One view for each, in the scene's order.
fn views(
    scene: &Scene,
    pane: &ControlsScene<'_>,
    now: Instant,
) -> Vec<ControlView> {
    scene
        .shown
        .iter()
        .map(|shown| {
            let mut out = String::new();
            let (position, fraction) = now_of(scene, shown, now, &mut out);
            // Its least and most, and a slider's step, for a screen reader.
            let (least, most) =
                shown.span.map_or((0.0, 0.0), |span| (span.low, span.high));
            let step = if shown.steps == 0 {
                0.0
            } else {
                (most - least) / f64::from(shown.steps)
            };
            ControlView {
                kind: SharedString::from(shown.kind),
                name: SharedString::from(shown.name.as_str()),
                position,
                positions: ModelRc::new(VecModel::from(
                    shown.positions.clone(),
                )),
                out: out.into(),
                value_type: SharedString::from(shown.basic.name()),
                fraction,
                marks: ModelRc::new(VecModel::from(marks_of(shown, pane))),
                vertical: shown.span.is_some_and(|span| span.vertical),
                light: shown
                    .light
                    .as_ref()
                    .map(|light| LightLook {
                        on_colour: light.on_colour.into(),
                        on_label: light.on_label.as_str().into(),
                        off_label: light.off_label.as_str().into(),
                        show_labels: light.show_labels,
                    })
                    .unwrap_or_default(),
                least: least as f32,
                most: most as f32,
                step: step as f32,
            }
        })
        .collect()
}

/// A slider's or a bar graph's scale's labels, in the room the pane gives
/// it.
///
/// # Arguments
///
/// * `shown` - The slider or bar graph; any other has none.
/// * `pane`  - The pane, which says how long a scale is each way.
///
/// # Returns
///
/// The labels, from the least end to the most.
fn marks_of(shown: &Shown, pane: &ControlsScene<'_>) -> Vec<ScaleMark> {
    let Some(span) = shown.span else {
        return Vec::new();
    };
    let length = if span.vertical {
        pane.get_track_height()
    } else {
        pane.get_track_length()
    };
    scale::marks(&Span {
        length,
        margin: pane.get_track_margin(),
        breadth: pane.get_label_breadth(),
        type_size: pane.get_type_size(),
        ..span
    })
    .into_iter()
    .map(|mark| ScaleMark {
        text: mark.text.into(),
        at: mark.at,
    })
    .collect()
}

/// Where a control is now, and what it gives.
///
/// # Arguments
///
/// * `scene` - The world's controls and displays.
/// * `shown` - One of them.
/// * `now`   - The moment.
/// * `out`   - Emptied, then given its value, as its type writes it: a
///             buffer the caller keeps, so that asking allocates nothing
///             once it has grown to the longest value.
///
/// # Returns
///
/// Its position, as the pane counts it, and a slider's place along its
/// track, from 0 to 1, or how full a bar graph is (0 for any other). A
/// slider's position may be past what the pane counts, and the pane reads
/// it from its place instead.
fn now_of(
    scene: &Scene,
    shown: &Shown,
    now: Instant,
    out: &mut String,
) -> (i32, f32) {
    let values = scene.world.glance_component(shown.component, now);
    out.clear();
    typed::write_text(shown.basic, values[shown.out], out);
    let position = scene.world.position(shown.component);
    let fraction = if let Some(bar) = shown.bar {
        bar.filled(values[shown.out]) as f32
    } else if shown.steps == 0 {
        0.0
    } else {
        (position as f64 / f64::from(shown.steps)) as f32
    };
    (i32::try_from(position).unwrap_or(i32::MAX), fraction)
}

/// Shows the controls and displays in tcs-sim's window, kept up to the
/// world, each control moving the world's as it is worked.
///
/// # Arguments
///
/// * `ui`    - tcs-sim's window, given room for the pane by [`make_room`].
/// * `scene` - The world's controls and displays.
///
/// # Returns
///
/// The timer that keeps the pane up to the world, to be kept while tcs-sim
/// runs.
pub fn attach(ui: &MainWindow, scene: Scene) -> slint::Timer {
    let scene = Rc::new(scene);
    let pane = ui.global::<ControlsScene>();
    let model = Rc::new(VecModel::from(views(&scene, &pane, Instant::now())));
    pane.set_controls(ModelRc::from(model.clone()));
    {
        let scene = Rc::clone(&scene);
        let model = Rc::clone(&model);
        let mut out = String::new();
        pane.on_moved(move |index, position| {
            let (Ok(index), Ok(position)) =
                (usize::try_from(index), usize::try_from(position))
            else {
                return;
            };
            let Some(shown) = scene.shown.get(index) else {
                return;
            };
            let now = Instant::now();
            scene.world.by_hand(shown.component, position, now);
            refresh(&model, &scene, now, &mut out);
        });
    }
    {
        let scene = Rc::clone(&scene);
        let model = Rc::clone(&model);
        let mut out = String::new();
        pane.on_slid(move |index, along| {
            let Some(shown) = usize::try_from(index)
                .ok()
                .and_then(|index| scene.shown.get(index))
            else {
                return;
            };
            // The step nearest where it was put.
            let along = f64::from(along).clamp(0.0, 1.0);
            let step = (along * f64::from(shown.steps)).round() as usize;
            let now = Instant::now();
            scene.world.by_hand(shown.component, step, now);
            refresh(&model, &scene, now, &mut out);
        });
    }
    {
        let scene = Rc::clone(&scene);
        let model = Rc::clone(&model);
        let mut out = String::new();
        pane.on_stepped(move |index, by| {
            let Some(shown) = usize::try_from(index)
                .ok()
                .and_then(|index| scene.shown.get(index))
            else {
                return;
            };
            // From where it is, held to its track.
            let at = scene.world.position(shown.component) as i64;
            let step = (at + i64::from(by)).clamp(0, i64::from(shown.steps));
            let now = Instant::now();
            scene.world.by_hand(shown.component, step as usize, now);
            refresh(&model, &scene, now, &mut out);
        });
    }
    let timer = slint::Timer::default();
    let mut out = String::new();
    timer.start(slint::TimerMode::Repeated, REFRESH, move || {
        refresh(&model, &scene, Instant::now(), &mut out);
    });
    timer
}

/// Brings the pane's rows up to the world, changing only those that
/// changed, so that a row a person is working is not made again under the
/// pointer, and nothing is allocated for a row that has not.
///
/// # Arguments
///
/// * `model` - The pane's rows.
/// * `scene` - The world's controls and displays.
/// * `now`   - The moment.
/// * `out`   - A buffer for each value as its type writes it, kept by the
///             caller from one refresh to the next.
fn refresh(
    model: &VecModel<ControlView>,
    scene: &Scene,
    now: Instant,
    out: &mut String,
) {
    use slint::Model;
    for (row, shown) in scene.shown.iter().enumerate() {
        let Some(mut view) = model.row_data(row) else {
            continue;
        };
        let (position, fraction) = now_of(scene, shown, now, out);
        if view.position != position
            || view.fraction != fraction
            || view.out.as_str() != out.as_str()
        {
            view.position = position;
            view.fraction = fraction;
            // A value that changed is made into the pane's own string,
            // which allocates: the pane's model holds its text that way,
            // and a display's value changes only as the vehicle drives it.
            if view.out.as_str() != out.as_str() {
                view.out = SharedString::from(out.as_str());
            }
            model.set_row_data(row, view);
        }
    }
}

/// Checks of the pane that need a window, reached from the one test in
/// `lib.rs` that starts the testing backend: its windows belong to the
/// thread that made them, so every check that needs one runs from there.
#[cfg(test)]
pub(crate) mod window_checks {
    use crate::{ControlView, ControlsScene, MainWindow, ScaleMark};
    use i_slint_backend_testing::ElementHandle;
    use slint::platform::{Key, PointerEventButton, WindowEvent};
    use slint::{ComponentHandle, LogicalPosition, Model, SharedString};
    use slint::{ModelRc, VecModel};
    use std::rc::Rc;

    /// A selector switch is turned by a click on a name, a click on its
    /// knob, the wheel over its knob and the arrow keys, each as its doc in
    /// `ui/controls.slint` says: a click on the knob goes on round from the
    /// last position to the first, and the wheel and the keys stop at
    /// either end.
    pub(crate) fn a_selector_turns_as_its_knob_is_worked() {
        let names = ["a", "b", "c", "d"];
        let ui = MainWindow::new().unwrap();
        super::make_room_for(&ui, |_| Vec::new());
        let positions: Vec<SharedString> =
            names.iter().map(|n| (*n).into()).collect();
        let model = Rc::new(VecModel::from(vec![ControlView {
            kind: "selector_switch".into(),
            name: "pick".into(),
            position: 1,
            positions: ModelRc::new(VecModel::from(positions)),
            out: SharedString::new(),
            value_type: "u8".into(),
            ..Default::default()
        }]));
        let pane = ui.global::<ControlsScene>();
        pane.set_controls(ModelRc::from(model.clone()));
        // Moved as the world would move it, so the next step starts from
        // where the last one left it.
        {
            let model = Rc::clone(&model);
            pane.on_moved(move |row, position| {
                let row = usize::try_from(row).unwrap();
                let mut view = model.row_data(row).unwrap();
                view.position = position;
                model.set_row_data(row, view);
            });
        }
        ui.show().unwrap();

        let middle = |name: &str| {
            let found = ElementHandle::find_by_element_type_name(&ui, "Text")
                .find(|e| e.accessible_label().as_deref() == Some(name))
                .unwrap_or_else(|| panic!("no position named {name}"));
            let (at, size) = (found.absolute_position(), found.size());
            LogicalPosition::new(
                at.x + size.width / 2.0,
                at.y + size.height / 2.0,
            )
        };
        // The knob's middle: half way down the names, and as far left of
        // them as the markup puts it (names-x less mid-x).
        let first = ElementHandle::find_by_element_type_name(&ui, "Text")
            .find(|e| e.accessible_label().as_deref() == Some("a"))
            .unwrap();
        let knob = LogicalPosition::new(
            first.absolute_position().x - 28.0,
            (middle("a").y + middle("d").y) / 2.0,
        );
        let window = ui.window();
        let click = |at: LogicalPosition| {
            let button = PointerEventButton::Left;
            window.dispatch_event(WindowEvent::PointerMoved { position: at });
            window.dispatch_event(WindowEvent::PointerPressed {
                position: at,
                button,
            });
            window.dispatch_event(WindowEvent::PointerReleased {
                position: at,
                button,
            });
        };
        let wheel = |delta_y: f32| {
            window.dispatch_event(WindowEvent::PointerScrolled {
                position: knob,
                delta_x: 0.0,
                delta_y,
            });
        };
        let key = |key: Key| {
            let text: SharedString = key.into();
            window
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            window.dispatch_event(WindowEvent::KeyReleased { text });
        };
        let at = || model.row_data(0).unwrap().position;

        click(knob);
        assert_eq!(at(), 2, "a click on the knob turns it clockwise");
        wheel(-10.0);
        assert_eq!(at(), 3, "the wheel down turns it clockwise");
        wheel(-10.0);
        assert_eq!(at(), 3, "the wheel stops at the last position");
        key(Key::UpArrow);
        assert_eq!(at(), 2, "the up arrow turns it counter-clockwise");
        key(Key::DownArrow);
        key(Key::DownArrow);
        assert_eq!(at(), 3, "the down arrow stops at the last position");
        click(knob);
        assert_eq!(at(), 0, "a click on the knob goes round to the first");
        wheel(10.0);
        assert_eq!(at(), 0, "the wheel stops at the first position");
        click(middle("c"));
        assert_eq!(at(), 2, "a click on a name turns it there");
        key(Key::UpArrow);
        assert_eq!(at(), 1, "a click on a name gives it the arrow keys");
    }

    /// A slider is dragged and clicked to a place along its track, and
    /// stepped by the wheel and the arrow keys, each as its doc in
    /// `ui/controls.slint` says: the wheel up and the right and up arrows
    /// for more, and a click gives it the keys.
    pub(crate) fn a_slider_moves_as_its_knob_is_worked() {
        use std::sync::Mutex;

        let ui = MainWindow::new().unwrap();
        super::make_room_for(&ui, |_| Vec::new());
        let model = Rc::new(VecModel::from(vec![ControlView {
            kind: "slider".into(),
            name: "slide".into(),
            // Not a value the scale engraves, which the test finds the
            // track's ends by.
            out: "5".into(),
            value_type: "u8".into(),
            marks: ModelRc::new(VecModel::from(vec![
                ScaleMark {
                    text: "0".into(),
                    at: 0.0,
                },
                ScaleMark {
                    text: "9".into(),
                    at: 1.0,
                },
            ])),
            ..Default::default()
        }]));
        let pane = ui.global::<ControlsScene>();
        pane.set_controls(ModelRc::from(model.clone()));
        // What the pane asked for, in order: a place along the track, or a
        // step. A Mutex, not a RefCell, though only this thread touches it.
        let asked: Rc<Mutex<Vec<String>>> = Rc::default();
        {
            let asked = Rc::clone(&asked);
            pane.on_slid(move |_, along| {
                asked.lock().unwrap().push(format!("slid {along:.2}"));
            });
        }
        {
            let asked = Rc::clone(&asked);
            pane.on_stepped(move |_, by| {
                asked.lock().unwrap().push(format!("stepped {by}"));
            });
        }
        ui.show().unwrap();

        // The track's ends, from the labels engraved at them, each centred
        // under its end, and its middle, which is 9 px above their tops.
        let engraved = |text: &str| {
            ElementHandle::find_by_element_type_name(&ui, "Text")
                .find(|e| e.accessible_label().as_deref() == Some(text))
                .unwrap_or_else(|| panic!("nothing engraved {text}"))
        };
        let centre = |text: &str| {
            let found = engraved(text);
            found.absolute_position().x + found.size().width / 2.0
        };
        let y = engraved("0").absolute_position().y - 9.0;
        let (left, right) = (centre("0"), centre("9"));
        let window = ui.window();
        let button = PointerEventButton::Left;
        let at = |x: f32| LogicalPosition::new(x, y);
        window.dispatch_event(WindowEvent::PointerMoved {
            position: at(right),
        });
        window.dispatch_event(WindowEvent::PointerPressed {
            position: at(right),
            button,
        });
        window.dispatch_event(WindowEvent::PointerMoved {
            position: at((left + right) / 2.0),
        });
        window.dispatch_event(WindowEvent::PointerMoved {
            position: at(left - 20.0),
        });
        window.dispatch_event(WindowEvent::PointerReleased {
            position: at(left - 20.0),
            button,
        });
        for delta_y in [10.0, -10.0] {
            window.dispatch_event(WindowEvent::PointerScrolled {
                position: at(left),
                delta_x: 0.0,
                delta_y,
            });
        }
        for key in [
            Key::RightArrow,
            Key::UpArrow,
            Key::LeftArrow,
            Key::DownArrow,
        ] {
            let text: SharedString = key.into();
            window
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            window.dispatch_event(WindowEvent::KeyReleased { text });
        }
        assert_eq!(
            *asked.lock().unwrap(),
            [
                "slid 1.00",
                "slid 0.50",
                "slid 0.00",
                "stepped 1",
                "stepped -1",
                "stepped 1",
                "stepped 1",
                "stepped -1",
                "stepped -1",
            ]
        );
    }

    /// The pane is 160 pixels wide where everything in it fits in that,
    /// and wider where a name with a light beside it on its line needs
    /// more, so that nothing is cut off.
    pub(crate) fn the_pane_is_as_wide_as_its_widest_line() {
        let ui = MainWindow::new().unwrap();
        let toggle = ControlView {
            kind: "toggle_switch".into(),
            name: "pump".into(),
            ..Default::default()
        };
        super::make_room_for(&ui, |_| vec![toggle.clone()]);
        assert_eq!(ui.get_controls_width(), 160.0);
        let light = ControlView {
            kind: "indicator_light".into(),
            name: "low_pressure_in_the_tank".into(),
            out: "true".into(),
            light: crate::LightLook {
                on_colour: "yellow".into(),
                on_label: "LOW PRESSURE".into(),
                off_label: "NORMAL".into(),
                show_labels: true,
            },
            ..Default::default()
        };
        super::make_room_for(&ui, |_| vec![toggle, light]);
        assert!(
            ui.get_controls_width() > 250.0,
            "the pane is {} wide",
            ui.get_controls_width()
        );
    }

    /// Every control and display tells a screen reader its role, its name
    /// and where it stands, and its actions work it, as the header of
    /// `ui/controls.slint` says; Tab reaches each control in turn, and
    /// Space and Enter throw a toggle switch.
    pub(crate) fn every_control_is_heard_and_reached_by_tab() {
        use i_slint_backend_testing::AccessibleRole;
        use std::sync::Mutex;

        let ui = MainWindow::new().unwrap();
        super::make_room_for(&ui, |_| Vec::new());
        let view = |kind: &str, name: &str, out: &str| ControlView {
            kind: kind.into(),
            name: name.into(),
            out: out.into(),
            value_type: "u8".into(),
            ..Default::default()
        };
        let names: Vec<SharedString> = vec!["low".into(), "high".into()];
        let model = Rc::new(VecModel::from(vec![
            view("toggle_switch", "pump", "false"),
            ControlView {
                positions: ModelRc::new(VecModel::from(names)),
                ..view("selector_switch", "range", "")
            },
            ControlView {
                most: 9.0,
                step: 1.0,
                fraction: 5.0 / 9.0,
                ..view("slider", "level", "5")
            },
            ControlView {
                light: crate::LightLook {
                    on_colour: "green".into(),
                    on_label: "RUNNING".into(),
                    off_label: "STOPPED".into(),
                    show_labels: true,
                },
                ..view("indicator_light", "running", "false")
            },
            ControlView {
                most: 100.0,
                fraction: 1.3,
                ..view("bar_graph", "load", "130")
            },
            view("constant", "gain", "7"),
        ]));
        let pane = ui.global::<ControlsScene>();
        pane.set_controls(ModelRc::from(model.clone()));
        // What the pane asked for, in order. A Mutex, not a RefCell,
        // though only this thread touches it.
        let asked: Rc<Mutex<Vec<String>>> = Rc::default();
        {
            let asked = Rc::clone(&asked);
            pane.on_moved(move |row, to| {
                asked.lock().unwrap().push(format!("moved {row} {to}"));
            });
        }
        {
            let asked = Rc::clone(&asked);
            pane.on_stepped(move |row, by| {
                asked.lock().unwrap().push(format!("stepped {row} {by}"));
            });
        }
        ui.show().unwrap();

        // The one element a screen reader hears by that name, other than
        // the name written over it.
        let heard = |name: &str| {
            let found: Vec<_> =
                ElementHandle::find_by_accessible_label(&ui, name)
                    .filter(|e| {
                        e.accessible_role() != Some(AccessibleRole::Text)
                            || e.accessible_value().is_some()
                    })
                    .collect();
            assert_eq!(found.len(), 1, "{name} is heard once");
            found.into_iter().next().unwrap()
        };
        let said = |name: &str| {
            let e = heard(name);
            (e.accessible_role().unwrap(), e.accessible_value())
        };

        let pump = heard("pump");
        assert_eq!(pump.accessible_role(), Some(AccessibleRole::Switch));
        assert_eq!(pump.accessible_checked(), Some(false));
        pump.invoke_accessible_default_action();
        assert_eq!(said("range"), (AccessibleRole::Slider, Some("low".into())));
        heard("range").invoke_accessible_increment_action();
        let level = heard("level");
        assert_eq!(
            (level.accessible_role(), level.accessible_value()),
            (Some(AccessibleRole::Slider), Some("5".into()))
        );
        assert_eq!(
            (
                level.accessible_value_minimum(),
                level.accessible_value_maximum(),
                level.accessible_value_step()
            ),
            (Some(0.0), Some(9.0), Some(1.0))
        );
        level.invoke_accessible_decrement_action();
        assert_eq!(
            said("running"),
            (AccessibleRole::Text, Some("STOPPED".into()))
        );
        assert_eq!(
            said("load"),
            (
                AccessibleRole::ProgressIndicator,
                Some("130, above its range".into())
            )
        );
        assert_eq!(said("gain"), (AccessibleRole::Text, Some("7".into())));

        // Tab to the toggle switch and throw it with Space, then on to the
        // selector and the slider, each worked by its arrow keys.
        let window = ui.window();
        let key = |text: SharedString| {
            window
                .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
            window.dispatch_event(WindowEvent::KeyReleased { text });
        };
        key(Key::Tab.into());
        key(" ".into());
        key(Key::Return.into());
        key(Key::Tab.into());
        key(Key::DownArrow.into());
        key(Key::Tab.into());
        key(Key::RightArrow.into());
        assert_eq!(
            *asked.lock().unwrap(),
            [
                "moved 0 1",
                "moved 1 1",
                "stepped 2 -1",
                "moved 0 1",
                "moved 0 1",
                "moved 1 1",
                "stepped 2 1",
            ]
        );
    }
}
