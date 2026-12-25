//! Component manifest shared with `install.sh` through `installer/components.tsv`.

use super::Failure;
use serde_json::{Map, Value};
use std::collections::HashSet;

/// Tab-separated ID, label and default, exactly as `--list-components` prints them.
pub const LISTING: &str = include_str!("../../installer/components.tsv");

pub struct Component {
    pub id: &'static str,
    pub label: &'static str,
    pub default_on: bool,
}

/// Read the embedded component table.
/// Parameters: none.
/// Returns: components in manifest order.
pub fn components() -> Vec<Component> {
    LISTING
        .lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some(Component {
                id: fields.next()?,
                label: fields.next()?,
                default_on: fields.next()? == "on",
            })
        })
        .collect()
}

/// Build the manifest flags used to resolve saved selections.
/// Parameters: none.
/// Returns: ordered component IDs with a zero/one default.
pub fn defaults() -> Map<String, Value> {
    components()
        .iter()
        .map(|component| (component.id.into(), i64::from(component.default_on).into()))
        .collect()
}

/// Accept only distinct IDs found in the manifest.
/// Parameters: ids - requested component IDs.
/// Returns: success or a usage failure naming the rejected ID.
pub fn require_known(ids: &[String]) -> Result<(), Failure> {
    let known = components();
    let mut seen = HashSet::new();
    for id in ids {
        if !known.iter().any(|component| component.id == id) || !seen.insert(id) {
            return Err(Failure::usage(format!(
                "unknown or duplicate component id: {id}"
            )));
        }
    }
    Ok(())
}
