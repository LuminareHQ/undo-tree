use undo_tree::{undo_tree, UndoHistory};
use undo_tree_derive::UndoTree;

#[undo_tree]
#[derive(Clone, Debug)]
struct Show {
    pages: Vec<Page>,
}

#[derive(Clone, Debug)]
struct Page {
    counts: i8,
}

fn main() {
    let mut show = Show::from_fields(vec![]);

    let mut pages = show.pages.clone();
    pages.push(Page { counts: 8 });

    show.update_pages(pages);
}
