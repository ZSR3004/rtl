use crate::{
    common::*,
    runtime::{machine::Machine, machine_map::MachineMap},
    syntax::exp::Exp,
};

/// Represents a value.
///
/// Values describe what expressions represent (or lack thereof) in the memory
/// of the program. For example, a while loop cannot be placed in memory, so
/// it cannot be a value. However, a number is fair game to be in memory and
/// it can be an expression in the program , so we allow Nums to be values and
/// expressions.
#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    /// Num(n): Represents the integer value n.
    Num(i64),

    /// Unit: Represents an expression with no type. We would expect this not
    /// to appear in memory.
    Unit,

    /// Loc(a): Represents a location in memory at location a.
    Loc(usize),

    /// Struct(S, [(n1, v1), ..., (ni, vi)]): The value that a structure has
    /// in memory.
    ///
    /// S is the name of the structure. [(n1, v1), ..., (ni, vi)] represents
    /// the fields where nk is the name of the kth field and vk is the value of
    /// that field.
    Struct(Name, Vec<(Name, Box<Value>)>),

    /// Closure(params, body, env): Represents a closure with a body of body
    /// and env.
    Closure(Vec<Name>, Box<Value>, MachineMap<Value>),
}
