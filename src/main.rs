#![allow(unused)]

enum Symbol {
    Constant(String, Option<bool>),
    Not(Box<Symbol>),
    And(Vec<Symbol>),
}

impl Symbol {
    fn constant(name: String, status: Option<bool>) -> Self {
        Self::Constant(name, status)
    }

    fn and(symbols: Vec<Symbol>) -> Self {
        Self::And(symbols)
    }

    fn status(&self) -> Option<bool> {
        match self {
            Symbol::And(symbols) => Symbol::and_status(symbols),
            Symbol::Constant(_, b) => b.clone(),
            _ => todo!(),
        }
    }

    fn and_status(symbols: &[Symbol]) -> Option<bool> {
        for symbol in symbols {
            if symbol.status().is_none() {
                return None;
            } else if !symbol.status().unwrap() {
                return Some(false);
            }
        }

        Some(true)
    }

    fn print(&self) {
        match self.status() {
            Some(b) => println!("Status: {b}"),
            None => println!("Status: Unknown"),
        }
    }
}

fn main() {
    let mut a = Symbol::constant("A".to_string(), Some(true));
    let mut b = Symbol::constant("B".to_string(), Some(true));
    let mut c = Symbol::constant("C".to_string(), Some(true));
    let mut d = Symbol::constant("D".to_string(), Some(true));
    let and = Symbol::and(vec![a, b, c, d]);
    and.print();
}
