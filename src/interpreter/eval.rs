use crate::{
    runtime::{machine::Machine, value::Value},
    syntax::{exp::Exp},
};

/// Main interpretation function. Evaluates the code given by the expression e.
///
/// ## Arguments
///
/// - `m`: The machine state.
/// - `e`: The expression representing the entire code.
///
/// ## Returns
///
/// - Value: The value of the expression v.
pub fn evaluate_program(m : &mut Machine, e: &Exp) -> Value {
    todo!();
}
