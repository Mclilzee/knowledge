#![allow(unused)]

enum Symbol {
    Constant(String, Option<bool>),
    Not(Box<Symbol>),
    And(Vec<Symbol>),
    Or(Vec<Symbol>),
}

impl Symbol {
    fn constant(name: String, status: Option<bool>) -> Self {
        Self::Constant(name, status)
    }

    fn and(symbols: Vec<Symbol>) -> Self {
        Self::And(symbols)
    }

    fn or(symbols: Vec<Symbol>) -> Self {
        Self::Or(symbols)
    }

    fn not(symbol: Symbol) -> Self {
        Self::Not(Box::new(symbol))
    }

    fn status(&self) -> Option<bool> {
        match self {
            Symbol::And(symbols) => Symbol::and_status(symbols),
            Symbol::Or(symbols) => Symbol::or_status(symbols),
            Symbol::Not(s) => Symbol::not_status(s),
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

    fn or_status(symbols: &[Symbol]) -> Option<bool> {
        let mut status = Some(false);
        for symbol in symbols {
            match symbol.status() {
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

    fn not_status(symbol: &Symbol) -> Option<bool> {
        if let Some(s) = symbol.status() {
            Some(!s)
        } else {
            None
        }
    }

    fn print(&self) {
        match self.status() {
            Some(b) => println!("Status: {b}"),
            None => println!("Status: Unknown"),
        }
    }
}

fn main() {
    let mut a = Symbol::constant("A".to_string(), Some(false));
    let mut b = Symbol::constant("B".to_string(), Some(false));
    let mut c = Symbol::constant("C".to_string(), Some(false));
    let mut d = Symbol::constant("D".to_string(), Some(false));
    // let and = Symbol::and(vec![a, b, c, d]);
    // and.print();
    let mut or = Symbol::or(vec![a, b, c, d]);
    or.print();
}
