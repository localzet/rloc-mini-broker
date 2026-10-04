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
