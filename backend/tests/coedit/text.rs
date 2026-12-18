//! Plain text of a `Y.XmlFragment`, for assertions.

pub fn collect_text<T: yrs::ReadTxn>(txn: &T, root: &yrs::XmlFragmentRef, out: &mut String) {
    use yrs::XmlFragment;
    for child in root.children(txn) {
        collect_node(txn, child, out);
    }
}

fn collect_node<T: yrs::ReadTxn>(txn: &T, node: yrs::XmlOut, out: &mut String) {
    use yrs::{GetString, XmlFragment};
    match node {
        yrs::XmlOut::Text(text) => out.push_str(&text.get_string(txn)),
        yrs::XmlOut::Element(element) => {
            for child in element.children(txn) {
                collect_node(txn, child, out);
            }
        }
        yrs::XmlOut::Fragment(fragment) => {
            for child in fragment.children(txn) {
                collect_node(txn, child, out);
            }
        }
    }
}
