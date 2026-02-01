use std::{
    collections::{HashMap, HashSet},
    ops::BitAnd,
};

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
enum Symbol {
    A,
    B,
    C,
}

enum Knowledge {
    Constant(Symbol),
    Not(Box<Knowledge>),
    And(Vec<Knowledge>),
    Or(Vec<Knowledge>),
}

impl Knowledge {
    fn status(&self, model: &HashMap<Symbol, bool>) -> Option<bool> {
        match self {
            Knowledge::And(symbols) => Knowledge::and_status(symbols, model),
            Knowledge::Or(symbols) => Knowledge::or_status(symbols, model),
            Knowledge::Not(s) => Knowledge::not_status(s, model),
            Knowledge::Constant(s) => model.get(s).copied(),
        }
    }
    fn and_status(symbols: &[Knowledge], model: &HashMap<Symbol, bool>) -> Option<bool> {
        for symbol in symbols {
            if symbol.status(model).is_none() {
                return None;
            } else if !symbol.status(model).unwrap() {
                return Some(false);
            }
        }

        Some(true)
    }

    fn or_status(symbols: &[Knowledge], model: &HashMap<Symbol, bool>) -> Option<bool> {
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
            Knowledge::And(symbols) | Knowledge::Or(symbols) => symbols
                .iter()
                .flat_map(|s| s.get_symbols().into_iter())
                .map(|s| s.to_owned())
                .collect(),
            Knowledge::Not(symbol) => symbol.get_symbols(),
            Knowledge::Constant(symbol) => {
                let mut set = HashSet::new();
                set.insert(*symbol);
                set
            }
        }
    }

    fn not_status(symbol: &Knowledge, model: &HashMap<Symbol, bool>) -> Option<bool> {
        symbol.status(model).map(|s| !s)
    }

    fn print(&self, model: &HashMap<Symbol, bool>) {
        match self.status(model) {
            Some(b) => println!("Status: {b}"),
            None => println!("Status: Unknown"),
        }
    }
}

macro_rules! and {
    ( $( $x:expr ),*) => {
        {
            let mut temp_vec = Vec::new();
        $ (
            temp_vec.push($x);
        )*
        Knowledge::And(temp_vec)
        }
    };
}

macro_rules! or {
    ( $( $x:expr ),*) => {
        {
            let mut temp_vec = Vec::new();
        $ (
            temp_vec.push($x);
        )*
        Knowledge::Or(temp_vec)
        }
    };
}

macro_rules! not {
    ( $x:expr ) => {
        Knowledge::Not(Box::new($x))
    };
}

macro_rules! and {
    ( $( $x:expr ),*) => {
        {
            let mut temp_vec = Vec::new();
        $ (
            temp_vec.push($x);
        )*
        Knowledge::And(temp_vec)
        }
    };
}

macro_rules! symbol {
    ( $x:ident ) => {
        Knowledge::Constant(Symbol::$x)
    };
}

fn main() {
    let mut model = HashMap::new();
    model.insert(Symbol::A, true);
    model.insert(Symbol::B, true);
    model.insert(Symbol::C, true);

    let knowledge = and![
        symbol!(A),
        symbol!(B),
        symbol!(C),
        or![not![symbol!(C)], not![symbol!(B)]]
    ];

    knowledge.print(&model);
    println!("{:?}", knowledge.get_symbols());
    // let mut or = Knowledge::or(vec![a, b, c, d]);
    // or.print();
}
