use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone, Debug, PartialEq)]
struct TestStruct {
    value: i32,
    name: String,
}

#[undo_tree]
#[derive(Clone, Debug, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

#[undo_tree]
#[derive(Clone, Debug)]
struct MultiField {
    a: i32,
    b: String,
    c: f64,
    d: bool,
}

#[test]
fn test_basic_undo_redo() {
    let mut test = TestStruct::from_fields(0, "Initial".to_string());

    assert_eq!(test.value, 0);
    assert_eq!(test.name, "Initial");

    test.update_value(10);
    assert_eq!(test.value, 10);

    test.update_name("Updated".to_string());
    assert_eq!(test.name, "Updated");

    // Undo name change
    assert!(test.undo());
    assert_eq!(test.name, "Initial");
    assert_eq!(test.value, 10);

    // Undo value change
    assert!(test.undo());
    assert_eq!(test.value, 0);
    assert_eq!(test.name, "Initial");

    // Can't undo anymore
    assert!(!test.undo());

    // Redo value change
    assert!(test.redo());
    assert_eq!(test.value, 10);

    // Redo name change
    assert!(test.redo());
    assert_eq!(test.name, "Updated");

    // Can't redo anymore
    assert!(!test.redo());
}

#[test]
fn test_branching() {
    let mut point = Point::from_fields(0.0, 0.0);

    point.update_x(1.0);
    point.update_y(1.0);

    assert!(point.can_redo() == false);
    assert_eq!(point.past_len(), 2);

    point.undo();
    assert!(point.can_redo());
    assert_eq!(point.y, 0.0);

    // Create new branch
    point.update_y(2.0);
    assert!(!point.can_redo()); // Redo should be cleared
    assert_eq!(point.y, 2.0);
}

#[test]
fn test_history_limits() {
    let mut test = TestStruct::from_fields_with_capacity(0, "Test".to_string(), 3);

    for i in 1..=10 {
        test.update_value(i);
    }

    // Should only keep 3 history entries
    assert_eq!(test.past_len(), 3);
    assert_eq!(test.value, 10);

    // Undo 3 times
    test.undo();
    assert_eq!(test.value, 9);
    test.undo();
    assert_eq!(test.value, 8);
    test.undo();
    assert_eq!(test.value, 7);

    // Can't undo further
    assert!(!test.can_undo());
}

#[test]
fn test_type_safety() {
    let mut test = TestStruct::from_fields(0, "Test".to_string());

    // These compile because types are correct
    test.update_value(42);
    assert_eq!(test.value, 42);

    test.update_name("NewName".to_string());
    assert_eq!(test.name, "NewName");

    // These would fail at compile time (commented out):
    // test.update_value("not a number"); // ERROR: expected i32
    // test.update_name(42); // ERROR: expected String
}

#[test]
fn test_clear_history() {
    let mut test = TestStruct::from_fields(0, "Test".to_string());

    test.update_value(10);
    test.update_value(20);

    assert!(test.can_undo());
    assert_eq!(test.past_len(), 2);

    test.clear_history();

    assert!(!test.can_undo());
    assert_eq!(test.past_len(), 0);
    assert_eq!(test.value, 20); // Current state preserved
}

#[test]
fn test_can_undo_redo() {
    let mut test = TestStruct::from_fields(0, "Test".to_string());

    assert!(!test.can_undo());
    assert!(!test.can_redo());

    test.update_value(10);
    assert!(test.can_undo());
    assert!(!test.can_redo());

    test.undo();
    assert!(!test.can_undo());
    assert!(test.can_redo());

    test.redo();
    assert!(test.can_undo());
    assert!(!test.can_redo());
}

#[test]
fn test_multiple_fields() {
    let mut multi = MultiField::from_fields(1, "hello".to_string(), 3.14, true);

    assert_eq!(multi.a, 1);
    assert_eq!(multi.b, "hello");
    assert_eq!(multi.c, 3.14);
    assert_eq!(multi.d, true);

    multi.update_a(100);
    multi.update_b("world".to_string());
    multi.update_c(2.71);
    multi.update_d(false);

    assert_eq!(multi.a, 100);
    assert_eq!(multi.b, "world");
    assert_eq!(multi.c, 2.71);
    assert_eq!(multi.d, false);

    // Undo all changes
    multi.undo(); // d back to true
    assert_eq!(multi.d, true);

    multi.undo(); // c back to 3.14
    assert_eq!(multi.c, 3.14);

    multi.undo(); // b back to "hello"
    assert_eq!(multi.b, "hello");

    multi.undo(); // a back to 1
    assert_eq!(multi.a, 1);

    assert!(!multi.can_undo());
}

#[test]
fn test_history_size_adjustment() {
    let mut test = TestStruct::from_fields(0, "Test".to_string());

    for i in 1..=10 {
        test.update_value(i);
    }

    assert_eq!(test.past_len(), 10);

    // Reduce max history size
    test.set_max_history(5);
    assert_eq!(test.max_history(), 5);
    assert!(test.past_len() <= 5);

    // Current state should be preserved
    assert_eq!(test.value, 10);
}

#[test]
fn test_deref_access() {
    let test = TestStruct::from_fields(42, "Test".to_string());

    // Should be able to access fields through Deref
    assert_eq!(test.value, 42);
    assert_eq!(test.name, "Test");

    // Should work with references
    let value_ref = &test.value;
    assert_eq!(*value_ref, 42);
}

#[test]
fn test_past_future_len() {
    let mut test = TestStruct::from_fields(0, "Test".to_string());

    assert_eq!(test.past_len(), 0);
    assert_eq!(test.future_len(), 0);

    test.update_value(1);
    assert_eq!(test.past_len(), 1);
    assert_eq!(test.future_len(), 0);

    test.update_value(2);
    assert_eq!(test.past_len(), 2);
    assert_eq!(test.future_len(), 0);

    test.undo();
    assert_eq!(test.past_len(), 1);
    assert_eq!(test.future_len(), 1);

    test.undo();
    assert_eq!(test.past_len(), 0);
    assert_eq!(test.future_len(), 2);

    test.redo();
    assert_eq!(test.past_len(), 1);
    assert_eq!(test.future_len(), 1);
}

#[test]
fn test_method_autocomplete() {
    // This test demonstrates that update methods are properly generated
    let mut point = Point::from_fields(0.0, 0.0);

    // These methods should exist and be callable
    point.update_x(5.0);
    point.update_y(10.0);

    assert_eq!(point.x, 5.0);
    assert_eq!(point.y, 10.0);
}

#[test]
fn test_string_ownership() {
    let mut test = TestStruct::from_fields(0, "Initial".to_string());

    let owned_string = String::from("Owned");
    test.update_name(owned_string);

    assert_eq!(test.name, "Owned");

    // Can also use string literals
    test.update_name("Literal".to_string());
    assert_eq!(test.name, "Literal");
}
