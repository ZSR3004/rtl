use crate::common::*;

#[derive(Clone, PartialEq, Debug)]
pub enum Typ {
    Unit,
    Int,
    Pointer(Box<Typ>),
    Arrow(Box<Typ>, Box<Typ>),
    StructTyp(Name),
}
