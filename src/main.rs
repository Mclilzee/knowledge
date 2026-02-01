#![allow(unused)]

use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
enum Symbol {
    Hagrid,
    Harry,
    Rain,
}

impl Symbol {
    fn status(&self, model: &HashMap<Symbol, bool>) -> Option<bool> {
        model.get(self).copied()
    }
}

enum Logic {
    Constant(Symbol),
    Not(Box<Logic>),
    And(Vec<Logic>),
    Or(Vec<Logic>),
}

impl Logic {
    fn status(&self, model: &HashMap<Symbol, bool>) -> Option<bool> {
        match self {
            Logic::And(symbols) => Logic::and_status(symbols, model),
            Logic::Or(symbols) => Logic::or_status(symbols, model),
            Logic::Not(s) => Logic::not_status(s, model),
            Logic::Constant(s) => model.get(s).copied(),
            _ => todo!(),
        }
    }
    fn and(symbols: Vec<Logic>) -> Self {
        Self::And(symbols)
    }

    fn or(symbols: Vec<Logic>) -> Self {
        Self::Or(symbols)
    }

    fn not(symbol: Logic) -> Self {
        Self::Not(Box::new(symbol))
    }

    fn and_status(symbols: &[Logic], model: &HashMap<Symbol, bool>) -> Option<bool> {
        for symbol in symbols {
            if symbol.status(model).is_none() {
                return None;
            } else if !symbol.status(model).unwrap() {
                return Some(false);
            }
        }

        Some(true)
    }

    fn or_status(symbols: &[Logic], model: &HashMap<Symbol, bool>) -> Option<bool> {
        let mut status = Some(false);
        for symbol in symbols {
            match symbol.status(model) {
                Some(b) => {
                    if b {
                        return Some(true);
                    }
                }
                None => status = None,
            }
        }

        status
    }

    fn get_symbols(&self) -> HashSet<Symbol> {
        match self {
            Logic::And(symbols) => symbols
                .iter()
                .flat_map(|s| s.get_symbols().into_iter())
                .map(|s| s.to_owned())
                .collect(),
            Logic::Constant(symbol) => {
                let mut set = HashSet::new();
                set.insert(*symbol);
                set
            }
            _ => todo!(),
        }
    }

    fn not_status(symbol: &Logic, model: &HashMap<Symbol, bool>) -> Option<bool> {
        if let Some(s) = symbol.status(model) {
            Some(!s)
        } else {
            None
        }
    }

    fn print(&self, model: &HashMap<Symbol, bool>) {
        match self.status(model) {
            Some(b) => println!("Status: {b}"),
            None => println!("Status: Unknown"),
        }
    }
}

fn main() {
    let mut model = HashMap::new();
    let and = Logic::and(vec![
        Logic::Constant(Symbol::Hagrid),
        Logic::Constant(Symbol::Harry),
    ]);
    model.insert(Symbol::Hagrid, false);
    model.insert(Symbol::Harry, false);
    and.print(&model);
    println!("{:?}", and.get_symbols());
    // let mut or = Logic::or(vec![a, b, c, d]);
    // or.print();
}
