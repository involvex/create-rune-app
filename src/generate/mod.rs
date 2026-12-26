//! In-repo kit component and recipe generator.

mod catalog;
mod kit;
mod recipes;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};

use crate::args::GenerateArgs;
use catalog::{Entry, Kind};

/// Run `create-rune-app generate`.
pub fn run(args: GenerateArgs) -> Result<()> {
    if args.list {
        print!("{}", catalog::list_text());
        return Ok(());
    }
    let Some(name) = args.name.as_deref() else {
        bail!("missing generate name; pass a catalog id or --list");
    };
    let entry = catalog::lookup(name)
        .ok_or_else(|| anyhow::anyhow!("unknown generate target '{name}'; run generate --list"))?;

    let cwd = std::env::current_dir().context("cannot read current directory")?;
    let project = Project::detect(&cwd, args.path.as_deref())?;
    project.require_kit()?;
    if entry.needs_desktop && !project.has_desktop {
        bail!(
            "'{}' needs a desktop package; this project has no desktop layout",
            entry.id
        );
    }

    let dest = project.ui_dir.join(format!("{}.rs", entry.module));
    if dest.exists() && !args.force {
        bail!(
            "{} already exists (pass --force to overwrite)",
            dest.display()
        );
    }

    let source = match entry.kind {
        Kind::Component => kit::source(entry.id),
        Kind::Recipe => recipes::source(entry.id),
    }
    .ok_or_else(|| anyhow::anyhow!("missing template for '{}'", entry.id))?;

    fs::create_dir_all(&project.ui_dir)
        .with_context(|| format!("create {}", project.ui_dir.display()))?;
    fs::write(&dest, source).with_context(|| format!("write {}", dest.display()))?;
    ensure_ui_mod(&project, entry.module)?;
    ensure_lib_mod_ui(&project.lib_rs)?;

    if entry.needs_markdown {
        enable_markdown_feature(&project.app_cargo)?;
    }
    if entry.id == "fetch" {
        add_rune_json(&project)?;
        if project.has_web {
            add_wasm_fetch_deps(&project.app_cargo)?;
        }
    }

    println!("Wrote {}", dest.display());
    print!("{}", wiring_snippet(entry));
    Ok(())
}

struct Project {
    ui_dir: PathBuf,
    lib_rs: PathBuf,
    app_cargo: PathBuf,
    root_cargo: PathBuf,
    has_desktop: bool,
    has_web: bool,
}

impl Project {
    fn detect(cwd: &Path, path: Option<&Path>) -> Result<Self> {
        let root = if let Some(path) = path {
            let root = if path.is_absolute() {
                path.to_path_buf()
            } else {
                cwd.join(path)
            };
            if !root.join("rune.toml").is_file() {
                bail!(
                    "{} is not a Rune app root (missing rune.toml)",
                    root.display()
                );
            }
            root
        } else {
            find_root(cwd)?
        };

        let desktop_app = root.join("crates/app");
        let (app_src, app_cargo, has_desktop) = if desktop_app.join("Cargo.toml").is_file() {
            (
                desktop_app.join("src"),
                desktop_app.join("Cargo.toml"),
                true,
            )
        } else if root.join("src").is_dir() {
            let rune_toml = fs::read_to_string(root.join("rune.toml")).unwrap_or_default();
            let desktop_bin = rune_toml.contains("bin = \"desktop\"");
            (root.join("src"), root.join("Cargo.toml"), desktop_bin)
        } else {
            bail!(
                "could not find app sources under {} (expected crates/app/src or src)",
                root.display()
            );
        };

        if !app_src.join("lib.rs").is_file() {
            bail!("missing {}", app_src.join("lib.rs").display());
        }

        let root_cargo_text = fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
        let app_cargo_text = fs::read_to_string(&app_cargo).unwrap_or_default();
        let has_web =
            app_cargo_text.contains("wasm-bindgen") || root_cargo_text.contains("wasm-bindgen");

        Ok(Self {
            ui_dir: app_src.join("ui"),
            lib_rs: app_src.join("lib.rs"),
            root_cargo: root.join("Cargo.toml"),
            app_cargo,
            has_desktop,
            has_web,
        })
    }

    fn require_kit(&self) -> Result<()> {
        let app = fs::read_to_string(&self.app_cargo)
            .with_context(|| format!("read {}", self.app_cargo.display()))?;
        let root = fs::read_to_string(&self.root_cargo).unwrap_or_default();
        if app.contains("anomaly-rune-ui") || root.contains("anomaly-rune-ui") {
            bail!("generate writes rune-kit usage modules; this app depends on anomaly-rune-ui");
        }
        if !depends_on(&app, "rune-kit") && !depends_on(&root, "rune-kit") {
            bail!(
                "generate needs rune-kit on the app crate ({})",
                self.app_cargo.display()
            );
        }
        Ok(())
    }
}

fn find_root(start: &Path) -> Result<PathBuf> {
    for dir in start.ancestors() {
        if dir.join("rune.toml").is_file() {
            return Ok(dir.to_path_buf());
        }
    }
    bail!(
        "no rune.toml found from {}; run generate inside a Rune app or pass --path",
        start.display()
    )
}

fn depends_on(manifest: &str, crate_name: &str) -> bool {
    manifest.lines().any(|line| {
        let trimmed = line.trim();
        trimmed.starts_with(&format!("{crate_name} "))
            || trimmed.starts_with(&format!("{crate_name}="))
    })
}

fn ensure_ui_mod(project: &Project, module: &str) -> Result<()> {
    let path = project.ui_dir.join("mod.rs");
    let mut modules = Vec::new();
    if path.is_file() {
        let existing =
            fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
        for line in existing.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("pub mod ") {
                let name = rest.trim_end_matches(';').trim();
                if !name.is_empty() && !modules.iter().any(|m| m == name) {
                    modules.push(name.to_string());
                }
            }
        }
    }
    if !modules.iter().any(|m| m == module) {
        modules.push(module.to_string());
    }
    modules.sort();
    let mut out = String::from("//! Generated UI modules.\n\n");
    for name in modules {
        out.push_str(&format!("pub mod {name};\n"));
    }
    fs::write(&path, out).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

fn ensure_lib_mod_ui(lib_rs: &Path) -> Result<()> {
    let text = fs::read_to_string(lib_rs).with_context(|| format!("read {}", lib_rs.display()))?;
    if text.lines().any(|line| {
        let trimmed = line.trim();
        trimmed == "mod ui;" || trimmed == "pub mod ui;"
    }) {
        return Ok(());
    }
    let updated = if let Some(idx) = text.find("mod view;") {
        let insert_at = idx + "mod view;".len();
        let mut out = String::new();
        out.push_str(&text[..insert_at]);
        out.push_str("\nmod ui;");
        out.push_str(&text[insert_at..]);
        out
    } else {
        let mut out = text;
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("\nmod ui;\n");
        out
    };
    fs::write(lib_rs, updated).with_context(|| format!("write {}", lib_rs.display()))?;
    Ok(())
}

fn enable_markdown_feature(app_cargo: &Path) -> Result<()> {
    let text =
        fs::read_to_string(app_cargo).with_context(|| format!("read {}", app_cargo.display()))?;
    let mut changed = false;
    let mut out = String::new();
    for line in text.lines() {
        if is_dep_line(line, "rune-kit") {
            out.push_str(&with_markdown_feature(line));
            out.push('\n');
            changed = true;
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !changed {
        bail!(
            "could not find a rune-kit dependency in {}",
            app_cargo.display()
        );
    }
    fs::write(app_cargo, out).with_context(|| format!("write {}", app_cargo.display()))?;
    Ok(())
}

fn with_markdown_feature(line: &str) -> String {
    if line.contains("markdown") {
        return line.to_string();
    }
    let trimmed = line.trim_end();
    if trimmed.contains("features") {
        if let Some(idx) = trimmed.find("features") {
            if let Some(bracket) = trimmed[idx..].find('[') {
                let insert_at = idx + bracket + 1;
                let mut out = String::new();
                out.push_str(&trimmed[..insert_at]);
                out.push_str("\"markdown\", ");
                out.push_str(&trimmed[insert_at..]);
                return out;
            }
        }
    }
    if trimmed.contains('{') {
        if let Some(end) = trimmed.rfind('}') {
            let mut out = String::new();
            out.push_str(trimmed[..end].trim_end());
            if !trimmed[..end].trim_end().ends_with(',')
                && !trimmed[..end].trim_end().ends_with('{')
            {
                out.push(',');
            }
            out.push_str(" features = [\"markdown\"] }");
            if trimmed.ends_with(',') {
                out.push(',');
            }
            return out;
        }
    }
    format!("{trimmed}, features = [\"markdown\"]")
}

fn add_rune_json(project: &Project) -> Result<()> {
    add_workspace_rune_json(&project.root_cargo)?;
    add_app_dep(
        &project.app_cargo,
        "rune-json",
        "rune-json = { workspace = true }",
    )?;
    Ok(())
}

fn add_workspace_rune_json(root_cargo: &Path) -> Result<()> {
    let text =
        fs::read_to_string(root_cargo).with_context(|| format!("read {}", root_cargo.display()))?;
    if depends_on_anywhere(&text, "rune-json") {
        return Ok(());
    }
    let spec = rune_json_spec(&text)?;
    let mut out = String::new();
    let mut inserted = false;
    let mut in_workspace_deps = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') {
            if in_workspace_deps && !inserted {
                out.push_str(&format!("rune-json = {spec}\n"));
                inserted = true;
            }
            in_workspace_deps = trimmed == "[workspace.dependencies]";
        }
        out.push_str(line);
        out.push('\n');
        if in_workspace_deps && is_dep_line(line, "rune") && !inserted {
            out.push_str(&format!("rune-json = {spec}\n"));
            inserted = true;
        }
    }
    if in_workspace_deps && !inserted {
        out.push_str(&format!("rune-json = {spec}\n"));
        inserted = true;
    }
    if !inserted {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("\n[workspace.dependencies]\n");
        out.push_str(&format!("rune-json = {spec}\n"));
    }
    fs::write(root_cargo, out).with_context(|| format!("write {}", root_cargo.display()))?;
    Ok(())
}

fn rune_json_spec(manifest: &str) -> Result<String> {
    let value: toml::Value = toml::from_str(manifest).context("parse Cargo.toml")?;
    let rune = value
        .get("workspace")
        .and_then(|w| w.get("dependencies"))
        .and_then(|d| d.get("rune"))
        .or_else(|| value.get("dependencies").and_then(|d| d.get("rune")))
        .ok_or_else(|| anyhow::anyhow!("could not find a rune pin to copy for rune-json"))?;
    match rune {
        toml::Value::Table(table) => {
            if let (Some(toml::Value::String(url)), Some(toml::Value::String(rev))) =
                (table.get("git"), table.get("rev"))
            {
                return Ok(format!("{{ git = \"{url}\", rev = \"{rev}\" }}"));
            }
            if let Some(toml::Value::String(path)) = table.get("path") {
                let json_path = rune_json_path(path);
                return Ok(format!("{{ path = \"{json_path}\" }}"));
            }
            bail!("rune pin is missing git+rev or path");
        }
        toml::Value::String(path) => Ok(format!("{{ path = \"{}\" }}", rune_json_path(path))),
        _ => bail!("unsupported rune dependency form"),
    }
}

fn rune_json_path(rune_path: &str) -> String {
    let normalized = rune_path.replace('\\', "/");
    if let Some(prefix) = normalized.strip_suffix("/crates/rune") {
        format!("{prefix}/crates/rune-json")
    } else if normalized.ends_with("/rune") {
        format!("{}-json", normalized)
    } else {
        format!("{normalized}/../rune-json")
    }
}

fn add_app_dep(app_cargo: &Path, crate_name: &str, line: &str) -> Result<()> {
    let text =
        fs::read_to_string(app_cargo).with_context(|| format!("read {}", app_cargo.display()))?;
    if depends_on(&text, crate_name) {
        return Ok(());
    }
    let mut out = String::new();
    let mut inserted = false;
    let mut in_deps = false;
    for current in text.lines() {
        let trimmed = current.trim();
        if trimmed.starts_with('[') {
            if in_deps && !inserted {
                out.push_str(line);
                out.push('\n');
                inserted = true;
            }
            in_deps = trimmed == "[dependencies]";
        }
        out.push_str(current);
        out.push('\n');
    }
    if in_deps && !inserted {
        out.push_str(line);
        out.push('\n');
        inserted = true;
    }
    if !inserted {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("\n[dependencies]\n");
        out.push_str(line);
        out.push('\n');
    }
    fs::write(app_cargo, out).with_context(|| format!("write {}", app_cargo.display()))?;
    Ok(())
}

fn add_wasm_fetch_deps(app_cargo: &Path) -> Result<()> {
    let text =
        fs::read_to_string(app_cargo).with_context(|| format!("read {}", app_cargo.display()))?;
    let header = "[target.'cfg(target_arch = \"wasm32\")'.dependencies]";
    let js = "js-sys = \"0.3\"";
    let web = "web-sys = { version = \"0.3\", features = [\"Headers\", \"RequestInit\", \"Response\", \"Window\"] }";
    if text.contains("js-sys") && text.contains("web-sys") {
        return Ok(());
    }
    let mut out = String::new();
    if let Some(idx) = text.find(header) {
        out.push_str(&text[..idx + header.len()]);
        out.push('\n');
        if !text.contains("js-sys") {
            out.push_str(js);
            out.push('\n');
        }
        if !text.contains("web-sys") {
            out.push_str(web);
            out.push('\n');
        }
        let rest = text[idx + header.len()..].trim_start_matches('\n');
        out.push_str(rest);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    } else {
        out.push_str(&text);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
        out.push_str(header);
        out.push('\n');
        out.push_str(js);
        out.push('\n');
        out.push_str(web);
        out.push('\n');
    }
    fs::write(app_cargo, out).with_context(|| format!("write {}", app_cargo.display()))?;
    Ok(())
}

fn depends_on_anywhere(manifest: &str, crate_name: &str) -> bool {
    manifest.lines().any(|line| is_dep_line(line, crate_name))
}

fn is_dep_line(line: &str, crate_name: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with(&format!("{crate_name} ")) || trimmed.starts_with(&format!("{crate_name}="))
}

/// Test helper for `--list` output.
pub fn catalog_list_for_tests() -> String {
    catalog::list_text()
}

fn wiring_snippet(entry: &Entry) -> String {
    let field = format!("demo_{}", entry.module);
    let state_ty = match entry.kind {
        Kind::Component => "Demo",
        Kind::Recipe => "State",
    };
    let mut out =
        String::from("\nWire it into the app; generated views are not inserted automatically.\n\n");
    out.push_str("```rust\n");
    out.push_str(&format!(
        "// State\npub {field}: ui::{}::{state_ty},\n\n",
        entry.module
    ));
    match (entry.overlay, entry.id) {
        (true, _) => {
            out.push_str(&format!(
                "// view\nui::{}::view(&s, |s| &s.{field}, |s| &mut s.{field}, &k, &mut layer)\n",
                entry.module
            ));
            out.push_str("// then wrap the body with rune_kit::root(body, layer)\n");
        }
        (false, "chat" | "fetch") => {
            out.push_str(&format!(
                "// view\nui::{}::view(&s, |s| &s.{field}, |s| &mut s.{field}, cx, &k)\n",
                entry.module
            ));
        }
        _ => {
            out.push_str(&format!(
                "// view\nui::{}::view(&s, |s| &s.{field}, |s| &mut s.{field}, &k)\n",
                entry.module
            ));
        }
    }
    out.push_str("```\n");
    if entry.id == "fetch" {
        out.push_str(
            "\nNative fetch uses `Latest`: call `ui::fetch::setup` from `AppSpec.setup` and `ui::fetch::poll` from `AppSpec.poll`.\n",
        );
        out.push_str(
            "On wasm, store `App::handle()` on the recipe state and kick `ui::fetch::fetch_target` after init.\n",
        );
    }
    if entry.needs_markdown {
        out.push_str(
            "\nEnabled the `markdown` feature on the app crate's `rune-kit` dependency.\n",
        );
    }
    out
}
