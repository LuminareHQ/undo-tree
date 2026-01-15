use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone, Debug)]
struct Calculator {
    value: i32,
    operation: String,
}

fn main() {
    println!("=== Basic Undo Tree Example ===\n");

    // Create a calculator with initial state
    let mut calc = Calculator::from_fields(0, "none".to_string());

    println!("Initial state:");
    println!("  value: {}", calc.value);
    println!("  operation: {}\n", calc.operation);

    // Perform some operations using typed update methods
    println!("Adding 10...");
    calc.update_value(10);
    calc.update_operation("add 10".to_string());
    println!("  value: {}, operation: {}\n", calc.value, calc.operation);

    println!("Multiplying by 2...");
    calc.update_value(20);
    calc.update_operation("multiply by 2".to_string());
    println!("  value: {}, operation: {}\n", calc.value, calc.operation);

    println!("Adding 5...");
    calc.update_value(25);
    calc.update_operation("add 5".to_string());
    println!("  value: {}, operation: {}\n", calc.value, calc.operation);

    // Show history info
    println!("History: {} states in the past\n", calc.past_len());

    // Undo operations
    println!("Undoing last operation...");
    calc.undo();
    calc.undo();
    println!("  value: {}, operation: {}", calc.value, calc.operation);
    println!(
        "  Can undo: {}, Can redo: {}\n",
        calc.can_undo(),
        calc.can_redo()
    );

    println!("Undoing again...");
    calc.undo();
    calc.undo();
    println!("  value: {}, operation: {}", calc.value, calc.operation);
    println!(
        "  Can undo: {}, Can redo: {}\n",
        calc.can_undo(),
        calc.can_redo()
    );

    // Redo operations
    println!("Redoing operations...");
    calc.redo();
    calc.redo();
    println!("  value: {}, operation: {}", calc.value, calc.operation);

    calc.redo();
    calc.redo();
    println!("  value: {}, operation: {}", calc.value, calc.operation);
    println!(
        "  Can undo: {}, Can redo: {}\n",
        calc.can_undo(),
        calc.can_redo()
    );

    println!("=== Example complete! ===");
}
