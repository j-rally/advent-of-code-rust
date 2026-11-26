//! # Day 20: Pulse Propagation
//!
//! Simulate the modules with a pulse queue. For part 2, `rx` is fed by one conjunction whose
//! inputs each fire a high pulse on a fixed cycle; the answer multiplies those first-fire presses.
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Clone)]
pub struct System {
    modules: Vec<Module>,
    high_pulses_sent: u32,
    low_pulses_sent: u32,
    seen_high: HashSet<String>,
}

#[derive(Clone)]
struct Module {
    module_type: ModuleType,
    outputs: Vec<String>,
    name: String,
}

#[derive(Clone)]
enum ModuleType {
    FlipFlop {
        on: bool,
    },
    Button,
    Broadcast,
    Conjunction {
        last_pulse_by_name: HashMap<String, Pulse>,
    },
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pulse {
    High,
    Low,
}

pub fn parse(input: &str) -> System {
    System::new(input)
}

pub fn part1(system: &System) -> u32 {
    let mut system = system.clone();
    for _ in 0..1000 {
        system.simulate(&[]);
    }
    system.low_pulses_sent * system.high_pulses_sent
}

pub fn part2(system: &System) -> u64 {
    let mut system = system.clone();
    let feeder = system
        .modules
        .iter()
        .find(|m| m.outputs.iter().any(|o| o == "rx"))
        .unwrap()
        .name
        .clone();
    let watch: Vec<String> = system
        .modules
        .iter()
        .filter(|m| m.outputs.contains(&feeder))
        .map(|m| m.name.clone())
        .collect();

    let mut ans = vec![];
    let mut i: u64 = 1;
    while ans.len() < watch.len() {
        if system.simulate(&watch) {
            ans.push(i);
        }
        i += 1;
    }
    ans.iter().product()
}

impl System {
    fn new(input: &str) -> Self {
        let mut modules: Vec<_> = input.lines().map(Module::from).collect();
        modules.push(Module {
            module_type: ModuleType::Button,
            outputs: vec!["broadcaster".to_string()],
            name: "button".to_string(),
        });
        modules.push(Module {
            module_type: ModuleType::Output,
            outputs: vec![],
            name: "output".to_string(),
        });

        // find source of all conjunctions
        let (mut conjunctions, rest): (Vec<_>, Vec<_>) = modules
            .iter_mut()
            .partition(|m| matches!(m.module_type, ModuleType::Conjunction { .. }));
        for con in &mut conjunctions {
            if let ModuleType::Conjunction { last_pulse_by_name } = &mut con.module_type {
                for module in rest
                    .iter()
                    .filter(|m| m.outputs.contains(&con.name) && m.name != "output")
                {
                    last_pulse_by_name.insert(module.name.clone(), Pulse::Low);
                }
            }
        }

        Self {
            modules,
            high_pulses_sent: 0,
            low_pulses_sent: 0,
            seen_high: HashSet::new(),
        }
    }

    fn get_module_mut(&mut self, name: &str) -> Option<&mut Module> {
        self.modules.iter_mut().find(|m| m.name == name)
    }

    /// Presses the button once. Returns `true` (abandoning the rest of the press) the first time
    /// any module in `watch` sends a high pulse.
    fn simulate(&mut self, watch: &[String]) -> bool {
        let mut queue: VecDeque<(String, String, Pulse)> = VecDeque::new();
        queue.push_back(("button".to_string(), "broadcaster".to_string(), Pulse::Low));
        while let Some((source, target, pulse)) = queue.pop_front() {
            match pulse {
                Pulse::High => self.high_pulses_sent += 1,
                Pulse::Low => self.low_pulses_sent += 1,
            }
            if pulse == Pulse::High
                && watch.contains(&source)
                && self.seen_high.insert(source.clone())
            {
                return true;
            }

            let Some(curr) = self.get_module_mut(&target) else {
                continue;
            };
            let send = match &mut curr.module_type {
                ModuleType::FlipFlop { on } => {
                    if pulse == Pulse::High {
                        continue;
                    }
                    *on = !*on;
                    if *on { Pulse::High } else { Pulse::Low }
                }
                ModuleType::Button => unreachable!("Button should not be in the queue"),
                ModuleType::Broadcast => pulse,
                ModuleType::Conjunction { last_pulse_by_name } => {
                    last_pulse_by_name.insert(source, pulse);
                    if last_pulse_by_name.values().all(|&p| p == Pulse::High) {
                        Pulse::Low
                    } else {
                        Pulse::High
                    }
                }
                ModuleType::Output => continue,
            };
            for output in &curr.outputs {
                queue.push_back((curr.name.clone(), output.clone(), send));
            }
        }
        false
    }
}

impl From<&str> for Module {
    fn from(value: &str) -> Self {
        let (left, right) = value.split_once(" -> ").unwrap();
        let outputs = right.split(", ").map(|s| s.to_string()).collect();
        let (module_type, name) = if left == "broadcaster" {
            (ModuleType::Broadcast, left)
        } else if let Some(name) = left.strip_prefix('%') {
            (ModuleType::FlipFlop { on: false }, name)
        } else if let Some(name) = left.strip_prefix('&') {
            let last_pulse_by_name = HashMap::new();
            (ModuleType::Conjunction { last_pulse_by_name }, name)
        } else {
            unreachable!("Invalid module type");
        };
        Self {
            module_type,
            outputs,
            name: name.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_a() {
        let input = "broadcaster -> a, b, c
%a -> b
%b -> c
%c -> inv
&inv -> a";
        assert_eq!(part1(&parse(input)), 32000000);
    }

    #[test]
    fn test_part1_b() {
        let input = "broadcaster -> a
%a -> inv, con
&inv -> b
%b -> con
&con -> output";
        assert_eq!(part1(&parse(input)), 11687500);
    }
}
