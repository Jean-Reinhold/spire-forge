//! Brings a part of the page into a new shape and leaves alone what stays the same. So
//! movement, focus and scroll positions survive when the state changes.
//!
//! An element with `data-key` keeps its identity among its siblings. Everything else is
//! compared in order.

use std::collections::HashMap;

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlTemplateElement, Node};

pub fn morph(root: &Element, html: &str) {
    let template = root
        .owner_document()
        .and_then(|document| document.create_element("template").ok())
        .and_then(|element| element.dyn_into::<HtmlTemplateElement>().ok());
    if let Some(template) = template {
        template.set_inner_html(html);
        children(root, &template.content());
    }
}

fn list(parent: &Node) -> Vec<Node> {
    std::iter::successors(parent.first_child(), Node::next_sibling).collect()
}

fn key_of(node: &Node) -> Option<String> {
    node.dyn_ref::<Element>()?.get_attribute("data-key")
}

fn children(parent: &Node, new: &Node) {
    let old = list(parent);
    let new = list(new);

    // Who becomes whom.
    let mut keyed: HashMap<String, &Node> =
        old.iter().filter_map(|node| Some((key_of(node)?, node))).collect();
    let mut plain = old.iter().filter(|node| key_of(node).is_none()).peekable();
    let partners: Vec<Option<&Node>> = new
        .iter()
        .map(|node| match key_of(node) {
            Some(key) => keyed.remove(&key).filter(|own| own.node_name() == node.node_name()),
            None => plain.next_if(|own| own.node_name() == node.node_name()),
        })
        .collect();

    // What is left over goes first. Then nothing has to move that keeps its place.
    for node in &old {
        if !partners.contains(&Some(node)) {
            let _ = parent.remove_child(node);
        }
    }
    let mut next = parent.first_child();
    for (node, partner) in new.iter().zip(partners) {
        let own = partner.unwrap_or(node);
        if next.as_ref() == Some(own) {
            next = own.next_sibling();
        } else {
            let _ = parent.insert_before(own, next.as_ref());
        }
        if let Some(own) = partner {
            update(own, node);
        }
    }
}

fn update(own: &Node, new: &Node) {
    if own.is_equal_node(Some(new)) {
        return;
    }
    let (Some(element), Some(wanted)) = (own.dyn_ref::<Element>(), new.dyn_ref::<Element>()) else {
        own.set_node_value(new.node_value().as_deref());
        return;
    };
    attributes(element, wanted);
    if let Some(template) = element.dyn_ref::<HtmlTemplateElement>() {
        template.set_inner_html(&wanted.inner_html());
    } else {
        children(own, new);
    }
}

fn attributes(own: &Element, new: &Element) {
    let names = new.get_attribute_names();
    for name in names.iter().filter_map(|name| name.as_string()) {
        let value = new.get_attribute(&name);
        if own.get_attribute(&name) != value {
            let _ = own.set_attribute(&name, value.as_deref().unwrap_or_default());
        }
    }
    for name in own.get_attribute_names().iter().filter_map(|name| name.as_string()) {
        if !new.has_attribute(&name) {
            let _ = own.remove_attribute(&name);
        }
    }
}
