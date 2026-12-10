use crate::{common::*, runtime::environment::Environment, syntax::exp::Exp};

#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    Int(i64),
    Unit,
    Loc(usize),
    Struct(Name,Vec<(Name,Value)>),
    Closure(Vec<Name>, Box<Exp>, Environment)
}
