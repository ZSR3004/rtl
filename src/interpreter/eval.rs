use crate::{
    runtime::{environment::Environment, memory::Memory, value::Value},
    syntax::{Program, exp::Exp},
};

/// Main interpretation function. Evaluates the code given by the expression e.
///
/// ## Arguments
///
/// - `p`: The program representing all functions and structure declarations.
/// - `env`: The environment during the program runtime. Maps variables to 
///     their location in memory.
/// - `m`: The computer memory during runtime.
/// - `e`: The expression representing the entire code.
///
/// ## Returns
///
/// - Value: The value of the expression v.
pub fn evaluate_program(p: &Program, env: &mut Environment, m: &mut Memory, e: &Exp) -> Value {
    todo!();
}
