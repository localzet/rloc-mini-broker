use std::collections::{HashMap, VecDeque};

enum Command {
    Ping,
    Set { key: String, value: String },
    Get { key: String },
    Del { key: String },
    Enqueue { queue: String, payload: String },
    Watch { queue: String },
}

struct Storage {
    kv: HashMap<String, String>,
    queues: HashMap<String, VecDeque<String>>,
}

impl Storage {
    fn new() -> Self {
        Self {
            kv: HashMap::new(),
            queues: HashMap::new(),
        }
    }

    fn execute(&mut self, command: Command) -> String {
        match command {
            Command::Ping => "PONG".to_string(),

            Command::Set { key, value } => {
                self.kv.insert(key, value);
                "OK".to_string()
            }

            Command::Get { key } => match self.kv.get(&key) {
                Some(value) => value.clone(),
                None => "NULL".to_string(),
            },

            Command::Del { key } => {
                if self.kv.remove(&key).is_some() {
                    "OK".to_string()
                } else {
                    "NULL".to_string()
                }
            }

            Command::Enqueue { queue, payload } => {
                self.queues
                    .entry(queue)
                    .or_insert(VecDeque::new())
                    .push_back(payload);

                "OK".to_string()
            }

            Command::Watch { queue } => match self.queues.get(&queue) {
                Some(events) => {
                    if events.is_empty() {
                        "EMPTY".to_string()
                    } else {
                        events.iter().cloned().collect::<Vec<String>>().join("\n")
                    }
                }
                None => "EMPTY".to_string(),
            },
        }
    }
}

struct Event {
    id: u64,
    payload: String,
    acknowledged: bool,
}

fn main() {
    let mut storage = Storage::new();

    println!("{}", storage.execute(Command::Ping));

    println!(
        "{}",
        storage.execute(Command::Set {
            key: "name".to_string(),
            value: "Ivan".to_string(),
        })
    );

    println!(
        "{}",
        storage.execute(Command::Get {
            key: "name".to_string(),
        })
    );

    println!(
        "{}",
        storage.execute(Command::Enqueue {
            queue: "logs".to_string(),
            payload: "event1".to_string(),
        })
    );

    println!(
        "{}",
        storage.execute(Command::Watch {
            queue: "logs".to_string(),
        })
    );
}

#[cfg(test)]
mod tests {
    use super::{Command, Storage};

    #[test]
    fn key_value_commands_preserve_data_and_report_deletion() {
        let mut store = Storage::new();
        assert_eq!(store.execute(Command::Get { key: "missing".into() }), "NULL");
        assert_eq!(store.execute(Command::Set { key: "k".into(), value: "v".into() }), "OK");
        assert_eq!(store.execute(Command::Get { key: "k".into() }), "v");
        assert_eq!(store.execute(Command::Del { key: "k".into() }), "OK");
        assert_eq!(store.execute(Command::Del { key: "k".into() }), "NULL");
    }

    #[test]
    fn queues_are_isolated_and_watch_is_non_destructive() {
        let mut store = Storage::new();
        assert_eq!(store.execute(Command::Watch { queue: "missing".into() }), "EMPTY");
        store.execute(Command::Enqueue { queue: "a".into(), payload: "first".into() });
        store.execute(Command::Enqueue { queue: "b".into(), payload: "other".into() });
        store.execute(Command::Enqueue { queue: "a".into(), payload: "second".into() });
        let a = || Command::Watch { queue: "a".into() };
        assert_eq!(store.execute(a()), "first\\nsecond");
        assert_eq!(store.execute(a()), "first\\nsecond");
        assert_eq!(store.execute(Command::Watch { queue: "b".into() }), "other");
    }
}
