//! Catalog of kit components and example recipes.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Component,
    Recipe,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Component => "component",
            Self::Recipe => "recipe",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Entry {
    pub id: &'static str,
    pub module: &'static str,
    pub kind: Kind,
    pub hint: &'static str,
    pub overlay: bool,
    pub needs_desktop: bool,
    pub needs_markdown: bool,
}

pub const ENTRIES: &[Entry] = &[
    Entry {
        id: "button",
        module: "button",
        kind: Kind::Component,
        hint: "Kit Button with press handler",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "icon-button",
        module: "icon_button",
        kind: Kind::Component,
        hint: "Square IconButton with an OpenCode glyph",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "switch",
        module: "switch",
        kind: Kind::Component,
        hint: "Labeled Switch",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "checkbox",
        module: "checkbox",
        kind: Kind::Component,
        hint: "Labeled Checkbox",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "radio",
        module: "radio",
        kind: Kind::Component,
        hint: "RadioGroup with descriptions",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "text-input",
        module: "text_input",
        kind: Kind::Component,
        hint: "TextInput bound to TextEdit",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "textarea",
        module: "textarea",
        kind: Kind::Component,
        hint: "Multi-line TextArea",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "field",
        module: "field",
        kind: Kind::Component,
        hint: "Field wrapping a TextInput",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "select",
        module: "select",
        kind: Kind::Component,
        hint: "Select overlay; wrap with rune_kit::root",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "combobox",
        module: "combobox",
        kind: Kind::Component,
        hint: "Searchable Combobox overlay",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "dialog",
        module: "dialog",
        kind: Kind::Component,
        hint: "Modal Dialog overlay",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "popover",
        module: "popover",
        kind: Kind::Component,
        hint: "Popover overlay",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "menu",
        module: "menu",
        kind: Kind::Component,
        hint: "Menu overlay",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "tooltip",
        module: "tooltip",
        kind: Kind::Component,
        hint: "Tooltip overlay",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "toast",
        module: "toast",
        kind: Kind::Component,
        hint: "Toast overlay",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "hover-card",
        module: "hover_card",
        kind: Kind::Component,
        hint: "HoverCard overlay",
        overlay: true,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "card",
        module: "card",
        kind: Kind::Component,
        hint: "Card with title and action",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "badge",
        module: "badge",
        kind: Kind::Component,
        hint: "Badge label",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "accordion",
        module: "accordion",
        kind: Kind::Component,
        hint: "Accordion with two items",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "list",
        module: "list",
        kind: Kind::Component,
        hint: "Searchable List",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "segmented",
        module: "segmented",
        kind: Kind::Component,
        hint: "SegmentedControl",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "slider",
        module: "slider",
        kind: Kind::Component,
        hint: "Slider with value text",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "progress",
        module: "progress",
        kind: Kind::Component,
        hint: "Determinate Progress bar",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "spinner",
        module: "spinner",
        kind: Kind::Component,
        hint: "Spinner",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "table",
        module: "table",
        kind: Kind::Component,
        hint: "Virtualized Table",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "tree",
        module: "tree",
        kind: Kind::Component,
        hint: "File Tree",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "markdown",
        module: "markdown",
        kind: Kind::Component,
        hint: "Markdown view (enables rune-kit markdown)",
        overlay: false,
        needs_desktop: false,
        needs_markdown: true,
    },
    Entry {
        id: "todo",
        module: "todo",
        kind: Kind::Recipe,
        hint: "Keyed add / toggle / remove list",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "chat",
        module: "chat",
        kind: Kind::Recipe,
        hint: "Message list, draft input, safe-area padding",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "fetch",
        module: "fetch",
        kind: Kind::Recipe,
        hint: "JSON fetch (Latest native, spawn_local wasm)",
        overlay: false,
        needs_desktop: false,
        needs_markdown: false,
    },
    Entry {
        id: "drop-files",
        module: "drop_files",
        kind: Kind::Recipe,
        hint: "Desktop file drop zones",
        overlay: false,
        needs_desktop: true,
        needs_markdown: false,
    },
];

pub fn lookup(id: &str) -> Option<&'static Entry> {
    let id = id.trim();
    ENTRIES.iter().find(|e| e.id == id)
}

pub fn list_text() -> String {
    let mut out = String::from("Available generate targets:\n");
    for entry in ENTRIES {
        out.push_str(&format!(
            "  {:<12} {:<10} {}\n",
            entry.id,
            entry.kind.as_str(),
            entry.hint
        ));
    }
    out
}
