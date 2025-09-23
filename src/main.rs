use dioxus::prelude::*;
use rusqlite::{Connection, Row};
use thiserror::Error;

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[allow(dead_code)]
fn drop_tables(conn: &Connection) {
    conn.execute_batch(
        r#"
        DROP TABLE IF EXISTS things;
        DROP TABLE IF EXISTS config;
        "#,
    )
    .unwrap();
}

#[allow(dead_code)]
fn create_table_if_not_exists(conn: &Connection) {
    conn.execute_batch(
        r#"
        BEGIN;
        CREATE TABLE IF NOT EXISTS things (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
        CREATE TABLE IF NOT EXISTS config (light_mode INT NOT NULL);
        INSERT INTO config (light_mode) VALUES (0);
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

fn toggle_light_mode(conn: Signal<Connection>, current: i64) {
    let new = match current {
        0 => 1,
        _ => 0,
    };
    conn.read()
        .execute("UPDATE config SET light_mode = ?1;", [&new])
        .unwrap();
}

fn get_light_mode(conn: Signal<Connection>) -> i64 {
    let read = conn.read();
    println!("about to select");
    let result = read
        .query_row("SELECT light_mode FROM config;", [], |row| row.get(0))
        .unwrap();
    println!("{}", result);
    result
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
    let mut light_mode: Signal<i64> = use_signal(|| get_light_mode(conn));

    rsx! {
    body {
        class : light_mode_string(light_mode()),
        div {
            label { r#for : "thing input", "thing input"}
            if let Some(e) = error() {
                span { class: "error-message", {e} }
            }
            div {
                class : "form-group",
                p {
                    class : "theme-toggle",
                    onclick : move |_| {
                        toggle_light_mode(conn, light_mode());
                        light_mode.set(toggle(light_mode()));
                    },
                    { light_mode_string(light_mode()) }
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
}

#[derive(Debug, Clone, PartialEq)]
struct SomeString(String);

impl SomeString {
    pub fn new(s: &str) -> Result<Self, InvalidSomeString> {
        let t = s.trim();
        if t.is_empty() {
            return Err(InvalidSomeString::Empty);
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

fn toggle(light_mode: i64) -> i64 {
    match light_mode {
        0 => 1,
        _ => 0,
    }
}

fn light_mode_string(value: i64) -> String {
    match value {
        1 => "light".to_string(),
        _ => "dark".to_string(),
    }
}
