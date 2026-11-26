//! # Day 25: Cryostasis
//!
//! Explores the ship depth-first through the text interface, picking up every item that is
//! not a known trap, then walks to the Security Checkpoint and tries item subsets (in Gray
//! code order, one take/drop per attempt) until the pressure-sensitive floor lets us through.
use crate::year2019::intcode::IntCode;

const DANGEROUS: [&str; 5] = [
    "infinite loop",
    "giant electromagnet",
    "molten lava",
    "escape pod",
    "photons",
];

fn send(vm: &mut IntCode, command: &str) -> String {
    if !command.is_empty() {
        vm.input_ascii(command);
        vm.input_ascii("\n");
    }
    let (out, _) = vm.run_until_input();
    out.iter().map(|&c| c as u8 as char).collect()
}

struct Room {
    name: String,
    doors: Vec<String>,
    items: Vec<String>,
}

/// Parse the last room description in the output.
fn parse_room(text: &str) -> Option<Room> {
    let start = text.rfind("== ")?;
    let section = &text[start..];
    let name = section[3..section[3..].find(" ==")? + 3].to_owned();
    let mut doors = Vec::new();
    let mut items = Vec::new();
    let mut target = None;
    for line in section.lines() {
        if line.starts_with("Doors here lead") {
            target = Some(0);
        } else if line.starts_with("Items here") {
            target = Some(1);
        } else if let Some(entry) = line.strip_prefix("- ") {
            match target {
                Some(0) => doors.push(entry.to_owned()),
                Some(1) => items.push(entry.to_owned()),
                _ => {}
            }
        } else if line.trim().is_empty() {
            target = None;
        }
    }
    Some(Room { name, doors, items })
}

fn opposite(dir: &str) -> &'static str {
    match dir {
        "north" => "south",
        "south" => "north",
        "east" => "west",
        _ => "east",
    }
}

struct Explorer {
    visited: Vec<String>,
    inventory: Vec<String>,
    /// Path from the start to the checkpoint, and the direction of the pressure floor.
    checkpoint: Option<(Vec<String>, String)>,
}

impl Explorer {
    fn explore(&mut self, vm: &mut IntCode, room: Room, path: &mut Vec<String>) {
        self.visited.push(room.name.clone());
        for item in &room.items {
            if !DANGEROUS.contains(&item.as_str()) {
                send(vm, &format!("take {item}"));
                self.inventory.push(item.clone());
            }
        }
        for door in &room.doors {
            if path.last().is_some_and(|d| d == opposite(door)) {
                continue;
            }
            let text = send(vm, door);
            let Some(next) = parse_room(&text) else {
                continue;
            };
            if next.name == room.name {
                // Ejected back by the pressure-sensitive floor.
                self.checkpoint = Some((path.clone(), door.clone()));
                continue;
            }
            if self.visited.contains(&next.name) {
                send(vm, opposite(door));
                continue;
            }
            path.push(door.clone());
            self.explore(vm, next, path);
            path.pop();
            send(vm, opposite(door));
        }
    }
}

fn password(text: &str) -> Option<String> {
    if text.contains("Alert!") {
        return None;
    }
    text.split(|c: char| !c.is_ascii_digit())
        .filter(|s| s.len() >= 4)
        .max_by_key(|s| s.len())
        .map(str::to_owned)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    let mut vm = IntCode::new(input);
    let intro = send(&mut vm, "");
    let room = parse_room(&intro).unwrap();
    let mut explorer = Explorer {
        visited: Vec::new(),
        inventory: Vec::new(),
        checkpoint: None,
    };
    explorer.explore(&mut vm, room, &mut Vec::new());
    let (path, floor) = explorer.checkpoint.expect("checkpoint not found");
    for dir in &path {
        send(&mut vm, dir);
    }
    let items = explorer.inventory;
    // Start holding everything (Gray code 0 == all held), toggle one item per attempt.
    let mut held = vec![true; items.len()];
    for i in 0u32..1 << items.len() {
        let gray = i ^ (i >> 1);
        if i > 0 {
            let bit = (gray ^ ((i - 1) ^ ((i - 1) >> 1))).trailing_zeros() as usize;
            let verb = if held[bit] { "drop" } else { "take" };
            send(&mut vm, &format!("{verb} {}", items[bit]));
            held[bit] = !held[bit];
        }
        let text = send(&mut vm, &floor);
        if let Some(code) = password(&text) {
            return code;
        }
    }
    panic!("no item combination passed the checkpoint")
}

pub fn part2(_input: &str) -> &'static str {
    "Merry Christmas!"
}
