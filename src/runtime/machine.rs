use crate::{
    runtime::{machine_map::MachineMap, memory::Memory, value::Value},
    syntax::{decl::Decl, exp::Exp, typ::Typ},
};
/// Represents the machine state during runtime execution.
use std::result;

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
        todo!();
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
    pub fn get_mem(&self, a: usize) -> Option<&Value> {
        todo!();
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
    pub fn insert_mem(&mut self, a: usize, v: Value) -> Result<(), ()> {
        todo!();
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
    pub fn get_decls(&self, k: String) -> Option<Decl> {
        todo!();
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
    pub fn insert_decls(&mut self, k: String, d: Decl) -> Result<(), ()> {
        todo!();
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
    pub fn push_env(&mut self) -> Result<(), ()> {
        todo!();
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
    pub fn pop_env(&mut self) -> Result<(), ()> {
        todo!();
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
    /// machine.insert_env("x".to_string(), 1);
    ///
    /// // Get the address for "x".
    /// assert_eq!(machine.get_env("x".to_string()), Some(1));
    /// // Get the address for "y", which does not exist.
    /// assert_eq!(machine.get_env("y".to_string()), None);
    /// ```
    pub fn get_env(&self, k: String) -> Option<usize> {
        todo!();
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
    /// machine.insert_env("x".to_string(), 1);
    ///
    /// // Get the address for "x".
    /// assert_eq!(machine.get_env("x".to_string()), Some(1));
    /// ```
    pub fn insert_env(&mut self, k: String) -> Result<usize, ()> {
        todo!();
    }
}
