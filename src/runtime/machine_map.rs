use crate::common::Name;
use std::collections::HashMap;

/// Represents a runtime mapping between Names and some generic value T.
///
/// Abstractly, a machine map represents the union of its local mappings and
/// all mappings accessible through its ancestors.
///
/// We use a chained representation rather than copying the entire map
/// when creating a new scope. This trades additional lookup operations for
/// reduced memory usage when creating scopes.
///
/// ## Fields
///
/// - `parent`: The parent map, if one exists. Allows variables
///     declared in enclosing scopes to remain accessible.
/// - `map`: A mapping from variable names to their memory locations.
///
/// ## Examples
///
/// ```
/// // Create a parent map.
/// let mut parent = MachineMap::new();
/// parent.insert("foo".into(), 10);
///
/// // Create a child map.
/// let mut child = MachineMap::new();
/// child.add_parent(Box::new(parent.clone()));
///
/// // Add a name local to the child.
/// child.insert("bar".into(), 20);
///
/// assert_eq!(child.get("foo".into()), Some(10));
/// assert_eq!(child.get("bar".into()), Some(20));
/// ```
#[derive(Clone, PartialEq, Debug)]
pub struct MachineMap<T> {
    parent: Option<Box<MachineMap<T>>>,
    map: HashMap<Name, T>,
}

impl<T> MachineMap<T> {
    /// Inserts a name-to-generic mapping into the local map.
    ///
    /// This associates the name `k` with generic value `v`. It does not
    /// modify mappings in parent map.
    ///
    /// If `k` already exists in the local mapping, its previous location
    /// is replaced.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name of interest.
    /// - `v`: The generic value associated with the variable.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut m = MachineMap<T>::new();
    /// m.insert("foo".into(), 10);
    /// assert_eq!(m.get("foo".into()), Some(10));
    /// ```
    pub fn insert(&mut self, k: Name, v: usize) -> () {
        todo!();
    }

    /// Searches for the generic value associated with the name `k`.
    ///
    /// Lookup begins in the local name. If the name is not present,
    /// its parent name is searched recursively.
    ///
    /// ## Arguments
    ///
    /// - `k`: The name to look up.
    ///
    /// ## Returns
    ///
    /// - `Some(a)`: If a mapping for `k` is found for value `a`.
    /// - `None`: If no mapping for `k` exists in this map or any of
    ///     its ancestors.
    ///
    /// ## Examples
    ///
    /// ```
    /// let mut m = MachineMap<T>::new();
    /// m.insert("foo".into(), 10);
    /// assert_eq!(m.get("foo".into()), Some(10));
    /// ```
    pub fn get(&self, k: Name) -> Option<T> {
        todo!();
    }

    /// Associates a parent map with the current map.
    ///
    /// Mappings in the parent become accessible through this map.
    /// Local mappings take precedence over parent mappings when
    /// the same name exists in both map.
    ///
    /// ## Arguments
    ///
    /// - `parent`: The map to use as the parent.
    ///
    /// ## Example
    ///
    /// ```
    /// let mut m = MachineMap::new();
    /// let mut child_m = MachineMap::new();
    /// child_m.add_parent(m);
    /// ```
    pub fn add_parent(&mut self, parent: Box<MachineMap<T>>) -> () {
        todo!();
    }
}
