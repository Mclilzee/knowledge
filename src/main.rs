#![allow(unused)]

use std::{
    collections::{HashMap, HashSet},
    iter,
};

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
enum Symbol {
    Rain,
    Hagrid,
    Dumbledore,
    Mustard,
    Plum,
    Scarlet,
    Ballroom,
    Kitchen,
    Library,
    Knife,
    Revolver,
    Wrench,
}

enum Knowledge {
    Constant(Symbol),
    Not(Box<Knowledge>),
    And(Vec<Knowledge>),
    Or(Vec<Knowledge>),
    Implication(Box<Knowledge>, Box<Knowledge>),
    Biconditional(Box<Knowledge>, Box<Knowledge>),
}

impl Knowledge {
    fn sym(symbol: Symbol) -> Self {
        Knowledge::Constant(symbol)
    }

    fn status(&self, model: &HashMap<Symbol, bool>) -> Result<bool, String> {
        match self {
            Knowledge::And(symbols) => Knowledge::and_status(symbols, model),
            Knowledge::Or(symbols) => Knowledge::or_status(symbols, model),
            Knowledge::Not(s) => Knowledge::not_status(s, model),
            Knowledge::Implication(a, b) => Knowledge::implication_status(a, b, model),
            Knowledge::Biconditional(a, b) => Knowledge::biconditional_status(a, b, model),
            Knowledge::Constant(s) => match model.get(s) {
                Some(b) => Ok(*b),
                None => Err(format!("Symbol {s:?}, is not in the model")),
            },
        }
    }

    fn implication_status(
        a: &Knowledge,
        b: &Knowledge,
        model: &HashMap<Symbol, bool>,
    ) -> Result<bool, String> {
        if a.status(model)? {
            b.status(model)
        } else {
            Ok(true)
        }
    }

    fn biconditional_status(
        a: &Knowledge,
        b: &Knowledge,
        model: &HashMap<Symbol, bool>,
    ) -> Result<bool, String> {
        if a.status(model)? {
            b.status(model)
        } else {
            Ok(!b.status(model)?)
        }
    }

    fn and_status(symbols: &[Knowledge], model: &HashMap<Symbol, bool>) -> Result<bool, String> {
        for symbol in symbols {
            if !symbol.status(model)? {
                return Ok(false);
            }
        }

        Ok(true)
    }

    fn or_status(symbols: &[Knowledge], model: &HashMap<Symbol, bool>) -> Result<bool, String> {
        for symbol in symbols {
            if symbol.status(model)? {
                return Ok(true);
            }
        }

        Ok(false)
    }

    fn get_symbols(&self) -> HashSet<Symbol> {
        match self {
            Knowledge::And(symbols) | Knowledge::Or(symbols) => symbols
                .iter()
                .flat_map(|s| s.get_symbols().into_iter())
                .map(|s| s.to_owned())
                .collect(),
            Knowledge::Not(symbol) => symbol.get_symbols(),
            Knowledge::Implication(a, b) | Knowledge::Biconditional(a, b) => {
                iter::chain(a.get_symbols().iter(), b.get_symbols().iter())
                    .map(|s| s.to_owned())
                    .collect()
            }
            Knowledge::Constant(symbol) => {
                let mut set = HashSet::new();
                set.insert(*symbol);
                set
            }
        }
    }

    fn not_status(symbol: &Knowledge, model: &HashMap<Symbol, bool>) -> Result<bool, String> {
        symbol.status(model).map(|s| !s)
    }

    fn check(&self, query: &Knowledge) -> Result<bool, String> {
        let mut symbols = self.get_symbols().iter().map(|s| s.to_owned()).collect();
        let model = HashMap::new();
        self.check_all(model, &query, &mut symbols)
    }

    fn check_all(
        &self,
        model: HashMap<Symbol, bool>,
        query: &Knowledge,
        mut symbols: &mut Vec<Symbol>,
    ) -> Result<bool, String> {
        if symbols.is_empty() {
            if self.status(&model)? {
                return query.status(&model);
            } else {
                return Ok(true);
            }
        }

        let symbol = symbols.pop().expect("We return if vec is empty");

        let mut false_model = model.clone();
        false_model.insert(symbol, false);

        let mut true_model = model.clone();
        true_model.insert(symbol, true);

        Ok(self.check_all(false_model, query, &mut symbols.clone())?
            && self.check_all(true_model, query, &mut symbols)?)
    }

    fn print(&self, model: &HashMap<Symbol, bool>) {
        match self.status(model) {
            Ok(b) => println!("Status: {b}"),
            Err(e) => println!("{e:?}"),
        }
    }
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
            let mut temp_vec = vec![];
        $ (
            temp_vec.push($x);
        )*
        Knowledge::And(temp_vec)
        }
    };
}

macro_rules! implication {
    ( $x:expr, $y:expr ) => {
        Knowledge::Implication(Box::new($x), Box::new($y))
    };
}

macro_rules! biconditional {
    ( $x:expr, $y:expr ) => {
        Knowledge::Biconditional(Box::new($x), Box::new($y))
    };
}

macro_rules! sym {
    ( $x:ident ) => {
        Knowledge::Constant(Symbol::$x)
    };
}

fn main() {
    // let knowledge = and!(
    //     implication!(not!(sym!(Rain)), sym!(Hagrid)),
    //     or!(sym!(Hagrid), sym!(Dumbledore)),
    //     not!(and!(sym!(Hagrid), sym!(Dumbledore))),
    //     sym!(Dumbledore)
    // );

    let knowledge = and!(
        or!(sym!(Mustard), sym!(Plum), sym!(Scarlet)),
        or!(sym!(Ballroom), sym!(Kitchen), sym!(Library)),
        or!(sym!(Knife), sym!(Revolver), sym!(Wrench)),
        not!(sym!(Mustard)),
        not!(sym!(Kitchen)),
        not!(sym!(Revolver)),
        or!(not!(sym!(Scarlet)), not!(sym!(Library)), not!(sym!(Wrench))),
        not!(sym!(Plum)),
        not!(sym!(Ballroom))
    );
    print_game(&knowledge);
}

fn print_game(knowledge: &Knowledge) -> Result<(), String> {
    for symbol in knowledge.get_symbols() {
        if knowledge.check(&Knowledge::sym(symbol))? {
            println!("{symbol:?}: YES");
        } else if !knowledge.check(&not!(Knowledge::sym(symbol)))? {
            println!("{symbol:?}: MAYBE");
        }
    }

    Ok(())
}
