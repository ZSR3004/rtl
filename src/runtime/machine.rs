/// Represents the machine state during runtime execution.
use crate::{
    common::{self, RTLRuntimeError},
    runtime::{machine_map::MachineMap, memory::Memory, value::Value},
    syntax::{decl::Decl, exp::Exp, typ::Typ},
};
use std::result;

/// Type alias for runtime error result.
type RuntimeResult<T> = Result<T, common::RTLRuntimeError>;

/// Represents the machine state during runtime execution.
///
/// The Machine wraps all information such as the environment, computer memory,
/// and declaration.
///
/// In general, methods follow the form of command_field.
///
/// ## Fields
/// - `memory`: Represents the machine's runtime storage. Previously memory.
/// - `environment`: Represents the environment of variables during runtime.
///     This is a mapping from variable names to their corresponding locations
///     in `memory`.
/// - `declarations`: Represents declarations (namely function and structure)
///     in the program. This is a mapping from the declaration name (f in the
///     case of functions and S in the case of structures) to their Decl
///     enumeration.
///
/// ## Examples
/// ```
/// let mut machine = Machine::new();
///
/// // Insert a variable named "x" at address 1.
/// machine.insert_env("x".to_string(), 1);
///
/// // Insert a declaration for a function named "foo".
/// machine.insert_decls("foo".to_string(), Decl::FuncDecl(...));
///
/// // Get a reference to the value at address 1 in memory.
/// assert_eq!(machine.get_mem(1), Some(&Value::Triv));
/// ```
#[derive(Clone, PartialEq, Debug)]
pub struct Machine {
    mem: Memory,
    env: MachineMap<usize>,
    decls: MachineMap<Decl>,
}

impl Machine {
    /// Creates a new instance of the Machine.
    ///
    /// ## Returns
    ///
    /// - `Machine`: A new instance of the Machine with empty memory, environment, and declarations.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut machine = Machine::new();
    /// ```
    pub fn new() -> Self {
        Machine {
            mem: Memory::new(),
            env: MachineMap::new(),
            decls: MachineMap::new(),
        }
    }

    /// Calculates the size of a value in memory.
    ///
    /// ## Arguments
    ///
    /// - `e`: The value of the thing whose size we want to calculate.
    ///
    /// ## Returns
    ///
    /// - `usize`: The size of the value in memory.
    ///     
    /// ## Examples
    ///
    /// ```
    /// let mut machine = Machine::new();
    /// let size = machine.sizeof(&Value::Triv);
    /// assert_eq!(size, 1);
    /// ```
    /// TODO: Make closure case account for actual size of body.
    pub fn sizeof(v: &Value) -> usize {
        match v {
            Value::Num(n) => 1,

            Value::Unit => 0,

            Value::Loc(a) => 1,

            Value::Struct(s, declared_fs) => {
                let mut size = 1;
                for (_, f) in declared_fs.iter() {
                    size += Machine::sizeof(f);
                }
                size
            }
            Value::Closure(params, body, env) => {
                let mut size = params.len();
                size += 1;
                size
            }
        }
    }

    /// Allocates space inside of memory.
    ///
    /// Finds an address in `mem` that has enough free space after it to place
    /// a value of `size` large continuously.
    ///
    /// ## Arguments
    ///
    /// - `size`: The number of spaces that needs to be allocated.
    ///
    /// ## Returns
    ///
    /// - `Ok(a)`: The location (address) in memory that we can store an
    ///     value of size `size` continuously.
    /// - `Err(())`: If there is not a large enough free and continuous block of
    ///     space in memory.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut machine = Machine::new();
    ///
    /// // Find a chunk of memory to fit one value.
    /// machine.allocate_mem(1);    
    ///
    /// // Find a chunk of memory to fit a value of size 10, possibly a struct.
    /// machine.allocate_mem(10);    
    /// ```
    pub fn allocate_mem(&self, size: usize) -> Result<usize, ()> {
        Ok(self.mem.len())
    }

    /// Gives a reference to the value at `mem[a]`.
    ///
    /// We make no guarantee that the memory at `idx` is owned by the program.
    ///
    /// ## Arguments
    ///
    /// - `a`: The address of memory we are looking at.
    ///
    /// ## Returns
    /// - `Some(v)`: If there is a valid value placed in memory at `a`.
    /// - `None`:  Otherwise.
    ///
    ///```
    /// let mut machine = Machine::new();
    ///
    /// // Find a chunk of memory to fit one value.
    /// machine.insert_mem(1, Exp::Triv);    
    ///
    /// // Get Triv back.
    /// assert_eq!(machine.get_mem(1), Some(&Value::Triv));
    ///
    /// // 2 is not in the domain of memory, so we return None.
    /// assert_eq!(machine.get_mem(2), None);
    /// ```
    pub fn get_mem(&self, a: usize) -> Option<Value> {
        if a < self.mem.len() {
            Some((self.mem[a]).clone())
        } else {
            None
        }
    }

    /// Inserts the value `v` into the memory at address `a`.
    ///
    /// Overwrites whatever was at `a`.
    ///
    /// ## Arguments
    ///
    /// - `a`: The address of memory we are looking at.
    /// - `v`: The value we want to insert into memory at address `a`.
    ///
    /// ## Return
    ///
    /// - `Ok(())`: If the value was successfully inserted into memory.
    /// - `Err(())`: If there was an error inserting the value into memory.
    ///
    /// ## Examples
    /// ```
    /// let mut machine = Machine::new();
    ///
    /// // Put Triv at address 1.
    /// machine.insert_mem(1, Ok(Exp::Triv));    
    ///
    /// assert_eq!(machine.mem.data, vec![usize, Exp::Triv])
    /// ```
    pub fn insert_mem(&mut self, a: usize, v: Value) -> () {
        if a < self.mem.len() {
            self.mem[a] = v;
        } else {
            if a != self.mem.len() {
                panic!("memory index out of bounds.")
            } else {
                self.mem.push(v)
            }
        }
    }

    /// Gets the declaration associated with the name `k`.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name of the declaration we are looking for.
    ///
    /// ## Returns
    ///
    /// - `Some(d)`: If there is a declaration associated with the name `k`.
    /// - `None`: Otherwise.
    ///
    /// ## Examples
    /// ```
    /// let mut machine = Machine::new();
    /// // Insert a declaration for a function named "foo".
    /// machine.insert_decls("foo".to_string(), Decl::FuncDecl(...));
    ///
    /// // Get the declaration for "foo".
    /// assert_eq!(machine.get_decls("foo".to_string()), Some(Decl::FuncDecl(...)));
    ///
    /// // Get the declaration for "bar", which does not exist.
    /// assert_eq!(machine.get_decls("bar".to_string()), None);
    /// ```
    pub fn get_decls(&self, k: String) -> Option<&Decl> {
        self.decls.get(&k)
    }

    /// Inserts the declaration `d` into the machine's declarations with the
    /// name `k`.
    ///
    /// Overwrites whatever was at `k`.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name of the declaration we are inserting.
    /// - `d`: The declaration we are inserting.
    ///
    /// ## Return
    ///
    /// - `Ok(())`: If the declaration was successfully inserted.
    /// - `Err(())`: If there was an error inserting the declaration.
    ///
    /// ## Examples
    /// ```
    /// let mut machine = Machine::new();
    /// // Insert a declaration for a function named "foo".
    /// machine.insert_decls("foo".to_string(), Decl::FuncDecl(...));
    ///
    /// // Get the declaration for "foo".
    /// assert_eq!(machine.get_decls("foo".to_string()), Some(Decl::FuncDecl(...)));
    /// ```
    pub fn insert_decls(&mut self, k: String, d: Decl) -> () {
        self.decls.insert(k, d);
    }

    /// Pushes a new environment onto the stack of environments.
    ///
    /// This is used to create a new scope for variables, such as when entering
    /// a function or a block.
    ///
    /// ## Returns
    ///
    /// - `Ok(())`: If the new environment was successfully pushed.
    /// - `Err(())`: If there was an error pushing the new environment.
    ///
    /// ## Examples
    /// ```
    /// let mut machine = Machine::new();
    ///
    /// // Push a new environment onto the stack.
    /// machine.push_env();
    /// ```
    pub fn push_env(&mut self) -> () {
        let mut new_env: MachineMap<usize> = MachineMap::new();
        new_env.add_parent(Box::new(self.env.clone()));
        self.env = new_env;
    }

    /// Pops the top environment off the stack of environments.
    ///
    /// This is used to exit a scope for variables, such as when exiting
    /// a function or a block.
    ///
    /// ## Returns
    ///
    /// - `Ok(())`: If the top environment was successfully popped.
    /// - `Err(())`: If there was an error popping the top environment.
    ///
    /// ## Examples
    /// ```
    /// let mut machine = Machine::new();
    ///
    /// // Push a new environment onto the stack.
    /// machine.push_env();
    ///
    /// // Pop the top environment off the stack.
    /// machine.pop_env();
    /// ```
    pub fn pop_env(&mut self) -> () {
        match self.env.get_parent() {
            Some(p) => self.env = *p.clone(),
            None => panic!("cannot pop environment with no parent"),
        }
    }

    /// Gets the address associated with the variable name `k`.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name of the variable we are looking for.
    ///
    /// ## Returns
    ///
    /// - `Some(a)`: If there is a variable associated with the name `k`.
    /// - `None`: Otherwise.
    ///
    /// ## Examples
    /// ```
    /// let mut machine = Machine::new();
    /// // Insert a variable named "x" at address 1.
    /// machine.insert_env("x".to_string(), Exp::Loc(1));
    ///
    /// // Get the address for "x".
    /// assert_eq!(machine.get_env("x".to_string()), Some(1));
    /// // Get the address for "y", which does not exist.
    /// assert_eq!(machine.get_env("y".to_string()), None);
    /// ```
    pub fn get_env(&self, k: String) -> Option<usize> {
        match self.env.get(&k) {
            Some(a) => Some(a.clone()),
            None => None,
        }
    }

    /// Inserts the variable name `k` into the machine's environment with the
    /// address `v`. This function will figure out the location.
    ///
    /// Overwrites whatever was at `k`.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name of the variable we are inserting.
    ///
    /// # Return
    ///
    /// - `Ok(a)`: If the variable was successfully inserted, where `a` is the
    ///     address of the variable in memory.
    /// - `Err(())`: If there was an error inserting the variable.
    ///
    /// ## Examples
    /// ```
    /// let mut machine = Machine::new();
    /// // Insert a variable named "x" at address 1.
    /// machine.insert_env("x".to_string(), Exp::Loc(1));
    ///
    /// // Get the address for "x".
    /// assert_eq!(machine.get_env("x".to_string()), Some(1));
    /// ```
    ///
    /// TODO: Fix these docs
    pub fn insert_env(&mut self, k: String, v: Value) -> Result<usize, ()> {
        let a = self.allocate_mem(Machine::sizeof(&v)).unwrap();
        self.env.insert(k, a);
        Ok(a)
    }

    /// Clones the current environment and returns it.
    ///
    /// ## Returns
    ///
    /// - `Ok(env)`: If the environment was successfully cloned, where `env` is the cloned environment.
    /// - `Err(())`: If there was an error cloning the environment.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut machine = Machine::new();
    /// // Insert a variable named "x" at address 1.
    /// machine.insert_env("x".to_string(), Exp::Loc(1));
    ///
    /// // Clone the current environment.
    /// let cloned_env = machine.clone_env();
    /// ```
    pub fn clone_env(&mut self) -> Result<MachineMap<usize>, ()> {
        Ok(self.env.clone())
    }

    /// Switches the current environment with a new one.
    ///
    /// ## Arguments
    ///
    /// - `old_env`: The new environment to switch to.
    ///
    /// ## Returns
    ///
    /// - `Ok(old_env)`: If the environment was successfully switched, where `old_env` is the previous environment.
    /// - `Err(())`: If there was an error switching the environment.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut machine = Machine::new();
    ///
    /// // Clone the current environment.
    /// let old_env = machine.clone_env();
    ///
    /// // Switch to a new environment.
    /// let new_env = MachineMap::new();
    /// let old_env = machine.switch_envs(new_env);
    ///
    /// assert_eq!(old_env, Ok(old_env));
    /// ```
    pub fn switch_envs(
        &mut self,
        old_env: &mut MachineMap<usize>,
    ) -> Result<MachineMap<usize>, ()> {
        Ok(std::mem::replace(
            &mut self.env,
            std::mem::replace(old_env, MachineMap::new()),
        ))
    }
}
