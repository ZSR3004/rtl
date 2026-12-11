use crate::common::Name;
use std::collections::HashMap;

/// Represents a runtime environment mapping variable names to their 
/// corresponding memory locations.
///
/// An environment consists of a local mapping and an optional parent 
/// environment. Variable lookup searches the local mapping first, then 
/// recursively searches parent environments.
///
/// Abstractly, an environment represents the union of its local mappings and 
/// all mappings accessible through its ancestors.
///
/// We use a chained representation rather than copying the entire environment 
/// when creating a new scope. This trades additional lookup operations for 
/// reduced memory usage when creating scopes.
///
/// ## Fields
///
/// - `parent`: The parent environment, if one exists. Allows variables 
///     declared in enclosing scopes to remain accessible.
/// - `map`: A mapping from variable names to their memory locations.
///
/// ## Examples
///
/// ```
/// // Create a parent environment.
/// let mut parent = Environment::new();
/// parent.insert("foo".into(), 10);
///
/// // Create a child environment.
/// let mut child = Environment::new();
/// child.add_parent(Box::new(parent.clone()));
///
/// // Add a variable local to the child.
/// child.insert("bar".into(), 20);
///
/// assert_eq!(child.get("foo".into()), Some(10));
/// assert_eq!(child.get("bar".into()), Some(20));
/// ```
#[derive(Clone, PartialEq, Debug)]
pub struct Environment {
    parent: Box<Environment>,
    map: HashMap<Name, usize>,
}

impl Environment {
    /// Inserts a variable-to-location mapping into the local environment.
    ///
    /// This associates the variable named `k` with memory location `v`. It 
    /// does not modify mappings in parent environments.
    ///
    /// If `k` already exists in the local mapping, its previous location 
    /// is replaced.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name of the variable.
    /// - `v`: The memory location associated with the variable.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut env = Environment::new();
    /// env.insert("foo".into(), 10);
    /// assert_eq!(env.get("foo".into()), Some(10));
    /// ```
    fn insert(&mut self, k: Name, v: usize) -> () {
        todo!();
    }

    /// Searches for the memory location associated with variable `k`.
    ///
    /// Lookup begins in the local environment. If the variable is not present, 
    /// its parent environment is searched recursively.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name of the variable to look up.
    ///
    /// ## Returns
    ///
    /// - `Some(a)`: If a mapping for `k` is found at location `a`.
    /// - `None`: If no mapping for `k` exists in this environment or any of 
    ///     its ancestors.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut env = Environment::new();
    /// env.insert("foo".into(), 10);
    /// assert_eq!(env.get("foo".into()), Some(10));
    /// ```
    fn get(&self, k: Name) -> Option<usize> {
        todo!();
    }

    /// Associates a parent environment with the current environment.
    ///
    /// Mappings in the parent become accessible through this environment.
    /// Local mappings take precedence over parent mappings when
    /// the same variable name exists in both environments.
    ///
    /// ## Arguments
    ///
    /// - `parent`: The environment to use as the parent.
    ///
    /// ## Example
    ///
    /// ```
    /// let mut env = Environment::new();
    /// let mut child_env = Environment::new();
    /// child_env.add_parent(env);
    /// ```
    fn add_parent(&mut self, parent: Box<Environment>) -> () {
        todo!();
    }
}

