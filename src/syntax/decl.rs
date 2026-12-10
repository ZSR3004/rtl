use crate::common::*;
use crate::syntax::{exp::Exp, typ::Typ};

#[derive(Clone, Debug)]
pub enum Decl {
    FuncDecl(Name, Vec<(Name, Typ)>, Box<Exp>),
    StructDecl(Name, Vec<(Name,Typ)>),
}
