use crate::common::*;

/// Types in the RTL language.
///
/// Types describe the kinds of values that expressions may evaluate to.
/// They are used to specify function signatures, structure fields,
/// and the types of expressions.
#[derive(Clone, PartialEq, Debug)]
pub enum Typ {
    /// Unit: The unit type, representing the trivial value.
    Unit,

    /// Int: The integer type, representing signed 64-bit integers.
    Int,

    /// Pointer(t): A pointer to a value of type t.
    Pointer(Box<Typ>),

    /// Arrow(t1, t2): A function type that accepts an argument of type t1 and 
    /// produces a result of type t2.
    Arrow(Box<Typ>, Box<Typ>),

    /// StructTyp(S): The structure type identified by the name S.
    StructTyp(Name),
}
