//! Text extraction helpers for the custom HTML tree.

use super::{HtmlChild, HtmlDocument};

impl HtmlDocument {
    /// Descendant text with whitespace collapsed like the Python helper.
    #[must_use]
    pub fn text_of(&self, id: usize, skip_labels: bool) -> String {
        let mut parts = Vec::new();
        self.collect_text(id, skip_labels, &mut parts);
        parts
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Descendant text with line breaks and inner whitespace preserved.
    #[must_use]
    pub fn raw_text(&self, id: usize) -> String {
        let mut parts = Vec::new();
        self.collect_text(id, false, &mut parts);
        let text = parts.concat();
        text.split('\n')
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_owned()
    }

    /// Text of direct `td` children of a row.
    #[must_use]
    pub fn cells_of(&self, row: usize) -> Vec<String> {
        let Some(node) = self.node(row) else {
            return Vec::new();
        };
        node.children
            .iter()
            .filter_map(|child| match child {
                HtmlChild::Element(id) if self.node(*id).is_some_and(|cell| cell.tag == "td") => {
                    Some(self.text_of(*id, false))
                }
                _ => None,
            })
            .collect()
    }

    /// Extracts a `div.ui.header` title and separates descendant label pills.
    #[must_use]
    pub fn header_text(&self, card: usize) -> (String, Option<String>) {
        let Some(header) = self.first_where(card, |node| {
            node.tag == "div"
                && node
                    .attrs
                    .get("class")
                    .is_some_and(|v| v.split_whitespace().any(|class| class == "header"))
        }) else {
            return (String::new(), None);
        };
        let labels = self
            .iter_nodes(header)
            .into_iter()
            .filter(|id| {
                self.node(*id).is_some_and(|node| {
                    node.tag == "span"
                        && node
                            .attrs
                            .get("class")
                            .is_some_and(|v| v.split_whitespace().any(|class| class == "label"))
                })
            })
            .map(|id| self.text_of(id, false))
            .filter(|text| !text.is_empty())
            .collect::<Vec<_>>();
        let label = if labels.is_empty() {
            None
        } else {
            Some(labels.join(" "))
        };
        (self.text_of(header, true), label)
    }

    /// Text from the first descendant paragraph.
    #[must_use]
    pub fn description_of(&self, card: usize) -> String {
        self.first_where(card, |node| node.tag == "p")
            .map_or_else(String::new, |id| self.text_of(id, false))
    }

    /// Walks descendants iteratively so deep markup cannot overflow the stack.
    fn collect_text(&self, id: usize, skip_labels: bool, output: &mut Vec<String>) {
        enum Step<'a> {
            Node(usize),
            Text(&'a str),
        }
        let mut stack: Vec<Step<'_>> = vec![Step::Node(id)];
        while let Some(step) = stack.pop() {
            match step {
                Step::Text(text) => output.push(text.to_owned()),
                Step::Node(id) => {
                    let Some(node) = self.node(id) else {
                        continue;
                    };
                    if ["script", "style", "button", "select", "textarea"]
                        .contains(&node.tag.as_str())
                    {
                        continue;
                    }
                    if skip_labels
                        && node.tag == "span"
                        && node.attrs.get("class").is_some_and(|value| {
                            value.split_whitespace().any(|class| class == "label")
                        })
                    {
                        continue;
                    }
                    // Reversed so the stack yields children in document order.
                    for child in node.children.iter().rev() {
                        match child {
                            HtmlChild::Element(child_id) => stack.push(Step::Node(*child_id)),
                            HtmlChild::Text(text) => stack.push(Step::Text(text)),
                        }
                    }
                }
            }
        }
    }
}
