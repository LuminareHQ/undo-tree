use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone, Debug)]
struct Counter {
    value: i32,
    name: String,
}

#[undo_tree]
#[derive(Clone, Debug)]
struct Point {
    x: f64,
    y: f64,
}

#[undo_tree]
#[derive(Clone, Debug)]
struct GameState {
    score: u32,
    level: u32,
    player_name: String,
}

fn main() {
    println!("=== Undo Tree Examples ===\n");

    // Example 1: Simple Counter
    println!("--- Example 1: Counter ---");
    let mut counter = Counter::from_fields(0, "MyCounter".to_string());

    println!("Initial: value={}, name={}", counter.value, counter.name);

    // Update fields using typed methods
    counter.update_value(10);
    println!("After update: value={}", counter.value);

    counter.update_value(20);
    println!("After update: value={}", counter.value);

    counter.update_name("UpdatedCounter".to_string());
    println!("After update: name={}", counter.name);

    // Undo operations
    println!("\nUndoing...");
    counter.undo();
    println!("After undo: value={}, name={}", counter.value, counter.name);

    counter.undo();
    println!("After undo: value={}, name={}", counter.value, counter.name);

    counter.undo();
    println!("After undo: value={}, name={}", counter.value, counter.name);

    // Redo operations
    println!("\nRedoing...");
    counter.redo();
    println!("After redo: value={}, name={}", counter.value, counter.name);

    counter.redo();
    println!("After redo: value={}, name={}", counter.value, counter.name);

    // Example 2: Point with branching
    println!("\n--- Example 2: Point (with branching) ---");
    let mut point = Point::from_fields(0.0, 0.0);

    println!("Initial: ({}, {})", point.x, point.y);

    point.update_x(1.0);
    point.update_y(1.0);
    println!("After updates: ({}, {})", point.x, point.y);

    point.update_x(2.0);
    point.update_y(2.0);
    println!("After more updates: ({}, {})", point.x, point.y);

    println!(
        "History: {} past states, {} future states",
        point.past_len(),
        point.future_len()
    );

    // Undo twice
    point.undo();
    point.undo();
    println!("After 2 undos: ({}, {})", point.x, point.y);
    println!(
        "History: {} past states, {} future states",
        point.past_len(),
        point.future_len()
    );

    // Create a branch by making a new change
    println!("\nCreating new branch...");
    point.update_x(5.0);
    point.update_y(5.0);
    println!("After branch: ({}, {})", point.x, point.y);
    println!(
        "History: {} past states, {} future states (redo cleared!)",
        point.past_len(),
        point.future_len()
    );

    // Example 3: Game State with history limits
    println!("\n--- Example 3: Game State (limited history) ---");
    let mut game = GameState::from_fields_with_capacity(
        0,
        1,
        "Player1".to_string(),
        3, // Only keep 3 history states
    );

    println!(
        "Initial: score={}, level={}, player={}",
        game.score, game.level, game.player_name
    );

    // Make many updates
    for i in 1..=5 {
        game.update_score((i * 100) as u32);
        println!("Score updated to: {}", game.score);
    }

    println!(
        "\nHistory size: {} (limited to {})",
        game.past_len(),
        game.max_history()
    );

    // Try to undo all
    println!("\nUndoing all possible states...");
    let mut undo_count = 0;
    while game.can_undo() {
        game.undo();
        undo_count += 1;
        println!("Undo #{}: score={}", undo_count, game.score);
    }

    println!(
        "\nTotal undos possible: {} (due to history limit)",
        undo_count
    );

    // Example 4: Type Safety
    println!("\n--- Example 4: Type Safety ---");
    let mut test_counter = Counter::from_fields(0, "Test".to_string());

    // Compile-time type checking!
    test_counter.update_value(42); // Works - correct type
    test_counter.update_name("New Name".to_string()); // Works - correct type

    // These would fail at compile time:
    // test_counter.update_value("not a number"); // ERROR: expected i32, found &str
    // test_counter.update_name(42); // ERROR: expected String, found i32

    println!("Type-safe updates completed!");
    println!("Value: {}, Name: {}", test_counter.value, test_counter.name);

    // Example 5: History management
    println!("\n--- Example 5: History Management ---");
    let mut managed = Point::from_fields(0.0, 0.0);

    for i in 1..=5 {
        managed.update_x(i as f64);
    }

    println!("Can undo: {}", managed.can_undo());
    println!("Can redo: {}", managed.can_redo());
    println!("Past states: {}", managed.past_len());

    println!("\nClearing history...");
    managed.clear_history();
    println!("Can undo: {}", managed.can_undo());
    println!("Past states: {}", managed.past_len());
    println!("Current state preserved: ({}, {})", managed.x, managed.y);

    println!("\n=== All examples completed! ===");
}
