use crate::common::*;

/// Expressions in the RTL language.
///
/// Expressions describe computations that evaluate to values, potentially 
/// modifying the program's memory.
#[derive(Clone, PartialEq, Debug)]
pub enum Exp {
    /// Var(x): A reference to the variable named x.
    Var(String),

    /// Triv: The trivial value.
    Triv,

    /// Num(n): An integer literal representing the i64 value n.
    Num(i64),

    /// Loc(a): A memory location with address a.
    Loc(usize),

    /// Set(e1, e2): Evaluates e1 to a memory location Loc(a), then evaluates 
    /// e2 and stores its resulting value at location a. Returns the value 
    /// produced by the assignment.
    Set(Box<Exp>, Box<Exp>),

    /// Get(e): Evaluates e to a memory location Loc(a), then retrieves and 
    /// returns the value stored at location a.
    Get(Box<Exp>),

    /// New(e): Evaluates e, allocates enough memory to store its resulting 
    /// value, and returns the location of the allocation.
    New(Box<Exp>),

    /// Let(e1, x, e2): Evaluates e1 and binds its resulting value to the 
    /// variable x. Then evaluates e2 in an environment extended with this 
    /// binding.
    Let(Box<Exp>, String, Box<Exp>),

    /// Plus(e1, e2): Evaluates e1 and e2 to integer values Num(n1) and 
    /// Num(n2), respectively, and returns Num(n1 + n2).
    Plus(Box<Exp>, Box<Exp>),

    /// Sequence(e1, e2): Evaluates e1, discards its resulting value, and then 
    /// evaluates e2. Returns the value produced by e2.
    Sequence(Box<Exp>, Box<Exp>),

    /// If(e, e1, e2): Evaluates e to an integer. If the result is Num(0), 
    /// evaluates e2; otherwise, evaluates e1. Returns the value produced by 
    /// the selected branch.
    If(Box<Exp>, Box<Exp>, Box<Exp>),

    /// While(e, e1): Repeatedly evaluates e1 while e evaluates to a nonzero 
    /// integer. Terminates when e evaluates to Num(0).
    While(Box<Exp>, Box<Exp>),

    /// Call(f, [e1, ..., ei]): Calls the function named f with arguments 
    /// e1, ..., ei, evaluated in the current environment.
    Call(Name, Vec<Box<Exp>>),

    /// Struct(S, [(n1, e1), ..., (ni, ei)]): Constructs an instance of 
    /// structure S, initializing each field nk with the value obtained by 
    /// evaluating ek.
    Struct(Name, Vec<(Name, Box<Exp>)>),

    /// ProjectField(e, n): Evaluates e to a structure value and retrieves the 
    /// value associated with the field named n.
    ProjectField(Box<Exp>, Name),

    /// Closure(params, body): Constructs a closure with the given parameters 
    /// and function body.
    Closure(Vec<Exp>, Box<Exp>),

    /// Apply(args, f): Evaluates f to a function value and applies it to the 
    /// arguments args.
    Apply(Vec<Box<Exp>>, Box<Exp>),
}

