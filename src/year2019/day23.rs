//! # Day 23: Category Six
//!
//! Runs 50 IntCode NICs round-robin, each until it blocks on input, routing packets between
//! queues. Part 2 adds the NAT, which resends its last packet to 0 whenever the network idles.
use crate::year2019::intcode::{parse as parse_program, IntCode};
use std::collections::VecDeque;

fn network(input: &str, nat: bool) -> i64 {
    let code = parse_program(input);
    let mut nics: Vec<IntCode> = (0..50)
        .map(|i| {
            let mut vm = IntCode::from_code(&code);
            vm.input(i);
            vm
        })
        .collect();
    let mut queues: Vec<VecDeque<(i64, i64)>> = vec![VecDeque::new(); 50];
    let mut nat_packet: Option<(i64, i64)> = None;
    let mut last_sent_y: Option<i64> = None;
    loop {
        let mut active = false;
        for i in 0..50 {
            let vm = &mut nics[i];
            if queues[i].is_empty() {
                vm.input(-1);
            } else {
                active = true;
                while let Some((x, y)) = queues[i].pop_front() {
                    vm.input(x);
                    vm.input(y);
                }
            }
            let (out, _) = vm.run_until_input();
            for p in out.chunks(3) {
                active = true;
                let (dest, x, y) = (p[0], p[1], p[2]);
                if dest == 255 {
                    if !nat {
                        return y;
                    }
                    nat_packet = Some((x, y));
                } else {
                    queues[dest as usize].push_back((x, y));
                }
            }
        }
        if !active && queues.iter().all(|q| q.is_empty()) {
            if let Some((x, y)) = nat_packet {
                if last_sent_y == Some(y) {
                    return y;
                }
                last_sent_y = Some(y);
                queues[0].push_back((x, y));
            }
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    network(input, false)
}

pub fn part2(input: &str) -> i64 {
    network(input, true)
}
