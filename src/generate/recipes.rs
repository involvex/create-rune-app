//! Example recipes adapted from Rune examples and restyled onto the kit shell.

pub fn source(id: &str) -> Option<&'static str> {
    Some(match id {
        "todo" => TODO,
        "chat" => CHAT,
        "fetch" => FETCH,
        "drop-files" => DROP_FILES,
        _ => return None,
    })
}

const TODO: &str = r#"//! Generated todo recipe. Wire `State` into the app `State`.

use rune::{col, row, text, El, ScrollSpec};
use rune_kit::{Button, Checkbox, Kit, Progress};

pub struct Todo {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

pub struct State {
    pub todos: Vec<Todo>,
    pub next: u32,
}

impl Default for State {
    fn default() -> Self {
        let titles = ["Write the view", "Run it headless", "Ship it"];
        let todos = titles
            .iter()
            .zip(0..)
            .map(|(title, id)| Todo {
                id,
                title: (*title).to_string(),
                done: id == 0,
            })
            .collect();
        Self { todos, next: 3 }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &State + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut State + Clone + 'static,
    k: &Kit,
) -> El {
    let state = get(s);
    let done = state.todos.iter().filter(|t| t.done).count();
    let total = state.todos.len().max(1) as f32;
    let mut list = col().key("generated-todo-list").gap(4.0);
    for todo in &state.todos {
        let id = todo.id;
        let toggle = get_mut.clone();
        let remove = get_mut.clone();
        list = list.child(
            row()
                .key(format!("todo-{id}"))
                .h(36.0)
                .px(12.0)
                .gap(12.0)
                .center_y()
                .child(
                    Checkbox::new(todo.done)
                        .label(todo.title.clone())
                        .hide_label()
                        .on_toggle(move |s: &mut S| {
                            if let Some(item) = toggle(s).todos.iter_mut().find(|t| t.id == id) {
                                item.done = !item.done;
                            }
                        })
                        .build(k),
                )
                .child(
                    text(todo.title.clone())
                        .grow(1.0)
                        .color(if todo.done { k.c.text_muted } else { k.c.text_base }),
                )
                .child(
                    Button::new("Remove")
                        .on_press(move |s: &mut S| toggle_remove(remove, s, id))
                        .build(k),
                ),
        );
    }
    let add = get_mut;
    col()
        .w_full()
        .gap(12.0)
        .child(
            Progress::new(Some(done as f32 / total))
                .label("Done")
                .show_value()
                .build(k),
        )
        .child(list.scroll(ScrollSpec { stick_bottom: true }).shrink())
        .child(
            Button::new("Add a todo")
                .on_press(move |s: &mut S| {
                    let state = add(s);
                    let id = state.next;
                    state.todos.push(Todo {
                        id,
                        title: format!("Todo {}", id + 1),
                        done: false,
                    });
                    state.next += 1;
                })
                .build(k)
                .key("generated-todo-add"),
        )
}

fn toggle_remove<S>(
    get_mut: impl Fn(&mut S) -> &mut State,
    s: &mut S,
    id: u32,
) {
    get_mut(s).todos.retain(|t| t.id != id);
}
"#;

const CHAT: &str = r#"//! Generated chat recipe. Wire `State` into the app `State`.

use rune::{col, row, text, Cx, El, ScrollSpec, TextEdit, Tx};
use rune_kit::{Button, Kit, TextInput};

pub struct State {
    pub messages: Vec<String>,
    pub draft: TextEdit,
}

impl Default for State {
    fn default() -> Self {
        Self {
            messages: (1..=8)
                .map(|n| format!("Message {n}: Hello from Rune."))
                .collect(),
            draft: TextEdit::new(""),
        }
    }
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &State + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut State + Clone + 'static,
    cx: &mut Cx<S>,
    k: &Kit,
) -> El {
    let state = get(s);
    let [top, right, bottom, left] = cx.safe_area();
    let bottom_pad = bottom.max(cx.keyboard_inset());
    let mut messages = col().w_full().gap(12.0).py(16.0);
    for (i, message) in state.messages.iter().enumerate() {
        messages = messages.child(
            text(message.clone())
                .key(format!("message-{i}"))
                .color(k.c.text_base)
                .w_full()
                .padding(16.0)
                .radius(12.0)
                .fill(k.c.layer_01),
        );
    }
    let edit = get_mut.clone();
    let send = get_mut.clone();
    let send_press = get_mut;
    col()
        .w_full()
        .h_full()
        .padding(16.0)
        .pt(16.0 + top)
        .pr(16.0 + right)
        .pb(16.0 + bottom_pad)
        .pl(16.0 + left)
        .gap(8.0)
        .fill(k.c.bg_base)
        .child(text("Messages").color(k.c.text_base))
        .child(
            col()
                .key("messages")
                .w_full()
                .grow(1.0)
                .shrink()
                .scroll(ScrollSpec { stick_bottom: true })
                .child(messages),
        )
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    TextInput::new(&state.draft)
                        .placeholder("Message")
                        .on_edit(move |s: &mut S| &mut edit(s).draft)
                        .on_submit(move |s: &mut S, tx: &mut Tx| send_message(send, s, tx))
                        .build(k)
                        .grow(1.0),
                )
                .child(
                    Button::new("Send")
                        .on_press(move |s: &mut S, tx: &mut Tx| send_message(send_press, s, tx))
                        .build(k)
                        .key("generated-chat-send"),
                ),
        )
}

fn send_message<S>(
    get_mut: impl Fn(&mut S) -> &mut State,
    s: &mut S,
    tx: &mut Tx,
) {
    let state = get_mut(s);
    if state.draft.text.trim().is_empty() {
        return;
    }
    state.messages.push(state.draft.text.clone());
    state.draft.clear();
    tx.scroll_to_bottom("messages");
}
"#;

const FETCH: &str = r#"//! Generated fetch recipe. Wire `State` into the app `State`, then call `setup` / `poll`
//! from `AppSpec`. On wasm, store `App::handle()` on `State.handle` after init.

use rune::{col, row, text, Cx, El, ScrollSpec, TextEdit};
use rune_kit::{Button, Kit, TextInput};

#[cfg(target_arch = "wasm32")]
use rune::AppHandle;
#[cfg(not(target_arch = "wasm32"))]
use rune::{Latest, Tx};

pub enum Status {
    Idle,
    Loading,
    Ready(String),
    Error(String),
}

impl Status {
    fn from_result(res: Result<String, String>) -> Self {
        match res {
            Ok(body) => Self::Ready(body),
            Err(err) => Self::Error(err),
        }
    }
}

pub struct State {
    pub target: TextEdit,
    pub status: Status,
    #[cfg(target_arch = "wasm32")]
    pub handle: Option<AppHandle<State>>,
    #[cfg(target_arch = "wasm32")]
    pub seq: u64,
    #[cfg(not(target_arch = "wasm32"))]
    pub latest: Latest<(bool, Result<String, String>)>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            target: TextEdit::new("data.json"),
            status: Status::Idle,
            #[cfg(target_arch = "wasm32")]
            handle: None,
            #[cfg(target_arch = "wasm32")]
            seq: 0,
            #[cfg(not(target_arch = "wasm32"))]
            latest: Latest::default(),
        }
    }
}

fn format_json(raw: &str) -> Result<String, String> {
    let doc = rune_json::parse(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
    rune_json::node_to_string_pretty(doc.root()).map_err(|e| format!("Format error: {e}"))
}

#[cfg(target_arch = "wasm32")]
async fn fetch_json(url: &str) -> Result<String, String> {
    use js_sys::futures::JsFuture;
    use wasm_bindgen::JsCast;

    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let headers = web_sys::Headers::new().map_err(|e| format!("{e:?}"))?;
    headers
        .set("Accept", "application/json")
        .map_err(|e| format!("{e:?}"))?;
    let init = web_sys::RequestInit::new();
    init.set_method("GET");
    init.set_headers_headers(&headers);
    let promise: js_sys::Promise = window.fetch_with_str_and_init(url, &init);
    let resp: web_sys::Response = JsFuture::from(promise)
        .await
        .map_err(|e| format!("Request failed: {e:?}"))?
        .dyn_into()
        .map_err(|_| "Unexpected fetch response".to_string())?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let text_promise = resp.text().map_err(|e| format!("Read failed: {e:?}"))?;
    let body = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("Body failed: {e:?}"))?
        .as_string()
        .ok_or_else(|| "Non-string response body".to_string())?;
    format_json(&body)
}

pub fn fetch_target(state: &mut State, initial: bool) {
    let target = state.target.text.trim().to_owned();
    if target.is_empty() {
        return;
    }
    state.status = Status::Loading;
    #[cfg(target_arch = "wasm32")]
    {
        let Some(handle) = state.handle.clone() else {
            state.status = Status::Error("AppHandle is not wired".into());
            return;
        };
        state.seq = state.seq.wrapping_add(1);
        let id = state.seq;
        js_sys::futures::spawn_local(async move {
            let res = fetch_json(&target).await;
            handle.update_if(move |s, tx| {
                if s.seq != id {
                    return false;
                }
                s.status = Status::from_result(res);
                if initial {
                    tx.instant();
                }
                true
            });
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        state.latest.request(target, move |path| {
            let res = std::fs::read_to_string(&path)
                .map_err(|e| format!("Read {path}: {e}"))
                .and_then(|raw| format_json(&raw));
            (initial, res)
        });
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn setup(state: &mut State, waker: rune::Waker) {
    state.latest.set_waker(waker);
}

#[cfg(not(target_arch = "wasm32"))]
pub fn poll(state: &mut State, tx: &mut Tx) -> bool {
    let Some((initial, res)) = state.latest.take() else {
        return false;
    };
    state.status = Status::from_result(res);
    if initial {
        tx.instant();
    }
    true
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &State + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut State + Clone + 'static,
    cx: &mut Cx<S>,
    k: &Kit,
) -> El {
    let state = get(s);
    let [top, right, bottom, left] = cx.safe_area();
    let edit = get_mut.clone();
    let submit = get_mut.clone();
    let press = get_mut;
    let (label, body) = match &state.status {
        Status::Idle => ("Idle", String::new()),
        Status::Loading => ("Loading…", String::new()),
        Status::Ready(json) => ("Response", json.clone()),
        Status::Error(err) => ("Error", err.clone()),
    };
    col()
        .w_full()
        .h_full()
        .pt(16.0 + top)
        .pr(16.0 + right)
        .pb(16.0 + bottom)
        .pl(16.0 + left)
        .gap(12.0)
        .fill(k.c.bg_base)
        .child(text("Fetch JSON").color(k.c.text_base))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    TextInput::new(&state.target)
                        .placeholder("JSON URL or path")
                        .on_edit(move |s: &mut S| &mut edit(s).target)
                        .on_submit(move |s: &mut S, _| fetch_target(submit(s), false))
                        .build(k)
                        .grow(1.0),
                )
                .child(
                    Button::new("Fetch")
                        .on_press(move |s: &mut S| fetch_target(press(s), false))
                        .build(k)
                        .key("generated-fetch"),
                ),
        )
        .child(text(label).color(k.c.text_muted))
        .child(
            col()
                .key("generated-fetch-output")
                .w_full()
                .grow(1.0)
                .shrink()
                .padding(12.0)
                .radius(10.0)
                .fill(k.c.layer_01)
                .scroll(ScrollSpec { stick_bottom: false })
                .child(text(body).color(k.c.text_base).w_full()),
        )
}
"#;

const DROP_FILES: &str = r#"//! Generated drop-files recipe. Desktop only. Wire `State` into the app `State`.

use std::path::{Path, PathBuf};

use rune::{col, row, text, El};
use rune_kit::Kit;

#[derive(Default)]
pub struct State {
    pub over: Option<&'static str>,
    pub last: Option<Vec<PathBuf>>,
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

pub fn view<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &State + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut State + Clone + 'static,
    k: &Kit,
) -> El {
    let state = get(s);
    let status = match &state.last {
        Some(files) => format!(
            "Dropped: {}",
            files
                .iter()
                .map(|p| display_name(p))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        None => "Drag files onto a zone".into(),
    };
    row()
        .gap(12.0)
        .child(zone(s, get.clone(), get_mut.clone(), k, "pictures", "Pictures"))
        .child(zone(s, get.clone(), get_mut.clone(), k, "folder", "Folder"))
        .child(zone(s, get, get_mut, k, "anything", "Anything"))
        .child(text(status).color(k.c.text_muted))
}

fn zone<S: 'static>(
    s: &S,
    get: impl Fn(&S) -> &State + Clone + 'static,
    get_mut: impl Fn(&mut S) -> &mut State + Clone + 'static,
    k: &Kit,
    key: &'static str,
    title: &str,
) -> El {
    let over = get(s).over == Some(key);
    let hover = get_mut.clone();
    let drop = get_mut;
    col()
        .key(key)
        .size(190.0, 116.0)
        .padding(12.0)
        .gap(4.0)
        .radius(8.0)
        .center()
        .fill(if over { k.c.layer_02 } else { k.c.layer_01 })
        .border(1.0, if over { k.c.border_focus } else { k.c.border_base })
        .child(text(title).color(k.c.text_base))
        .child(text("Drop files").color(k.c.text_muted))
        .on_drop_files(move |s: &mut S, files, _| drop(s).last = Some(files.to_vec()))
        .on_drop_hover(move |s: &mut S, is_over, _| {
            let state = hover(s);
            if is_over {
                state.over = Some(key);
            } else if state.over == Some(key) {
                state.over = None;
            }
        })
}
"#;
