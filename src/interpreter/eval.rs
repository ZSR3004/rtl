use crate::{
    runtime::{machine::Machine, value::Value},
    syntax::{exp::Exp,exp::Exp::*},
};

/// Evaluates an expression according to the language's operational semantics.
///
/// Evaluation may modify the machine state, including its memory and
/// environment.
///
/// ## Arguments
///
/// - `m`: The mutable machine state used during evaluation.
/// - `e`: The expression to evaluate.
///
/// ## Returns
///
/// - `Value`: The value resulting from evaluating the expression.
///
/// ## Examples
///
/// ```
/// let mut machine = Machine::new();
///
/// // 2 + 3
/// let exp = Exp::Plus(
///     Box::new(Exp::Num(2)),
///     Box::new(Exp::Num(3)),
/// );
///
/// let result = evaluate_program(&mut machine, &exp);
/// assert_eq!(result, Value::Num(5));
/// ```
///
/// ```
/// let mut machine = Machine::new();
///
/// // let x = 10 in x + 5
/// let exp = Exp::Let(
///     Box::new(Exp::Num(10)),
///     "x".to_string(),
///     Box::new(Exp::Plus(
///         Box::new(Exp::Var("x".to_string())),
///         Box::new(Exp::Num(5)),
///     )),
/// );
///
/// let result = evaluate_program(&mut machine, &exp);
/// assert_eq!(result, Value::Num(15));
/// ```
pub fn evaluate(m : &mut Machine, e: &Exp) -> Value {

    match e {
        Var(x) => todo!(),
        Triv => todo!(),
        Num(n) => todo!(),
        Loc(a) => todo!(),
        Set(e1, e2) => todo!(),
        Get(e) => todo!(),
        New(e) => todo!(),
        Let(e1, x, e2) => todo!(),
        Plus(e1, e2) => todo!(),
        Sequence(e1, e2) => todo!(),
        If(e, e1, e2) => todo!(),
        While(e, e1) => todo!(),
        Call(f, args) => todo!(),
        Struct(s, fields) => todo!(),
        ProjectField(e, n) => todo!(),
        Closure(params, body) => todo!(),
        Apply(args, f) => todo!(),
    }

}
