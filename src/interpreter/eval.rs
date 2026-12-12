use crate::{
    interpreter::eval,
    runtime::{machine::Machine, value::Value},
    syntax::{
        decl::{
            self,
            Decl::{FuncDecl, StructDecl},
        },
        exp::Exp,
    },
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
pub fn evaluate(m: &mut Machine, e: &Exp) -> Value {
    match e {
        Exp::Var(x) => {
            let loc = m.get_env(x.to_string()).unwrap();
            Value::Loc(loc)
        }

        Exp::Triv => Value::Unit,

        Exp::Num(n) => Value::Num(*n),

        Exp::Loc(a) => Value::Loc(*a),

        Exp::Set(e1, e2) => match evaluate(m, e1) {
            Value::Loc(a) => {
                let v2 = evaluate(m, e2);
                m.insert_mem(a, v2.clone());
                v2
            }
            _ => todo!(),
        },

        Exp::Get(e) => match evaluate(m, e) {
            Value::Loc(a) => m.get_mem(a).unwrap().clone(),
            _ => todo!(),
        },

        Exp::New(e) => {
            let v = evaluate(m, e);
            let a = Machine::sizeof(&v);
            m.insert_mem(a, v);
            Value::Loc(a)
        }

        Exp::Let(e1, x, e2) => {
            let v1 = evaluate(m, e1);

            m.push_env();
            let loc = m.insert_env(x.clone(), v1.clone()).unwrap();
            m.insert_mem(loc, v1.clone());

            let v2 = evaluate(m, e2);
            m.pop_env();

            v2
        }

        Exp::Plus(e1, e2) => {
            let v1 = evaluate(m, e1);
            let v2 = evaluate(m, e2);

            match (v1, v2) {
                (Value::Num(n), Value::Num(m)) => Value::Num(n + m),
                _ => panic!("eval::match(e)->plus: expected num"),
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

        Exp::While(e, e1) => evaluate(
            m,
            &Exp::If(
                e.clone(),
                Box::new(Exp::Sequence(e1.clone(), e.clone())),
                Box::new(Exp::Triv),
            ),
        ),

        Exp::Call(f,args) => {
            let decl = m.get_decls(String::from(f)).map(|x| x.clone());
            match decl {
                Some(FuncDecl(_,declared_args,body)) => {
                    if args.len() != declared_args.len() {todo!();}

                    let vs : Vec<Value>  = args.iter().map(|arg| evaluate(m,arg)).collect();

                    m.push_env();
                    for (v,(an,_)) in vs.iter().zip(declared_args.iter()) {
                        m.insert_env(an.into(), v.clone()).unwrap();
                    }

                    let final_v = evaluate(m, &body);

                    m.pop_env();
                    final_v
                }
                _ => todo!(),
            }
        }

        Exp::Struct(s, fields) => {
            let decl = m.get_decls(String::from(s)).map(|x| x.clone());
            match decl {
                Some(StructDecl(_, declared_fs)) => Value::Struct(
                    s.clone(),
                    declared_fs
                        .iter()
                        .zip(fields.iter())
                        .map(|((n1, ty), (n2, ei))| {
                            let value = evaluate(m, ei);
                            if n1 == n2 {
                                (n1.clone(), Box::new(value))
                            } else {
                                todo!()
                            }
                        })
                        .collect(),
                ),
                _ => todo!(),
            }
        },

        Exp::ProjectField(e, n) => match evaluate(m, e) {
            Value::Struct(s, fs) => {
                let loc = m.get_env(s).unwrap();
                let mut offset = 0;
                for (f_name, f_val) in fs.iter() {
                    if f_name == n {
                        break;
                    }
                    offset += Machine::sizeof(&f_val);
                }

                m.get_mem(loc + offset).unwrap().clone()
            }
            _ => todo!(),
        },

        Exp::Closure(params, body) => {
            Value::Closure(params.clone(), body.clone(), m.clone_env().unwrap())
        }

        Exp::Apply(args, f) => match evaluate(m, f) {
            Value::Closure(params, body, mut env) => {
                if args.len() != params.len() {
                    panic!();
                }

                let vs: Vec<Value> = args.iter().map(|arg| evaluate(m, arg)).collect();

                let mut old_env = m.switch_envs(&mut env).unwrap();

                for (v, n) in vs.iter().zip(params.iter()) {
                    m.insert_env(n.into(), v.clone()).unwrap();
                }

                let final_v = evaluate(m, &body);
                m.switch_envs(&mut old_env).unwrap();

                final_v
            }
            _ => todo!(),
        },
    }
}
