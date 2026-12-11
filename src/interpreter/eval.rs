use crate::{
    interpreter::eval, runtime::{machine::Machine, value::Value}, syntax::exp::Exp,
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
        Exp::Var(x) => {
            let loc = m.get_env(x.to_string()).unwrap();
            Value::Loc(loc)
        }

        Exp::Triv => {Value::Unit}

        Exp::Num(n) => {Value::Num(*n)}

        Exp::Loc(a) => {Value::Loc(*a)}

        Exp::Set(e1, e2) => {
            match evaluate(m,e1) {
                Value::Loc(a) => {
                    let v2 = evaluate(m,e2);
                    m.insert_mem(a,v2.clone());
                    v2
                }
                _ => todo!(),
            }
        }

        Exp::Get(e) => {
            match evaluate(m,e) {
                Value::Loc(a) => m.get_mem(a).unwrap().clone(),
                _ => todo!(),
            }
        }

        Exp::New(e) => todo!(),

        Exp::Let(e1, x, e2) => {
            let v1 = evaluate(m, e1);

            let mut env_scoped = m.push_env().unwrap();
            let loc = m.insert_env(x.clone());

            let v2 = evaluate(m,e2);
            m.pop_env();

            v2
        }

        Exp::Plus(e1, e2) => {
            let v1 = evaluate(&mut m, e1);
            let v2 = evaluate(&mut m, e2);

            match (v1,v2) {
                (Value::Num(n), Value::Num(m)) => Value::Num(n+m),
                _ => panic!("eval::match(e)->plus: expected num")
            }
        }

        Exp::Sequence(e1, e2) => {
            let v1 = evaluate(m, e1);
            evaluate(m, e2)
        }

        Exp::If(e, e1, e2) => {
            let v = evaluate(m, e);

            match v {
                Value::Num(0) => evaluate(m, e1),
                Value::Num(_) => evaluate(m, e2),
                _ => todo!(),
            }
        }

        Exp::While(e, e1) => {
            evaluate(
                m, 
                &Exp::If(
                    e.clone(),
                    Box::new(Exp::Sequence(e1.clone(),e.clone())),
                    Box::new(Exp::Triv)
                )
            )

        }

        Exp::Call(f, args) => todo!(),

        Exp::Struct(s, fields) => todo!(),

        Exp::ProjectField(e, n) => todo!(),

        Exp::Closure(params, body) => todo!(),

        Exp::Apply(args, f) => todo!(),
    }

}
