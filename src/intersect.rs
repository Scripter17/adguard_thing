//! https://users.rust-lang.org/t/detect-regex-conflict/57184/13

use regex_automata::{DFA, Regex};
use std::collections::HashSet;

/// Returns `true` if the two regexes overlap
pub fn regex_overlap(re1: &Regex, re2: &Regex) -> bool {

    let dfa1 = re1.forward();
    let dfa2 = re2.forward();

    let mut visited_states = HashSet::new();
    let mut to_process = vec![(dfa1.start_state(), dfa2.start_state())];
    visited_states.insert((dfa1.start_state(), dfa2.start_state()));
    if dfa1.is_match_state(dfa1.start_state()) && dfa2.is_match_state(dfa2.start_state()) {
        return true;
    }
    while let Some(current_state) = to_process.pop() {
        for input in 0..=u8::MAX {
            let next_state = (
                dfa1.next_state(current_state.0, input),
                dfa2.next_state(current_state.1, input),
            );
            if dfa1.is_match_state(next_state.0) && dfa2.is_match_state(next_state.1) {
                return true;
            }
            if !visited_states.contains(&next_state) {
                visited_states.insert(next_state);
                to_process.push((
                    dfa1.next_state(current_state.0, input),
                    dfa2.next_state(current_state.1, input),
                ));
            }
        }
    }

    false
}

