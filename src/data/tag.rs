use std::{collections::HashMap, hash::Hash};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TagId(pub usize);

/// all tags are preloaded into a vec
pub struct TagCache {
    tags: Vec<String>,
    by_name: HashMap<String, TagId>,
}

impl TagCache {
    pub fn new(tags: Vec<String>) -> Self {
        let by_name: HashMap<String, TagId> = tags
            .iter()
            .enumerate()
            .map(|(index, tag)| (tag.clone(), TagId(index)))
            .collect();

        return Self { tags, by_name };
    }

    pub fn get(&self, id: TagId) -> Option<String> {
        return self.tags.get(id.0).cloned();
    }
}
