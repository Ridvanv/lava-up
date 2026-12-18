use super::{merged, seed};

fn round_trip(markdown: &str) -> String {
    let state = seed(markdown).unwrap();
    let (_, serialized) = merged(Some(&state), &[]).unwrap();
    serialized
}

/// Regression: a seeded image held its alt text as a child node, which the
/// validator refuses, so a page with an image could not be co-edited.
#[test]
fn seeded_images_are_valid_leaves_with_their_alt_text() {
    let serialized = round_trip("Look ![a diagram](https://example.com/d.png) here");
    assert!(
        serialized.contains("![a diagram](https://example.com/d.png)"),
        "{serialized}"
    );
    let image = serialized.find("![").unwrap();
    assert!(serialized.find("Look").unwrap() < image, "{serialized}");
    assert!(serialized.find("here").unwrap() > image, "{serialized}");
}

/// Regression: hard breaks were flattened into the text as `\n`.
#[test]
fn hard_breaks_stay_hard_breaks() {
    let serialized = round_trip("first line  \nsecond line");
    assert!(
        serialized.contains("first line  \nsecond line"),
        "{serialized}"
    );
}

/// Regression: inline marks lived in a thread-local and leaked into the next
/// seed after a page failed half way.
#[test]
fn a_failed_seed_leaves_no_marks_behind() {
    assert!(seed("**bold <b>html</b>").is_err());
    let serialized = round_trip("plain text");
    assert_eq!(serialized.trim(), "plain text");
}

#[test]
fn marks_are_seeded_and_serialised() {
    let serialized = round_trip("some **bold** and *italic* and ~~gone~~");
    assert!(serialized.contains("**bold**"), "{serialized}");
    assert!(serialized.contains("*italic*"), "{serialized}");
    assert!(serialized.contains("~~gone~~"), "{serialized}");
}

/// Regression: tight list items lost their text, checklists became plain
/// lists, and table cells held bare text, which the editor deletes.
#[test]
fn lists_checklists_and_tables_round_trip() {
    let markdown = "- one\n- two\n\nTodo:\n\n- [ ] open\n- [x] done\n\n| Area | Owner |\n| --- | --- |\n| feed | Ann |\n| | Bo |";
    let serialized = round_trip(markdown);
    for expected in [
        "- one\n- two",
        "- [ ] open\n- [x] done",
        "| Area | Owner |",
        "| feed | Ann |",
        "|  | Bo |",
    ] {
        assert!(
            serialized.contains(expected),
            "{expected:?} in {serialized}"
        );
    }
}

/// The seeded shape is the editor's: paragraphs inside items and cells,
/// header cells in the first row, numeric heading levels.
#[test]
fn seeded_shape_matches_the_editor_schema() {
    use yrs::{GetString, Transact, WriteTxn, updates::decoder::Decode};
    let state = seed("## Title\n\n- [x] a\n\n| H |\n| --- |\n| c |").unwrap();
    let doc = yrs::Doc::new();
    let mut txn = doc.transact_mut();
    let update = yrs::Update::decode_v1(&state).unwrap();
    txn.apply_update(update).unwrap();
    let root = txn.get_or_insert_xml_fragment("content");
    let xml = root.get_string(&txn);
    assert!(xml.contains("<heading level=\"2\">"), "{xml}");
    assert!(
        xml.contains("<taskList><taskItem checked=\"true\"><paragraph>a</paragraph>"),
        "{xml}"
    );
    assert!(
        xml.contains("<tableRow><tableHeader><paragraph>H</paragraph></tableHeader></tableRow>"),
        "{xml}"
    );
    assert!(xml.contains("<tableCell><paragraph>c</paragraph>"), "{xml}");
}
