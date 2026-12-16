#![allow(non_snake_case)]

use std::collections::HashMap;

use crate::Term;
use crate::Type;
use crate::TypeError;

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

pub fn gamma_add<TErrorCallback>(
    gamma: &mut HashMap<String, Type>,
    x: impl AsRef<str>,
    T: Type,
    error_callback: TErrorCallback,
) -> Result<(), TypeError>
where
    TErrorCallback: FnOnce(String) -> Result<(), TypeError>,
{
    let x = x.as_ref().to_string();
    let existing_entry = gamma.insert(x.clone(), T);

    let Some(existing_type) = existing_entry else {
        return Ok(());
    };

    let message = format!(
        "expected variable `{}` to not be found in context, but was already present with type `{}`",
        x, existing_type,
    );
    error_callback(message)
}

pub fn unification_variables(T: &Type) -> Vec<&Type> {
    let to_check = match T {
        Type::Unit => return vec![],
        Type::Nat => return vec![],
        Type::Bool => return vec![],
        Type::Function(T1, T2) => vec![&**T1, &**T2],
        Type::Product(T1, T2) => vec![&**T1, &**T2],
        Type::Tuple(Ts) => Ts.iter().collect(),
        Type::Ref(T) => vec![&**T],
        Type::UnificationVariable(_) => return vec![T],
    };

    let mut v = vec![];
    for T in to_check {
        let mut to_append = unification_variables(T);
        v.append(&mut to_append);
    }

    v
}

pub fn unification_variables_mut(T: &mut Type) -> Vec<&mut Type> {
    let to_check = match T {
        Type::Unit => return vec![],
        Type::Nat => return vec![],
        Type::Bool => return vec![],
        Type::Function(T1, T2) => vec![&mut **T1, &mut **T2],
        Type::Product(T1, T2) => vec![&mut **T1, &mut **T2],
        Type::Tuple(Ts) => Ts.iter_mut().collect(),
        Type::Ref(T) => vec![&mut **T],
        Type::UnificationVariable(_) => return vec![T],
    };

    let mut v = vec![];
    for T in to_check {
        let mut to_append = unification_variables_mut(T);
        v.append(&mut to_append);
    }

    v
}
