use crate::runtime::value::Value;

/// Type alias for a vector of values. Represents runtime computer memory with
/// indices in the vector representing memory addresses and the element at the
/// index representing the value at that memory.
pub type Memory = Vec<Value>;
