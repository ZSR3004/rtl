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

        Exp::Call(f, args) => {
            let decl = m.get_decls(String::from(f)).map(|x| x.clone());
            match decl {
                Some(FuncDecl(_, declared_args, body)) => {
                    if args.len() != declared_args.len() {
                        todo!();
                    }

                    let vs: Vec<Value> = args.iter().map(|arg| evaluate(m, arg)).collect();

                    m.push_env();
                    for (v, (an, _)) in vs.iter().zip(declared_args.iter()) {
                        let a = m.insert_env(an.into(), v.clone()).unwrap();
                        m.insert_mem(a, v.clone());
                    }

                    let final_v = evaluate(m, &body);

                    m.pop_env();
                    final_v
                }
                _ => todo!(),
            }
        }

        Exp::Struct(s, fs) => {
            let decl = m.get_decls(String::from(s)).map(|x| x.clone());
            match decl {
                Some(StructDecl(_, declared_fs)) => {
                    if declared_fs.len() != fs.len() {
                        todo!()
                    }
                    Value::Struct(
                        s.clone(),
                        declared_fs
                            .iter()
                            .zip(fs.iter())
                            .map(|((n1, ty), (n2, ei))| {
                                let value = evaluate(m, ei);
                                if n1 == n2 {
                                    (n1.clone(), Box::new(value))
                                } else {
                                    todo!()
                                }
                            })
                            .collect(),
                    )
                }
                _ => todo!(),
            }
        }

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
            Value::Closure(params.clone(), body.clone(), m.clone())
        }

        Exp::Apply(args, f) => match evaluate(m, f) {
            Value::Closure(params, body, mut closed_m) => {
                if args.len() != params.len() {
                    panic!();
                }

                let vs: Vec<Value> = args.iter().map(|arg| evaluate(m, arg)).collect();

                for (v, n) in vs.iter().zip(params.iter()) {
                    let a = closed_m.insert_env(n.into(), v.clone()).unwrap();
                    closed_m.insert_mem(a, v.clone());
                }

                let final_v = evaluate(&mut closed_m, &body);

                final_v
            }
            _ => panic!("expected closure"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{common::Name, syntax::typ::*};

    fn generate_test(opt_m: Option<Machine>, e: &Exp, expected_result: Value) {
        let mut m = opt_m.unwrap_or_else(Machine::new);

        let result = evaluate(&mut m, e);

        assert_eq!(result, expected_result);
    }

    #[test]
    fn test_num() {
        let e = Box::new(Exp::Num(1));
        generate_test(None, &e, Value::Num(1));
    }

    #[test]
    fn test_plus() {
        let e = Exp::Plus(Box::new(Exp::Num(1)), Box::new(Exp::Num(1)));
        generate_test(None, &e, Value::Num(2));
    }

    #[test]
    fn test_get() {
        let mut m = Machine::new();

        let loc = m.insert_env("x".into(), Value::Num(13)).unwrap();
        m.insert_mem(loc, Value::Num(13));

        let e = Exp::Get(Box::new(Exp::Var("x".into())));

        generate_test(Some(m), &e, Value::Num(13));
    }

    #[test]
    fn test_plus_variables() {
        let mut m = Machine::new();

        let a1 = m.insert_env("x".into(), Value::Num(10)).unwrap();
        m.insert_mem(a1, Value::Num(10));

        let a2 = m.insert_env("y".into(), Value::Num(20)).unwrap();
        m.insert_mem(a2, Value::Num(20));

        let e = Exp::Plus(
            Box::new(Exp::Get(Box::new(Exp::Var("x".into())))),
            Box::new(Exp::Get(Box::new(Exp::Var("y".into())))),
        );

        generate_test(Some(m), &e, Value::Num(30));
    }

    #[test]
    fn test_if_true() {
        let e = Exp::If(
            Box::new(Exp::Num(1)),
            Box::new(Exp::Plus(
                Box::new(Exp::Plus(Box::new(Exp::Num(1)), Box::new(Exp::Num(2)))),
                Box::new(Exp::Num(3)),
            )),
            Box::new(Exp::Num(12)),
        );
        generate_test(None, &e, Value::Num(12));
    }

    #[test]
    fn test_if_false() {
        let e = Exp::If(
            Box::new(Exp::Num(0)),
            Box::new(Exp::Plus(
                Box::new(Exp::Plus(Box::new(Exp::Num(1)), Box::new(Exp::Num(2)))),
                Box::new(Exp::Num(3)),
            )),
            Box::new(Exp::Num(12)),
        );
        generate_test(None, &e, Value::Num(6));
    }

    #[test]
    fn test_nested_let() {
        let e = Exp::Let(
            Box::new(Exp::Num(1)),
            "x".into(),
            Box::new(Exp::Let(
                Box::new(Exp::Num(2)),
                "y".into(),
                Box::new(Exp::Plus(
                    Box::new(Exp::Get(Box::new(Exp::Var("x".into())))),
                    Box::new(Exp::Get(Box::new(Exp::Var("y".into())))),
                )),
            )),
        );
        generate_test(None, &e, Value::Num(3));
    }

    #[test]
    #[should_panic]
    fn test_let_scope() {
        let e = Exp::Sequence(
            Box::new(Exp::Let(
                Box::new(Exp::Num(1)),
                "x".into(),
                Box::new(Exp::Triv),
            )),
            Box::new(Exp::Var("x".into())),
        );
        generate_test(None, &e, Value::Num(1));
    }

    #[test]
    fn test_function_call() {
        let mut m = Machine::new();

        let loc = m.insert_env("x".into(), Value::Num(3)).unwrap();
        m.insert_mem(loc, Value::Num(3));

        let decl = FuncDecl(
            "add_two".into(),
            vec![("y".into(), Typ::Int)],
            Box::new(Exp::Plus(
                Box::new(Exp::Get(Box::new(Exp::Var("y".into())))),
                Box::new(Exp::Num(2)),
            )),
        );

        m.insert_decls("add_two".into(), decl);

        let e = Exp::Call(
            "add_two".into(),
            vec![Box::new(Exp::Get(Box::new(Exp::Var("x".into()))))],
        );

        generate_test(Some(m), &e, Value::Num(5));
    }

    #[test]
    fn test_struct() {
        let mut m = Machine::new();

        let decl = StructDecl(
            "Pair".into(),
            vec![("x".into(), Typ::Int), ("y".into(), Typ::Int)],
        );

        m.insert_decls("Pair".into(), decl);

        let exists_check = m.get_decls("Pair".into());
        assert_eq!(
            exists_check,
            Some(&StructDecl(
                "Pair".into(),
                vec![("x".into(), Typ::Int), ("y".into(), Typ::Int),],
            ))
        );

        let e = Exp::Struct(
            "Pair".into(),
            vec![
                ("x".into(), Box::new(Exp::Num(10))),
                ("y".into(), Box::new(Exp::Num(20))),
            ],
        );

        let result = evaluate(&mut m, &e);

        let fields = match result {
            Value::Struct(_, fields) => fields,
            _ => panic!("Expected a struct"),
        };

        assert_eq!(*fields[0].1, Value::Num(10));
        assert_eq!(*fields[1].1, Value::Num(20));
    }

    fn test_struct_offset() {
        let mut m = Machine::new();

        let decl = StructDecl(
            "Pair".into(),
            vec![("x".into(), Typ::Int), ("y".into(), Typ::Int)],
        );

        m.insert_decls("Pair".into(), decl);

        let exists_check = m.get_decls("Pair".into());
        assert_eq!(
            exists_check,
            Some(&StructDecl(
                "Pair".into(),
                vec![("x".into(), Typ::Int), ("y".into(), Typ::Int),],
            ))
        );

        let e1 = Exp::Let(
            Box::new(Exp::Struct(
                "Pair".into(),
                vec![
                    ("x".into(), Box::new(Exp::Num(10))),
                    ("y".into(), Box::new(Exp::Num(20))),
                ],
            )),
            "p".into(),
            Box::new(Exp::ProjectField(
                Box::new(Exp::Var("p".into())),
                "x".into(),
            )),
        );

        let e2 = Exp::Let(
            Box::new(Exp::Struct(
                "Pair".into(),
                vec![
                    ("x".into(), Box::new(Exp::Num(10))),
                    ("y".into(), Box::new(Exp::Num(20))),
                ],
            )),
            "p".into(),
            Box::new(Exp::ProjectField(
                Box::new(Exp::Var("p".into())),
                "y".into(),
            )),
        );

        let result1 = evaluate(&mut m, &e1);
        let result2 = evaluate(&mut m, &e2);

        assert_eq!(result1, Value::Num(10));
        assert_eq!(result2, Value::Num(20));
    }

    #[test]
    fn test_struct_decl2() {
        let mut m = Machine::new();

        let decl = StructDecl(
            "Pair".into(),
            vec![("x".into(), Typ::Int), ("y".into(), Typ::Int)],
        );

        m.insert_decls("Pair".into(), decl);

        let result = m.get_decls("Pair".into());

        assert_eq!(
            result,
            Some(&StructDecl(
                "Pair".into(),
                vec![("x".into(), Typ::Int), ("y".into(), Typ::Int),],
            ))
        );
    }

    fn create_simple_closure() -> (Machine, Exp, (usize, Vec<Name>, Box<Exp>)) {
        let mut m = Machine::new();

        let loc = m.insert_env("x".into(), Value::Num(10)).unwrap();
        m.insert_mem(loc, Value::Num(10));

        let params = vec!["y".into()];

        let body = Box::new(Exp::Plus(
            Box::new(Exp::Get(Box::new(Exp::Var("x".into())))),
            Box::new(Exp::Get(Box::new(Exp::Var("y".into())))),
        ));

        let e = Exp::Closure(params.clone(), body.clone());

        (m, e, (loc, params, body))
    }

    #[test]
    fn test_closure() {
        let (mut m, e, (_, params, body)) = create_simple_closure();

        let result = evaluate(&mut m, &e);

        match result {
            Value::Closure(p, b, closed_m) => {
                assert_eq!(p, params);
                assert_eq!(*b, *body);
                assert_eq!(closed_m, m.clone());
            }
            _ => panic!("closure disappeared..."),
        }
    }

    #[test]
    fn test_apply_closure() {
        let (mut m, closure, _) = create_simple_closure();

        let e = Exp::Let(
            Box::new(closure),
            "f".into(),
            Box::new(Exp::Apply(
                vec![Box::new(Exp::Num(20))],
                Box::new(Exp::Get(Box::new(Exp::Var("f".into())))),
            )),
        );

        let result = evaluate(&mut m, &e);

        assert_eq!(result, Value::Num(30));
    }

    #[test]
    fn test_closure_static_scope() {
        let (mut m, closure, _) = create_simple_closure();

        let e = Exp::Let(
            Box::new(closure),
            "f".into(),
            Box::new(Exp::Sequence(
                Box::new(Exp::Set(
                    Box::new(Exp::Var("x".into())),
                    Box::new(Exp::Num(100)),
                )),
                Box::new(Exp::Apply(
                    vec![Box::new(Exp::Num(20))],
                    Box::new(Exp::Get(Box::new(Exp::Var("f".into())))),
                )),
            )),
        );

        let result = evaluate(&mut m, &e);

        assert_eq!(result, Value::Num(30));
    }
}
