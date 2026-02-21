use std::collections::HashMap;

pub type State = usize;

#[derive(Debug, Clone)]
pub struct Dfsm {
    start: State,
    accept: Vec<bool>,
    trans: Vec<HashMap<u8, State>>,
}

impl Dfsm {
    pub fn new(num_states: usize, start: State) -> Self {
        assert!(num_states > 0, "num_states must be > 0");
        assert!(start < num_states, "start state out of range");
        let mut trans = Vec::with_capacity(num_states);
        trans.resize_with(num_states, HashMap::new);
        Self { start, accept: vec![false; num_states], trans }
    }

    pub fn add_accept(&mut self, s: State) {
        assert!(s < self.accept.len(), "accept state out of range");
        self.accept[s] = true;
    }

    pub fn add_transition(&mut self, s: State, b: u8, to: State) {
        assert!(s < self.trans.len() && to < self.trans.len(), "state out of range");
        self.trans[s].insert(b, to);
    }

    pub fn accepts(&self, input: &[u8]) -> bool {
        let mut s = self.start;
        for &byte in input {
            match self.trans[s].get(&byte) {
                Some(&next) => s = next,
                None => return false,
            }
        }
        self.accept[s]
    }
}