use dioxus::prelude::*;
use rusqlite::{Connection, Row};
use thiserror::Error;

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[allow(dead_code)]
fn drop_tables(conn: &Connection) {
    conn.execute("DROP TABLE learn_dioxus;", ()).unwrap();
}

#[allow(dead_code)]
fn create_table_if_not_exists(conn: &Connection) {
    conn.execute_batch(
        r#"
        BEGIN;
        CREATE TABLE IF NOT EXISTS things (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS config (display_mode INT NOT NULL DEFAULT 0);
        COMMIT;
        "#,
    )
    .unwrap();
}

fn insert_thing(conn: Signal<Connection>, thing: SomeString) {
    conn.read()
        .execute(
            "INSERT INTO things (name) VALUES (?1);",
            [&thing.as_str().trim()],
        )
        .unwrap();
}

fn delete_thing(conn: Signal<Connection>, id: u32) {
    conn.read()
        .execute("DELETE FROM things WHERE id=?1", [&id])
        .unwrap();
}

fn get_things(conn: Signal<Connection>) -> Vec<Thing> {
    let read = conn.read();
    let mut stm = read.prepare("SELECT * FROM things;").unwrap();
    stm.query_map([], |row| Ok(Thing::from(row)))
        .unwrap()
        .map(|res| res.unwrap())
        .collect()
}

fn set_display_mode(conn: Signal<Connection>, mode: &DisplayMode) {
    let mode_num: u32 = mode.into();
    conn.read()
        .execute("UPDATE config SET display_mode = ?1;", [&mode_num])
        .unwrap();
}

fn get_display_mode(conn: Signal<Connection>) -> DisplayMode {
    let read = conn.read();
    let mut stm = read.prepare("SELECT display_mode FROM config;").unwrap();
    let result: Vec<DisplayMode> = stm
        .query_map([], |row| {
            Ok(DisplayMode::from(row.get::<_, u32>(0).unwrap()))
        })
        .unwrap()
        .map(|res| res.unwrap())
        .collect();
    result.into_iter().next().unwrap_or(DisplayMode::Dark)
}

fn main() {
    let conn = Connection::open("./data.db1").unwrap();
    // drop_tables(&conn);
    create_table_if_not_exists(&conn);
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        Main {}

    }
}

#[component]
pub fn Main() -> Element {
    let conn: Signal<Connection> = use_signal(|| Connection::open("./data.db1").unwrap());
    let mut thing: Signal<String> = use_signal(|| String::new());
    let mut things = use_signal(|| get_things(conn));
    let mut error: Signal<Option<String>> = use_signal(|| None);
    let mut display_mode: Signal<DisplayMode> = use_signal(|| get_display_mode(conn));

    rsx! {
    body {
        class : display_mode().to_string(),
        div {
            label { r#for : "thing input", "thing input"}
            if let Some(e) = error() {
                span { class: "error-message", {e} }
            }
            div {
                class : "form-group",
                select {
                    // type : "select",
                    value: "{display_mode()}",
                    class : "display-mode-select",
                    onchange : move |event: FormEvent| {
                        let selection = event.value();
                        let new = DisplayMode::from(selection);
                        if new !=  display_mode() {
                            set_display_mode(conn, &new); // set in backend
                            display_mode.set(new); // set in frontend
                        }
                    },
                    for mode in DisplayMode::all_variants() {
                        option {
                            value: "{mode}", "{mode}"
                        }
                    }

                }
            }
            div {
                class : "form-group",
                input {
                    type : "text",
                    placeholder: "put thing",
                    value : "{thing()}",
                    class : "thing-input",
                    autocapitalize : "none",
                    spellcheck : "false",
                    oninput : move |event| {
                        thing.set(event.value())
                    },
                    onkeydown : move |event| {
                        if event.code().to_string() == "Enter".to_string() {

                            match SomeString::try_from(thing().as_str()) {
                                Ok(ss) => {
                                    insert_thing(conn, ss);
                                    things.set(get_things(conn));
                                    thing.set(String::new());
                                    error.set(None);
                                }
                                Err(e) => {
                                    error.set(Some(e.to_string()));
                                }
                            }

                        }
                    }
                }
            },
            div {
                for thing in things().iter() {
                    ThingElement { things : things, thing : thing.clone(), conn : conn.clone() }
                }
            }
        }
    }
    }
}

#[component]
fn ThingElement(things: Signal<Vec<Thing>>, thing: Thing, conn: Signal<Connection>) -> Element {
    let thing_id = thing.id;
    let thing_name = thing.name.clone();

    rsx! {
        div {
                class: "thing",
                label { { thing_name } },
                button {
                    class : "delete-button",
                    onclick : move |_| {
                        delete_thing(conn, thing_id);
                        things.set(get_things(conn));
                    },
                    "trash"
                }
            }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Thing {
    id: u32,
    name: String,
}

impl<'a> From<&'a Row<'a>> for Thing {
    fn from(value: &'a Row<'a>) -> Self {
        Thing {
            id: value.get::<_, u32>("id").unwrap(),
            name: value.get::<_, String>("name").unwrap(),
        }
    }
}

#[derive(Debug, Error)]
enum InvalidSomeString {
    #[error("must not be empty")]
    Empty,
    #[error("must not be only whitespace")]
    Whitespace,
}

#[derive(Debug, Clone, PartialEq)]
struct SomeString(String);

impl SomeString {
    pub fn new(s: &str) -> Result<Self, InvalidSomeString> {
        if s.is_empty() {
            return Err(InvalidSomeString::Empty);
        }
        let t = s.trim();
        if t.is_empty() {
            return Err(InvalidSomeString::Whitespace);
        }
        Ok(Self(t.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<&str> for SomeString {
    type Error = InvalidSomeString;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        SomeString::new(value)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DisplayMode {
    Dark,
    Light,
}

impl DisplayMode {
    fn all_variants() -> Vec<DisplayMode> {
        vec![DisplayMode::Dark, DisplayMode::Light]
    }
}

impl std::fmt::Display for DisplayMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DisplayMode::Dark => write!(f, "dark"),
            DisplayMode::Light => write!(f, "light"),
        }
    }
}

impl From<&DisplayMode> for u32 {
    fn from(value: &DisplayMode) -> Self {
        match value {
            DisplayMode::Dark => 0,
            DisplayMode::Light => 1,
        }
    }
}

impl From<u32> for DisplayMode {
    fn from(value: u32) -> Self {
        match value {
            1 => DisplayMode::Light,
            _ => DisplayMode::Dark,
        }
    }
}

impl From<String> for DisplayMode {
    fn from(value: String) -> Self {
        match value.to_lowercase().as_str() {
            "light" => DisplayMode::Light,
            _ => DisplayMode::Dark,
        }
    }
}
