#![allow(non_snake_case)]

use std::collections::HashMap;

use crate::Term;
use crate::Type;
use crate::TypeError;
use crate::util;

impl Term {
    /// assume contraint based typing and infer the type of `self`
    pub fn infer_type_constraint_based(
        &self,
        mut gamma: HashMap<String, Type>,
    ) -> Result<Type, TypeError> {
        Ok(Type::UnificationVariable(1))
    } // END infer_type_constraint_based
}
