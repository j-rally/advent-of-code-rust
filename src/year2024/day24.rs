//! # Day 24: Crossed Wires
//!
//! Part 1 evaluates gates repeatedly until every `z` wire has a value. Part 2 assumes the circuit
//! is a ripple-carry adder and flags the outputs of gates that break the adder's wiring rules.
use std::collections::{HashMap, HashSet};

/// The initial wire values (`None` until known), the gates, and the number of input bits.
pub struct Circuit {
    wires: HashMap<String, Option<u32>>,
    gates: Vec<Gate>,
    input_bit_count: usize,
}

pub fn parse(input: &str) -> Circuit {
    let (wires_raw, gates_raw) = input.trim().split_once("\n\n").unwrap();

    let mut wires: HashMap<String, Option<u32>> = HashMap::new();
    for line in wires_raw.lines() {
        let (name, value) = line.split_once(": ").unwrap();
        wires.insert(name.to_string(), Some(value.parse().unwrap()));
    }
    let input_bit_count = wires.len() / 2;

    let mut gates = Vec::new();
    for line in gates_raw.lines() {
        let (left, output) = line.split_once(" -> ").unwrap();
        let inputs: Vec<&str> = left.split_whitespace().collect();
        gates.push(Gate {
            a: inputs[0].to_string(),
            op: match inputs[1] {
                "AND" => Op::And,
                "OR" => Op::Or,
                "XOR" => Op::Xor,
                _ => panic!("Unknown operation"),
            },
            b: inputs[2].to_string(),
            output: output.to_string(),
        });

        for wire in [inputs[0], inputs[2], output] {
            wires.entry(wire.to_string()).or_insert(None);
        }
    }

    Circuit {
        wires,
        gates,
        input_bit_count,
    }
}

pub fn part1(circuit: &Circuit) -> u64 {
    let mut wires = circuit.wires.clone();
    let gates = &circuit.gates;

    loop {
        let mut progress = false;
        for gate in gates {
            if let (Some(a_val), Some(b_val)) = (wires[&gate.a], wires[&gate.b]) {
                let output_val = match gate.op {
                    Op::And => a_val & b_val,
                    Op::Or => a_val | b_val,
                    Op::Xor => a_val ^ b_val,
                };
                wires.insert(gate.output.clone(), Some(output_val));
                progress = true;
            }
        }

        if !progress {
            break;
        }

        let all_non_null = wires
            .iter()
            .all(|(key, &val)| !key.starts_with('z') || val.is_some());
        if all_non_null {
            break;
        }
    }

    let mut values: Vec<(&String, u32)> = wires
        .iter()
        .filter(|(key, _)| key.starts_with('z'))
        .filter_map(|(key, &val)| val.map(|v| (key, v)))
        .collect();

    values.sort_by(|a, b| b.0.cmp(a.0));
    values
        .iter()
        .fold(0, |acc, &(_, bit)| (acc << 1) | u64::from(bit))
}

pub fn part2(circuit: &Circuit) -> String {
    let gates = &circuit.gates;
    let mut flags = HashSet::new();

    let fagate0s: Vec<&Gate> = gates
        .iter()
        .filter(|g| is_direct(g) && g.op == Op::Xor)
        .collect();
    for gate in &fagate0s {
        let is_first = gate.a == "x00" || gate.b == "x00";
        if is_first {
            if gate.output != "z00" {
                flags.insert(gate.output.clone());
            }
            continue;
        }

        if is_output(gate) {
            flags.insert(gate.output.clone());
        }
    }

    let fagate3s: Vec<&Gate> = gates
        .iter()
        .filter(|g| g.op == Op::Xor && !is_direct(g))
        .collect();
    for gate in &fagate3s {
        if !is_output(gate) {
            flags.insert(gate.output.clone());
        }
    }

    let last_output = format!("z{:02}", circuit.input_bit_count);
    for gate in gates.iter().filter(|g| is_output(g)) {
        let expected = if gate.output == last_output {
            Op::Or
        } else {
            Op::Xor
        };
        if gate.op != expected {
            flags.insert(gate.output.clone());
        }
    }

    let mut check_next = Vec::new();
    for gate in &fagate0s {
        if flags.contains(&gate.output) || gate.output == "z00" {
            continue;
        }

        if !fagate3s.iter().any(|g| has_input(g, &gate.output)) {
            check_next.push(gate);
            flags.insert(gate.output.clone());
        }
    }

    for gate in check_next {
        let intended_result = format!("z{}", &gate.a[1..]);
        let matches: Vec<_> = fagate3s
            .iter()
            .filter(|g| g.output == intended_result)
            .collect();

        assert!(
            matches.len() == 1,
            "Critical Error! Is your input correct?"
        );

        let match_gate = &matches[0];
        let to_check = [&match_gate.a, &match_gate.b];

        let or_matches: Vec<&Gate> = gates
            .iter()
            .filter(|g| g.op == Op::Or && to_check.contains(&&g.output))
            .collect();

        assert!(
            or_matches.len() == 1,
            "Critical Error! This solver isn't complex enough to solve this"
        );

        let or_match_output = &or_matches[0].output;
        let correct_output = to_check
            .iter()
            .find(|&&output| output != or_match_output)
            .unwrap();
        flags.insert((*correct_output).clone());
    }

    assert!(
        flags.len() == 8,
        "Critical Error! This solver isn't complex enough to solve this"
    );

    let mut flags_arr: Vec<String> = flags.into_iter().collect();
    flags_arr.sort();
    flags_arr.join(",")
}

#[derive(Eq, PartialEq)]
enum Op {
    And,
    Or,
    Xor,
}

struct Gate {
    a: String,
    op: Op,
    b: String,
    output: String,
}

fn is_direct(gate: &Gate) -> bool {
    gate.a.starts_with('x') || gate.b.starts_with('x')
}

fn is_output(gate: &Gate) -> bool {
    gate.output.starts_with('z')
}

fn has_input(gate: &Gate, input: &str) -> bool {
    gate.a == input || gate.b == input
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
x00: 1
x01: 0
x02: 1
x03: 1
x04: 0
y00: 1
y01: 1
y02: 1
y03: 1
y04: 1

ntg XOR fgs -> mjb
y02 OR x01 -> tnw
kwq OR kpj -> z05
x00 OR x03 -> fst
tgd XOR rvg -> z01
vdt OR tnw -> bfw
bfw AND frj -> z10
ffh OR nrd -> bqk
y00 AND y03 -> djm
y03 OR y00 -> psh
bqk OR frj -> z08
tnw OR fst -> frj
gnj AND tgd -> z11
bfw XOR mjb -> z00
x03 OR x00 -> vdt
gnj AND wpb -> z02
x04 AND y00 -> kjc
djm OR pbm -> qhw
nrd AND vdt -> hwm
kjc AND fst -> rvg
y04 OR y02 -> fgs
y01 AND x02 -> pbm
ntg OR kjc -> kwq
psh XOR fgs -> tgd
qhw XOR tgd -> z09
pbm OR djm -> kpj
x03 XOR y03 -> ffh
x00 XOR y04 -> ntg
bfw OR bqk -> z06
nrd XOR fgs -> wpb
frj XOR qhw -> z04
bqk OR frj -> z07
y03 OR x01 -> nrd
hwm AND bqk -> z03
tgd XOR rvg -> z12
tnw OR pbm -> gnj
";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 2024);
    }
}
