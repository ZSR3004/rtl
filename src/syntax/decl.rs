use crate::common::*;
use crate::syntax::{exp::Exp, typ::Typ};

/// Function and structure declarations.
///
/// Declarations are pieces of code that define reusable expressions, namely
/// function and structures.
#[derive(Clone, PartialEq, Debug)]
pub enum Decl {
    /// FuncDecl(f,[(n1, t1), ..., (ni, ti)],B): Function declaration.
    ///
    /// f is the name of the function, [(n1, t1), ..., (ni, ti)] represents
    /// the list of parameters and types where nk is the kth parameter and tk
    /// is the nth parameters type. B is a reference to the reusable code that
    /// makes up the body of the function.
    FuncDecl(Name, Vec<(Name, Typ)>, Box<Exp>),

    /// StructDecl(S,[(n1, t1), ..., (ni, ti)]): Structure declaration.
    ///
    /// S is the name of the structure. [(n1, t1), ..., (ni, ti)] represents
    /// the fields where nk is the name of the kth field and tk is the type of
    /// that field.
    ///
    /// We will enforce that a structure is not recursive, but it may have a
    /// reference to a structure of the same type.
    StructDecl(Name, Vec<(Name, Typ)>),
}
