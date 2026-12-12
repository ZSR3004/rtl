use std::{error, fmt};

/// Type alias for String. Name is used to described the names of variables,
/// functions, and structs.
pub type Name = String;

#[derive(Debug)]
pub enum RTLRuntimeError {
    MemoryAllocationFail,
}

impl error::Error for RTLRuntimeError {}
impl fmt::Display for RTLRuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!();
    }
}
