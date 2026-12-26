//! Kit component usage modules adapted from rune kit-gallery stories.

pub fn source(id: &str) -> Option<&'static str> {
    Some(match id {
        "button" => BUTTON,
        "icon-button" => ICON_BUTTON,
        "switch" => SWITCH,
        "checkbox" => CHECKBOX,
        "radio" => RADIO,
        "text-input" => TEXT_INPUT,
        "textarea" => TEXTAREA,
        "field" => FIELD,
        "select" => SELECT,
        "combobox" => COMBOBOX,
        "dialog" => DIALOG,
        "popover" => POPOVER,
        "menu" => MENU,
        "tooltip" => TOOLTIP,
        "toast" => TOAST,
        "hover-card" => HOVER_CARD,
        "card" => CARD,
        "badge" => BADGE,
        "accordion" => ACCORDION,
        "list" => LIST,
        "segmented" => SEGMENTED,
        "slider" => SLIDER,
        "progress" => PROGRESS,
        "spinner" => SPINNER,
        "table" => TABLE,
        "tree" => TREE,
        "markdown" => MARKDOWN,
        _ => return None,
    })
}

const BUTTON: &str = r#"//! Generated kit Button usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Button, Kit};

#[derive(Default)]
pub struct Demo {
    pub presses: u32,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = (s, get);
    let press = get_mut;
    Button::new("Save")
        .on_press(move |s: &mut S| press(s).presses += 1)
        .build(k)
        .key("generated-button")
}
"#;

const ICON_BUTTON: &str = r#"//! Generated kit IconButton usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{IconButton, Kit};
use rune_theme_opencode::icons as ic;

#[derive(Default)]
pub struct Demo {
    pub presses: u32,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = (s, get);
    let press = get_mut;
    IconButton::new(&ic::PLUS)
        .label("Add")
        .on_press(move |s: &mut S| press(s).presses += 1)
        .build(k)
        .key("generated-icon-button")
}
"#;

const SWITCH: &str = r#"//! Generated kit Switch usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Kit, Switch};

#[derive(Default)]
pub struct Demo {
    pub on: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let toggle = get_mut;
    Switch::new(get(s).on)
        .label("Enabled")
        .on_toggle(move |s: &mut S| {
            let demo = toggle(s);
            demo.on = !demo.on;
        })
        .build(k)
        .key("generated-switch")
}
"#;

const CHECKBOX: &str = r#"//! Generated kit Checkbox usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Checkbox, Kit};

#[derive(Default)]
pub struct Demo {
    pub on: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let toggle = get_mut;
    Checkbox::new(get(s).on)
        .label("Remember me")
        .on_toggle(move |s: &mut S| {
            let demo = toggle(s);
            demo.on = !demo.on;
        })
        .build(k)
        .key("generated-checkbox")
}
"#;

const RADIO: &str = r#"//! Generated kit RadioGroup usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Kit, RadioGroup, RadioItem};

#[derive(Clone)]
pub struct Demo {
    pub value: String,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            value: "daily".into(),
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let current = get(s).value.clone();
    let mut group = RadioGroup::new().label("Notification frequency");
    for (value, label, description) in [
        ("daily", "Daily", "Once per day at 9am."),
        ("weekly", "Weekly", "Every Monday morning."),
        ("never", "Never", "No notifications."),
    ] {
        let set = get_mut.clone();
        group = group.item(
            RadioItem::new(label, current == value)
                .description(description)
                .on_select(move |s: &mut S| set(s).value = value.into()),
        );
    }
    group.build(k)
}
"#;

const TEXT_INPUT: &str = r#"//! Generated kit TextInput usage. Wire `Demo` into the app `State`.

use rune::{El, TextEdit};
use rune_kit::{Kit, TextInput};

pub struct Demo {
    pub edit: TextEdit,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            edit: TextEdit::new(""),
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let edit = get_mut;
    TextInput::new(&get(s).edit)
        .placeholder("Placeholder")
        .on_edit(move |s: &mut S| &mut edit(s).edit)
        .build(k)
        .key("generated-text-input")
}
"#;

const TEXTAREA: &str = r#"//! Generated kit TextArea usage. Wire `Demo` into the app `State`.

use rune::{El, TextEdit};
use rune_kit::{Kit, TextArea};

pub struct Demo {
    pub edit: TextEdit,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            edit: TextEdit::new(""),
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let edit = get_mut;
    TextArea::new(&get(s).edit)
        .placeholder("Write a note")
        .on_edit(move |s: &mut S| &mut edit(s).edit)
        .build(k)
        .key("generated-textarea")
}
"#;

const FIELD: &str = r#"//! Generated kit Field usage. Wire `Demo` into the app `State`.

use rune::{El, TextEdit};
use rune_kit::{Field, Kit, TextInput};

pub struct Demo {
    pub edit: TextEdit,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            edit: TextEdit::new(""),
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let edit = get_mut;
    Field::new()
        .label("Label")
        .control(
            TextInput::new(&get(s).edit)
                .placeholder("Text")
                .on_edit(move |s: &mut S| &mut edit(s).edit)
                .build(k),
        )
        .build(k)
}
"#;

const SELECT: &str = r#"//! Generated kit Select usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::El;
use rune_kit::{Kit, Select};

#[derive(Default)]
pub struct Demo {
    pub open: bool,
    pub current: Option<String>,
}

const FRUITS: [&str; 5] = ["Apple", "Banana", "Cherry", "Date", "Elderberry"];

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let demo = get(s);
    let toggle = get_mut.clone();
    let close = get_mut.clone();
    let choose = get_mut;
    Select::new("generated-select", &FRUITS)
        .label("Fruit")
        .placeholder("Pick a fruit")
        .current(demo.current.as_deref())
        .open(demo.open)
        .on_toggle(move |s: &mut S| {
            let demo = toggle(s);
            demo.open = !demo.open;
        })
        .on_close(move |s: &mut S| close(s).open = false)
        .on_choose(move |s: &mut S, v: &str, _| {
            let demo = choose(s);
            demo.current = Some(v.to_owned());
            demo.open = false;
        })
        .build(k, layer)
}
"#;

const COMBOBOX: &str = r#"//! Generated kit Combobox usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::El;
use rune_kit::{Combobox, ComboboxOption, ComboboxState, Kit};

pub struct Demo {
    pub combo: ComboboxState,
    pub current: Option<String>,
    pub options: Vec<ComboboxOption>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            combo: ComboboxState::default(),
            current: None,
            options: vec![
                ComboboxOption::new("fast", "Fast"),
                ComboboxOption::new("precise", "Precise"),
                ComboboxOption::new("balanced", "Balanced"),
            ],
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let demo = get(s);
    let access = get_mut.clone();
    let choose = get_mut;
    Combobox::new(
        "generated-combobox",
        &demo.combo,
        &demo.options,
        move |s: &mut S| &mut access(s).combo,
    )
    .label("Mode")
    .placeholder("Choose a mode")
    .current(demo.current.as_deref())
    .on_choose(move |s: &mut S, id, _| choose(s).current = Some(id.to_owned()))
    .build(k, layer)
}
"#;

const DIALOG: &str = r#"//! Generated kit Dialog usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::El;
use rune_kit::{body_text, Button, Dialog, Kit};

#[derive(Default)]
pub struct Demo {
    pub open: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let close = get_mut.clone();
    let open = get_mut;
    Dialog::new("generated-dialog", "Dialog")
        .description("Description")
        .open(get(s).open)
        .on_close(move |s: &mut S| close(s).open = false)
        .child(body_text(k, "Dialog body content."))
        .build(k, layer);
    Button::new("Open dialog")
        .on_press(move |s: &mut S| open(s).open = true)
        .build(k)
        .key("generated-dialog-opener")
}
"#;

const POPOVER: &str = r#"//! Generated kit Popover usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::El;
use rune_kit::{body_text, overlay_text, Kit, Popover};

#[derive(Default)]
pub struct Demo {
    pub open: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let close = get_mut.clone();
    let toggle = get_mut;
    Popover::new("generated-popover")
        .trigger(body_text(k, "Open popover"))
        .title("Popover")
        .description("Optional description")
        .child(overlay_text(k, "Popover content"))
        .open(get(s).open)
        .on_close(move |s: &mut S| close(s).open = false)
        .build(k, layer)
        .on_press(move |s: &mut S| {
            let demo = toggle(s);
            demo.open = !demo.open;
        })
}
"#;

const MENU: &str = r#"//! Generated kit Menu usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::El;
use rune_kit::{Button, Kit, Menu, MenuItem};

#[derive(Default)]
pub struct Demo {
    pub open: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let open = get(s).open;
    let toggle = get_mut.clone();
    let close_item = get_mut.clone();
    let pick = get_mut.clone();
    let close = get_mut;
    Menu::new("generated-menu")
        .trigger(
            Button::new("Open menu")
                .expanded(open)
                .on_press(move |s: &mut S| {
                    let demo = toggle(s);
                    demo.open = !demo.open;
                })
                .build(k),
        )
        .item(MenuItem::new("New file").on_select(move |s: &mut S| pick(s).open = false))
        .item(MenuItem::new("Open file").on_select(move |s: &mut S| close_item(s).open = false))
        .separator()
        .item(MenuItem::new("Print").disabled(true))
        .open(open)
        .on_close(move |s: &mut S| close(s).open = false)
        .build(k, layer)
}
"#;

const TOOLTIP: &str = r#"//! Generated kit Tooltip usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::El;
use rune_kit::{body_text, Kit, Tooltip};

#[derive(Default)]
pub struct Demo {
    pub open: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let _ = get_mut;
    Tooltip::new("generated-tooltip")
        .trigger(body_text(k, "Hover me"))
        .open(get(s).open)
        .text(k, "Tooltip Text")
        .build(k, layer)
}
"#;

const TOAST: &str = r#"//! Generated kit Toast usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::{col, El};
use rune_kit::{Button, Kit, Toast, ToastRegion};

#[derive(Default)]
pub struct Demo {
    pub open: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let show = get_mut.clone();
    let close = get_mut;
    if get(s).open {
        let toast = Toast::new("generated-toast", "Download started...")
            .description("23% · 2 min left")
            .closable()
            .action(k, "Cancel", false, move |s: &mut S, _| close(s).open = false)
            .build(k);
        layer.push(ToastRegion::new().toast(toast).build(k));
    }
    col().child(
        Button::new("Show toast")
            .on_press(move |s: &mut S| show(s).open = true)
            .build(k)
            .key("generated-toast-opener"),
    )
}
"#;

const HOVER_CARD: &str = r#"//! Generated kit HoverCard usage. Push overlays into `layer` and wrap with `rune_kit::root`.

use rune::{col, text, El, TextStyle};
use rune_kit::{body_text, HoverCard, Kit};

#[derive(Default)]
pub struct Demo {
    pub open: bool,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
    layer: &mut Vec<El>,
) -> El {
    let _ = get_mut;
    HoverCard::new("generated-hover-card")
        .trigger(body_text(k, "Hover me"))
        .child(
            col()
                .gap(6.0)
                .child(text("Preview").font(TextStyle::new(13.0, 600.0).lh(24.0)).color(k.c.std_text))
                .child(
                    text("Short supporting text.")
                        .font(TextStyle::new(12.0, 440.0).lh(24.0))
                        .color(k.c.text_weak),
                ),
        )
        .open(get(s).open)
        .build(k, layer)
}
"#;

const CARD: &str = r#"//! Generated kit Card usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Button, Card, Kit};

#[derive(Default)]
pub struct Demo;

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = (s, get, get_mut);
    Card::new()
        .title("Card title", None)
        .description("Small supporting text.")
        .action(Button::new("Action").build(k))
        .build(k)
}
"#;

const BADGE: &str = r#"//! Generated kit Badge usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Badge, Kit};

#[derive(Default)]
pub struct Demo;

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = (s, get, get_mut);
    Badge::new("New").build(k)
}
"#;

const ACCORDION: &str = r#"//! Generated kit Accordion usage. Wire `Demo` into the app `State`.

use rune::{col, row, text, El, TextStyle};
use rune_kit::{Accordion, AccordionItem, Kit};

#[derive(Default)]
pub struct Demo {
    pub open: Option<&'static str>,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let open = get(s).open;
    let first = get_mut.clone();
    let second = get_mut;
    col().w(420.0).gap(8.0).child(
        Accordion::new()
            .item(
                AccordionItem::new("First")
                    .expanded(open == Some("first"))
                    .child(accordion_content(k, "Accordion content."))
                    .on_toggle(move |s: &mut S| {
                        let demo = first(s);
                        demo.open = if demo.open == Some("first") {
                            None
                        } else {
                            Some("first")
                        };
                    }),
            )
            .item(
                AccordionItem::new("Second")
                    .expanded(open == Some("second"))
                    .child(accordion_content(k, "More content."))
                    .on_toggle(move |s: &mut S| {
                        let demo = second(s);
                        demo.open = if demo.open == Some("second") {
                            None
                        } else {
                            Some("second")
                        };
                    }),
            )
            .build(k),
    )
}

fn accordion_content(k: &Kit, body: &str) -> El {
    row().py(8.0).child(
        text(body)
            .font(TextStyle::new(13.0, 440.0).lh(24.0))
            .color(k.c.text_weak),
    )
}
"#;

const LIST: &str = r#"//! Generated kit List usage. Wire `Demo` into the app `State`.

use rune::{El, TextEdit};
use rune_kit::{Kit, List, ListItem};

pub struct Demo {
    pub search: TextEdit,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            search: TextEdit::new(""),
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let edit = get_mut;
    List::new()
        .search(&get(s).search, "")
        .on_search_edit(move |s: &mut S| &mut edit(s).search)
        .item(ListItem::new("One"))
        .item(ListItem::new("Two"))
        .item(ListItem::new("Three"))
        .build(k)
}
"#;

const SEGMENTED: &str = r#"//! Generated kit SegmentedControl usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Kit, SegmentedControl};

#[derive(Default)]
pub struct Demo {
    pub selected: usize,
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let pick = get_mut;
    SegmentedControl::new(&["Day", "Week", "Month"], Some(get(s).selected))
        .on_pick(move |s: &mut S, i: usize, _| pick(s).selected = i)
        .build(k)
}
"#;

const SLIDER: &str = r#"//! Generated kit Slider usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Kit, Slider};

pub struct Demo {
    pub value: f32,
}

impl Default for Demo {
    fn default() -> Self {
        Self { value: 50.0 }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let value = get(s).value;
    let change = get_mut;
    Slider::new("generated-slider", value)
        .range(0.0..=100.0)
        .label("Volume")
        .value_text(format!("{value:.0}%"))
        .on_change(move |s: &mut S, v, _| change(s).value = v)
        .build(k)
}
"#;

const PROGRESS: &str = r#"//! Generated kit Progress usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Kit, Progress};

pub struct Demo {
    pub value: f32,
}

impl Default for Demo {
    fn default() -> Self {
        Self { value: 0.6 }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = get_mut;
    Progress::new(Some(get(s).value))
        .label("Progress")
        .show_value()
        .build(k)
}
"#;

const SPINNER: &str = r#"//! Generated kit Spinner usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{Kit, Spinner};

#[derive(Default)]
pub struct Demo;

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = (s, get, get_mut);
    Spinner::new().build(k)
}
"#;

const TABLE: &str = r#"//! Generated kit Table usage. Wire `Demo` into the app `State`.

use std::borrow::Cow;

use rune::{Align, El};
use rune_kit::{Cell, Kit, Table, TableColumn, TableState};

pub struct Demo {
    pub table: TableState,
    pub rows: Vec<(String, String)>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            table: TableState::new(),
            rows: vec![
                ("alpha".into(), "Alpha".into()),
                ("bravo".into(), "Bravo".into()),
                ("charlie".into(), "Charlie".into()),
            ],
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = s;
    let get_table = get.clone();
    let get_table_mut = get_mut.clone();
    let len = get.clone();
    let row_id = get.clone();
    let cell = get;
    Table::new(
        move |s: &S| &get_table(s).table,
        move |s: &mut S| &mut get_table_mut(s).table,
        move |s: &S| len(s).rows.len(),
        move |s: &S, i| Cow::Owned(row_id(s).rows[i].0.clone()),
    )
    .name("Generated table")
    .column(TableColumn::new("id", "Id").width(96.0))
    .column(TableColumn::new("name", "Name").flex(1.0).min(120.0))
    .cell(move |s: &S, i, col| match col {
        "id" => Cell::text(&cell(s).rows[i].0).mono().muted(),
        _ => Cell::text(&cell(s).rows[i].1),
    })
    .build(s, k)
    .h(240.0)
}
"#;

const TREE: &str = r#"//! Generated kit Tree usage. Wire `Demo` into the app `State`.

use rune::El;
use rune_kit::{FileNode, FileTree, Kit, Tree, TreeItem, TreeModel};

pub struct Demo {
    pub files: TreeModel<FileNode<()>>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            files: FileTree::new().build_paths([
                ("src/lib.rs", false),
                ("src/view.rs", false),
                ("README.md", false),
            ]),
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let get_files = get;
    let get_files_mut = get_mut;
    Tree::new(
        move |s: &S| &get_files(s).files,
        move |s: &mut S| &mut get_files_mut(s).files,
        FileNode::label,
    )
    .row(|n, r| TreeItem::file(n, r))
    .name("Files")
    .scroll_bar(true)
    .build(s, k)
    .h(240.0)
}
"#;

const MARKDOWN: &str = r##"//! Generated kit Markdown usage. Requires the `markdown` feature on `rune-kit`.

use rune::{col, El};
use rune_kit::{Kit, Markdown};

#[derive(Default)]
pub struct Demo;

const SOURCE: &str = "# Generated markdown\n\nParagraphs take **strong**, *emphasis*, and `inline code`.\n";

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &Demo + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut Demo + Clone + 'static,
    k: &Kit,
) -> El {
    let _ = (s, get, get_mut);
    col()
        .w(560.0)
        .child(Markdown::new(SOURCE).build(k))
}
"##;
