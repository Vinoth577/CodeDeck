//! Custom HTML/text and partial-response parsers shared by later core crates.

#![forbid(unsafe_code)]

mod html;
mod html_text;
mod partial;

pub use html::{HtmlChild, HtmlDocument, HtmlNode, parse_html};
pub use html_text::html_to_text;
pub use partial::{
    PartialResponseError, find_poll_id, is_success, is_terminal, partial_updates, progress_text,
    result_text, viewstate_of_partial,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_tree_tracks_parent_void_tags_and_label_text() {
        let document = parse_html(
            "<div class='card'><span class='label'>Standard</span> title<button>skip</button><br></div>",
        );
        let card = document
            .first_where(document.root(), |node| node.tag == "div")
            .expect("fixture contains a div");
        assert_eq!(document.text_of(card, false), "Standard title");
        assert_eq!(document.text_of(card, true), "title");
        assert_eq!(document.card_of(card), Some(card));
        assert_eq!(document.classes_of(card), vec!["card"]);
        assert!(
            document
                .node(card)
                .is_some_and(|node| node.parent == Some(0))
        );
    }

    #[test]
    fn html_to_text_preserves_reference_line_and_entity_rules() {
        assert_eq!(
            html_to_text(
                "<div>a &amp;amp; b<br>c</div><script>hidden</script><style>hidden</style>"
            ),
            "a &amp; b\nc"
        );
    }

    #[test]
    fn partial_helpers_keep_update_order_and_return_typed_errors() {
        let xml = concat!(
            "<partial-response><changes>",
            "<update id='first'>one &amp; two</update>",
            "<update id='first'>replacement</update>",
            "<update id='jakarta.faces.ViewState'> VS2 </update>",
            "</changes></partial-response>"
        );
        let updates = partial_updates(xml).expect("fixture is valid XML");
        assert_eq!(updates[0], ("first".to_owned(), "replacement".to_owned()));
        assert_eq!(viewstate_of_partial(xml, "fallback"), Ok("VS2".to_owned()));
        assert_eq!(
            viewstate_of_partial("<partial-response/>", "fallback"),
            Ok("fallback".to_owned())
        );
        assert!(partial_updates("<partial-response><broken").is_err());
    }

    #[test]
    fn poll_and_run_markers_match_reference_variants() {
        assert_eq!(
            find_poll_id(&["PrimeFaces.cw(\"Poll\",widget,{id:\"pollx\"});"]),
            Some("pollx".to_owned())
        );
        assert_eq!(
            find_poll_id(&["PrimeFaces.ab({s:\"ajaxx\",f:\"code\",p:\"ajaxx\""]),
            Some("ajaxx".to_owned())
        );
        assert_eq!(
            find_poll_id(&["<div id=\"j_id_9c\"></div>"]),
            Some("j_id_9c".to_owned())
        );
        assert_eq!(is_success("has passed"), Some(true));
        assert_eq!(is_success("did not pass"), Some(false));
        assert_eq!(is_success("Please wait"), None);
        assert!(is_terminal("SUCCESS"));
    }
}
