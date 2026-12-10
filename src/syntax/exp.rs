use crate::common::*;

#[derive(Clone, PartialEq, Debug)]
pub enum Exp {

    Var(String),
    Triv,
    Num(i64),
    Loc(usize),

    Set(Box<Exp>,Box<Exp>),
    Get(Box<Exp>),
    New(Box<Exp>),
    Let(Box<Exp>,String,Box<Exp>),

    Plus(Box<Exp>,Box<Exp>),
    Sequence(Box<Exp>,Box<Exp>),
    If(Box<Exp>,Box<Exp>,Box<Exp>),
    While(Box<Exp>,Box<Exp>),
   
    Call(Name,Vec<Box<Exp>>),

    Struct(Name,Vec<(Name,Box<Exp>)>),
    ProjectField(Box<Exp>,Name),

    Closure(Vec<Exp>,Box<Exp>),
    Apply(Vec<Box<Exp>>,Box<Exp>),

}
