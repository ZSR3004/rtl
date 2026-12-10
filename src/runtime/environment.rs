use std::{collections::HashMap};
use crate::common::Name;

#[derive(Clone, PartialEq, Debug)]
pub struct Environment {
    parent: Box<Environment>,
    map: HashMap<Name,usize>,
}



