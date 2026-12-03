use super::{Edit, change_height};

#[test]
fn key_file_cannot_go_below_minimum() {
    let mut shape = [2, -1, 0];
    assert!(change_height(&mut shape, 1, Edit::Key));
    assert!(!change_height(&mut shape, 1, Edit::Key));
    assert!(!change_height(&mut shape, 3, Edit::Key));
    assert_eq!(shape, [2, -2, 0]);
}

#[test]
fn lock_editor_wraps_only_selected_slot() {
    let mut shape = [2, -2, 0];
    assert!(change_height(&mut shape, 1, Edit::Lock));
    assert_eq!(shape, [2, 2, 0]);
}
