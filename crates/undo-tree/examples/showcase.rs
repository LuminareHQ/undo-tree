use undo_tree::{undo_tree, UndoTree};

/// A text editor with multiple fields
#[undo_tree]
#[derive(Clone, Debug)]
struct Editor {
    content: String,
    cursor_position: usize,
    line_count: usize,
    is_modified: bool,
    filename: String,
}

/// A game character with various attributes
#[undo_tree]
#[derive(Clone, Debug)]
struct Character {
    name: String,
    health: i32,
    mana: i32,
    level: u32,
    position_x: f64,
    position_y: f64,
    is_alive: bool,
}

fn main() {
    println!("=== Undo Tree Showcase: Type-Safe Updates ===\n");

    // Example 1: Text Editor Simulation
    println!("--- Example 1: Text Editor ---");
    let mut editor = Editor::from_fields(String::new(), 0, 1, false, "untitled.txt".to_string());

    println!("Initial state:");
    println!("  {}\n", editor);

    // Type-safe updates - compile-time checked!
    println!("Typing text...");
    editor.update_content("Hello, World!".to_string());
    editor.update_cursor_position(13);
    editor.update_is_modified(true);

    println!("After typing:");
    println!("  Content: {:?}", editor.content);
    println!("  Cursor: {}", editor.cursor_position);
    println!("  Modified: {}\n", editor.is_modified);

    println!("Adding more text...");
    editor.update_content("Hello, World!\nThis is line 2.".to_string());
    editor.update_line_count(2);
    editor.update_cursor_position(32);

    println!("After adding line:");
    println!("  Lines: {}", editor.line_count);
    println!("  Cursor: {}\n", editor.cursor_position);

    println!("Saving file...");
    editor.update_filename("hello.txt".to_string());
    editor.update_is_modified(false);

    println!("After save:");
    println!("  Filename: {}", editor.filename);
    println!("  Modified: {}\n", editor.is_modified);

    // Demonstrate undo/redo
    println!("Undoing changes...");
    editor.undo(); // Revert is_modified
    editor.undo(); // Revert filename
    println!("  Filename: {}", editor.filename);
    println!("  Modified: {}\n", editor.is_modified);

    println!("Redoing changes...");
    editor.redo();
    editor.redo();
    println!("  Filename: {}", editor.filename);
    println!("  Modified: {}\n", editor.is_modified);

    // Example 2: Game Character
    println!("\n--- Example 2: Game Character ---");
    let mut character = Character::from_fields("Hero".to_string(), 100, 50, 1, 0.0, 0.0, true);

    println!("Character created:");
    println!("  Name: {}", character.name);
    println!("  Health: {}", character.health);
    println!("  Mana: {}", character.mana);
    println!("  Level: {}", character.level);
    println!(
        "  Position: ({}, {})\n",
        character.position_x, character.position_y
    );

    // Simulate combat
    println!("Combat sequence:");

    println!("  Cast spell (costs 10 mana)...");
    character.update_mana(40);

    println!("  Take damage (20 HP)...");
    character.update_health(80);

    println!("  Move to new position...");
    character.update_position_x(10.5);
    character.update_position_y(7.3);

    println!("  After combat:");
    println!("    Health: {}", character.health);
    println!("    Mana: {}", character.mana);
    println!(
        "    Position: ({}, {})\n",
        character.position_x, character.position_y
    );

    // Level up!
    println!("  Level up!");
    character.update_level(2);
    character.update_health(100); // Restore health
    character.update_mana(60); // Increase max mana

    println!("  After level up:");
    println!("    Level: {}", character.level);
    println!("    Health: {}", character.health);
    println!("    Mana: {}\n", character.mana);

    // Demonstrate history
    println!("History stats:");
    println!("  Past states: {}", character.past_len());
    println!("  Can undo: {}", character.can_undo());
    println!("  Can redo: {}\n", character.can_redo());

    // Undo entire combat sequence
    println!("Undoing combat sequence...");
    while character.past_len() > 0 {
        character.undo();
    }

    println!("Back to initial state:");
    println!("  Health: {}", character.health);
    println!("  Mana: {}", character.mana);
    println!("  Level: {}", character.level);
    println!(
        "  Position: ({}, {})\n",
        character.position_x, character.position_y
    );

    // Example 3: Type Safety Demonstration
    println!("\n--- Example 3: Compile-Time Type Safety ---");
    println!("The following updates are type-safe at COMPILE TIME:");
    println!();

    let mut demo = Character::from_fields("Demo".to_string(), 100, 50, 1, 0.0, 0.0, true);

    // All these updates are type-checked at compile time
    demo.update_name("TypeSafe".to_string()); // String
    demo.update_health(95); // i32
    demo.update_mana(45); // i32
    demo.update_level(2); // u32
    demo.update_position_x(1.5); // f64
    demo.update_position_y(2.5); // f64
    demo.update_is_alive(true); // bool

    dbg!(&demo);

    println!("✓ All updates succeeded with correct types!");
    println!();
    println!("The following would NOT compile (type errors):");
    println!("  // demo.update_health(\"not a number\");  // ERROR: expected i32");
    println!("  // demo.update_level(-1);                 // ERROR: expected u32");
    println!("  // demo.update_position_x(\"5.0\");        // ERROR: expected f64");
    println!("  // demo.update_name(42);                  // ERROR: expected String");
    println!();
    println!("Type safety is enforced at COMPILE TIME, not runtime!");
    println!("This means bugs are caught before your code even runs.");

    // Example 4: Method Autocomplete
    println!("\n--- Example 4: IDE Support ---");
    println!("When you type 'character.update_', your IDE shows:");
    println!("  • update_name(name: String)");
    println!("  • update_health(health: i32)");
    println!("  • update_mana(mana: i32)");
    println!("  • update_level(level: u32)");
    println!("  • update_position_x(position_x: f64)");
    println!("  • update_position_y(position_y: f64)");
    println!("  • update_is_alive(is_alive: bool)");
    println!();
    println!("Each method signature shows the exact type needed!");
    println!("No guessing, no runtime errors, no documentation lookup required.");

    println!("\n=== Showcase Complete! ===");
}
