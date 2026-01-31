#![allow(unused)]

enum Symbol {
    Name(String),
    And(Symbol)
}

use std::{
    collections::{BTreeSet, HashSet},
    hash::Hash,
};

trait Status: Eq + Hash + PartialEq {
    fn status(&self) -> Option<bool>;
}

#[derive(Eq, Hash, PartialEq)]
struct Symbol {
    name: String,
    status: Option<bool>,
}

impl Symbol {
    fn new(name: String) -> Self {
        Self { name, status: None }
    }
}

impl Status for Symbol {
    fn status(&self) -> Option<bool> {
        self.status
    }
}

#[derive(Eq, Hash, PartialEq)]
struct And<'a, S: Status> {
    symbols: Vec<&'a S>,
}

impl<'a, S: Status> And<'a, S> {
    fn new(symbols: Vec<&'a S>) -> Self {
        And { symbols }
    }

    fn add(&mut self, symbol: &'a S) {
        self.symbols.push(symbol);
    }

    fn print(&self) {
        match self.status() {
            Some(b) => println!("Status: {b}"),
            None => println!("Status: Unknown"),
        }
    }
}

impl<S: Status> Status for And<'_, S> {
    fn status(&self) -> Option<bool> {
        for symbol in &self.symbols {
            if symbol.status().is_none() {
                return None;
            } else if !symbol.status().unwrap() {
                return Some(false);
            }
        }

        Some(true)
    }
}

struct Or {
    symbols: Vec<Symbol>,
}

struct Nand {
    symbols: Vec<Symbol>,
}

struct Not {
    symbols: Vec<Symbol>,
}

fn main() {
    let mut a = Symbol::new("A".to_string());
    let mut b = Symbol::new("B".to_string());
    let mut c = Symbol::new("C".to_string());
    let mut d = Symbol::new("D".to_string());
    let mut e = Symbol::new("E".to_string());
    let mut f = Symbol::new("F".to_string());
    a.status = Some(true);
    b.status = Some(true);
    c.status = Some(true);
    d.status = Some(true);

    e.status = Some(true);
    f.status = Some(true);
    let mut and = And::new(vec![&a, &b, &c]);
    and.add(&a);
    // let and = And::new(HashSet::new(![And::new(vec![a, b, c, d]), And::new(vec![e, f])]);
    and.print();
}
