use std::collections::HashMap;

use crate::typechecker::Term;
use crate::typechecker::Type;

pub fn to_map<'a>(gamma: impl AsRef<[(&'a str, Type)]>) -> HashMap<String, Type> {
    gamma
        .as_ref()
        .iter()
        .map(|(x, T)| (x.to_string(), T.clone()))
        .collect::<HashMap<_, _>>()
}

pub fn format_term(gamma: &HashMap<String, Type>, t: &Term) -> String {
    let gamma_string = gamma
        .iter()
        .map(|(variable, variable_type)| format!("{} : {}", variable, variable_type))
        .collect::<Vec<_>>()
        .join(", ");

    let space = if gamma_string.is_empty() { "" } else { " " };

    format!("{}{}⊢ {}", gamma_string, space, t)
}

