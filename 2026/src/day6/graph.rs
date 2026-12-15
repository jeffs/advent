use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

pub trait Node: Clone + Ord + PartialEq + Eq {}
impl<T: Clone + Ord + PartialEq + Eq> Node for T {}

pub type ConnectionMap<T> = BTreeMap<T, BTreeSet<T>>;

/// TODO: Rename to `Graph`.
#[derive(Debug, PartialEq, Eq)]
pub struct Graph<T: Node>(ConnectionMap<T>);

impl<T: Node> Graph<T> {
    /// Builds a graph having the specified directed edges.
    pub const fn from_edges(map: ConnectionMap<T>) -> Self {
        Self(map)
    }

    /// Builds a graph having this graph's edges and their reverses.
    pub fn disorient(self) -> Self {
        let mut map = self.0.clone();
        for (key, values) in self.0 {
            let mut values = values.into_iter();
            let Some(value) = values.next() else {
                continue;
            };
            for value in values {
                // We have to clone the key for all values but one.
                map.entry(value).or_default().insert(key.clone());
            }
            map.entry(value).or_default().insert(key);
        }
        Self(map)
    }
}
