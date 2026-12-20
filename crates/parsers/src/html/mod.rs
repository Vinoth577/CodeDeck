use std::collections::BTreeMap;

const VOID_TAGS: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HtmlChild {
    Element(usize),
    Text(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HtmlNode {
    pub tag: String,
    pub attrs: BTreeMap<String, String>,
    pub children: Vec<HtmlChild>,
    pub parent: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HtmlDocument {
    nodes: Vec<HtmlNode>,
}

impl HtmlDocument {
    #[must_use]
    pub fn root(&self) -> usize {
        0
    }

    #[must_use]
    pub fn node(&self, id: usize) -> Option<&HtmlNode> {
        self.nodes.get(id)
    }

    /// Returns a node and all descendants in source order.
    #[must_use]
    pub fn iter_nodes(&self, start: usize) -> Vec<usize> {
        let mut output = Vec::new();
        let mut pending = vec![start];
        while let Some(id) = pending.pop() {
            let Some(node) = self.node(id) else {
                continue;
            };
            output.push(id);
            pending.extend(node.children.iter().rev().filter_map(|child| match child {
                HtmlChild::Element(child_id) => Some(*child_id),
                HtmlChild::Text(_) => None,
            }));
        }
        output
    }

    /// Returns the first node matching `predicate`, including `start`.
    #[must_use]
    pub fn first_where<F>(&self, start: usize, mut predicate: F) -> Option<usize>
    where
        F: FnMut(&HtmlNode) -> bool,
    {
        self.iter_nodes(start)
            .into_iter()
            .find(|id| self.node(*id).is_some_and(&mut predicate))
    }

    /// Returns all `tr` descendants in source order.
    #[must_use]
    pub fn rows_of(&self, tbody: usize) -> Vec<usize> {
        self.iter_nodes(tbody)
            .into_iter()
            .filter(|id| self.node(*id).is_some_and(|node| node.tag == "tr"))
            .collect()
    }

    /// Returns `tr` descendants under the first matching node.
    #[must_use]
    pub fn rows_where<F>(&self, predicate: F) -> Vec<usize>
    where
        F: FnMut(&HtmlNode) -> bool,
    {
        self.first_where(self.root(), predicate)
            .map_or_else(Vec::new, |id| self.rows_of(id))
    }

    /// Returns classes on a node, split on ASCII or Unicode whitespace.
    #[must_use]
    pub fn classes_of(&self, id: usize) -> Vec<&str> {
        self.node(id)
            .and_then(|node| node.attrs.get("class"))
            .map_or_else(Vec::new, |classes| classes.split_whitespace().collect())
    }

    /// Finds the nearest `ui-card` or `card` ancestor, including `id`.
    #[must_use]
    pub fn card_of(&self, id: usize) -> Option<usize> {
        let mut current = Some(id);
        while let Some(node_id) = current {
            let node = self.node(node_id)?;
            let classes = self.classes_of(node_id);
            if classes.contains(&"ui-card") || classes.contains(&"card") {
                return Some(node_id);
            }
            current = node.parent;
        }
        None
    }
}

mod parse;
mod text;
mod token;

pub use parse::parse_html;
pub(crate) use token::decode_character_references;
