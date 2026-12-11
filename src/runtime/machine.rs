use crate::{
    runtime::{machine_map::MachineMap, memory::Memory, value::Value}, 
    syntax::{decl::Decl, typ::Typ}};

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
/// ```
#[derive(Clone, PartialEq, Debug)]
pub struct Machine {
    memory : Memory,
    environment : MachineMap<usize>,
    declarations : MachineMap<Decl>
}
