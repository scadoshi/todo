use dioxus::prelude::*;
use rusqlite::{Connection, Row};

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[allow(dead_code)]
fn drop_tables(conn: &Connection) {
    conn.execute("DROP TABLE learn_dioxus;", ()).unwrap();
}

#[allow(dead_code)]
fn create_table_if_not_exists(conn: &Connection) {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS things (id INTEGER PRIMARY KEY, name TEXT NOT NULL);",
        (),
    )
    .unwrap();
}

fn insert_thing(conn: Signal<Connection>, thing: String) {
    let input = if thing.is_empty() {
        "empty thing"
    } else {
        thing.trim()
    };
    conn.read()
        .execute("INSERT INTO things (name) VALUES (?1);", [&input])
        .unwrap();
}

fn delete_thing(conn: Signal<Connection>, id: u32) {
    conn.read()
        .execute("DELETE FROM things WHERE id=?1", [&id])
        .unwrap();
}

#[allow(dead_code)]
fn get_things(conn: Signal<Connection>) -> Vec<Thing> {
    let read = conn.read();
    let mut stm = read.prepare("SELECT * FROM things;").unwrap();
    stm.query_map([], |row| Ok(Thing::from(row)))
        .unwrap()
        .map(|res| res.unwrap())
        .collect()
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

    rsx! {
        div {
            label { r#for: "thing", "thing"}
            div {
                class : "form-group",
                input {
                    type : "text",
                    placeholder: "put thing",
                    value : "{thing()}",
                    class : "thing",
                    autocapitalize : "none",
                    spellcheck : "false",
                    oninput : move |event| {
                        thing.set(event.value())
                    },
                    onkeydown : move |event| {
                        if event.code().to_string() == "Enter".to_string() {
                            insert_thing(conn, thing());
                            things.set(get_things(conn));
                            thing.set(String::new());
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
