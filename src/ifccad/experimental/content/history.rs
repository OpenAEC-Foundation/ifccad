//! Retain source positions and shadowed opinions, never a second editable node.
use crate::ifccad::{IfccadCompositionPolicy, IfcxNode};
use std::collections::BTreeMap;

#[derive(Default, Debug, Clone, PartialEq, Eq)]
pub(super) struct History {
    earlier: Vec<IfcxNode>,
    children: Positions,
    inherits: Positions,
    attributes: Positions,
}

type Positions = BTreeMap<String, usize>;

impl History {
    pub fn capture(mut fragments: Vec<IfcxNode>, live: &IfcxNode) -> Self {
        let mut history = Self::default();
        for (index, fragment) in fragments.iter_mut().enumerate().rev() {
            // The strongest opinion for each composed key lives in the document.
            let keep = |slots: &mut Positions, key: &str| {
                if slots.contains_key(key) {
                    true
                } else {
                    slots.insert(key.to_owned(), index);
                    false
                }
            };
            fragment
                .children
                .retain(|key, _| keep(&mut history.children, key));
            fragment
                .attributes
                .retain(|key, _| keep(&mut history.attributes, key));
            // An explicit inheritance removal has no composed key under LaterWins.
            fragment.inherits.retain(|key, _| {
                !live.inherits.contains_key(key) || keep(&mut history.inherits, key)
            });
        }
        history.earlier = fragments;
        history
    }

    pub fn assemble(&self, live: &IfcxNode, policy: IfccadCompositionPolicy) -> Vec<IfcxNode> {
        let mut fragments = self.earlier.clone();
        let last = fragments.len() - 1;
        let strict = policy == IfccadCompositionPolicy::RejectConflicts;
        for fragment in &mut fragments {
            // Deleting a value must not reactivate an older opinion. Strict
            // composition also requires equal duplicates to stay equal.
            fragment
                .children
                .retain(|key, value| keep_previous(value, live.children.get(key), strict));
            fragment
                .attributes
                .retain(|key, value| keep_previous(value, live.attributes.get(key), strict));
            fragment.inherits.retain(|key, value| {
                !self.inherits.contains_key(key)
                    || keep_previous(value, live.inherits.get(key), strict)
            });
        }
        for (key, value) in &live.children {
            fragments[*self.children.get(key).unwrap_or(&last)]
                .children
                .insert(key.clone(), value.clone());
        }
        for (key, value) in &live.inherits {
            fragments[*self.inherits.get(key).unwrap_or(&last)]
                .inherits
                .insert(key.clone(), value.clone());
        }
        for (key, value) in &live.attributes {
            fragments[*self.attributes.get(key).unwrap_or(&last)]
                .attributes
                .insert(key.clone(), value.clone());
        }
        fragments.retain(|node| !node.is_empty());
        if fragments.is_empty() {
            fragments.push(IfcxNode::default());
        }
        fragments
    }
}

fn keep_previous<T: Clone>(earlier: &mut T, live: Option<&T>, strict: bool) -> bool {
    let Some(value) = live else {
        return false;
    };
    if strict {
        earlier.clone_from(value);
    }
    true
}
