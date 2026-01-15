# Getting Started with Undo Tree

This guide will help you get started with the Undo Tree library for adding undo/redo functionality to your Rust structs.

## Installation

Add the following to your `Cargo.toml`:

```toml
[dependencies]
undo-tree = "0.1.0"
```

## Basic Usage

### Step 1: Add the attribute macro

Import the necessary items and add the `#[undo_tree]` attribute to your struct:

```rust
use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone)]
struct Document {
    title: String,
    content: String,
}
```

**Important**: Your struct must implement `Clone`. Add `#[derive(Clone)]` if it doesn't already.

### Step 2: Create an instance

Use the generated `from_fields()` constructor:

```rust
let mut doc = Document::from_fields(
    "My Document".to_string(),
    "Hello, world!".to_string()
);
```

### Step 3: Update fields

Use the generated type-safe `update_<field>()` methods to make changes:

```rust
doc.update_content("Updated content!".to_string());
```

### Step 4: Access fields

Fields are accessible directly (read-only):

```rust
println!("Title: {}", doc.title);
println!("Content: {}", doc.content);
```

### Step 5: Undo and Redo

```rust
// Undo the last change
doc.undo();
println!("After undo: {}", doc.content); // "Hello, world!"

// Redo the change
doc.redo();
println!("After redo: {}", doc.content); // "Updated content!"
```

## Complete Example

```rust
use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone)]
struct TextEditor {
    filename: String,
    content: String,
    cursor_pos: usize,
}

fn main() {
    // Create a new document
    let mut editor = TextEditor::from_fields(
        "untitled.txt".to_string(),
        String::new(),
        0
    );

    // Make some edits using type-safe methods
    editor.update_content("First line".to_string());
    println!("Content: {}", editor.content);

    editor.update_content("First line\nSecond line".to_string());
    println!("Content: {}", editor.content);

    editor.update_filename("document.txt".to_string());
    println!("Filename: {}", editor.filename);

    // Undo changes
    println!("\nUndoing...");
    editor.undo(); // Revert filename
    println!("Filename: {}", editor.filename); // "untitled.txt"

    editor.undo(); // Revert content
    println!("Content: {}", editor.content); // "First line"

    // Redo changes
    println!("\nRedoing...");
    editor.redo();
    println!("Content: {}", editor.content); // "First line\nSecond line"
}
```

## Common Patterns

### Checking if undo/redo is available

```rust
if doc.can_undo() {
    doc.undo();
} else {
    println!("Nothing to undo!");
}

if doc.can_redo() {
    doc.redo();
} else {
    println!("Nothing to redo!");
}
```

### Limiting history size

To control memory usage, specify a maximum history size:

```rust
let mut doc = Document::from_fields_with_capacity(
    "Title".to_string(),
    "Content".to_string(),
    50  // Keep only 50 history entries
);
```

### Clearing history

To clear all undo/redo history while keeping the current state:

```rust
doc.clear_history();
```

### Inspecting history

```rust
println!("Past states: {}", doc.past_len());
println!("Future states: {}", doc.future_len());
println!("Max history: {}", doc.max_history());
```

## Type Safety

The generated `update_<field>()` methods provide compile-time type checking:

```rust
// These compile successfully - correct types
doc.update_content("New content".to_string());
doc.update_cursor_pos(42_usize);

// These would fail at compile time (not runtime!):
// doc.update_content(42); // ERROR: expected String, found i32
// doc.update_cursor_pos("not a number"); // ERROR: expected usize, found &str
// doc.update_nonexistent(value); // ERROR: no method named 'update_nonexistent'
```

This is a major advantage over runtime type checking - errors are caught during compilation!

## Best Practices

### 1. Type safety is automatic

The compiler ensures you pass the correct type:

```rust
// Good - compiler accepts this
doc.update_cursor_pos(5_usize);

// Bad - compiler rejects this
// doc.update_cursor_pos(5_i32); // Compile error!
```

### 2. Updates never fail

Since types are checked at compile time, updates can't fail:

```rust
// Production code - no error handling needed!
doc.update_content(new_content);

// Tests - just call the method
doc.update_content(test_content);
```

### 3. Set reasonable history limits

For production applications, consider limiting history size:

```rust
// Good for memory-constrained environments
let doc = Document::from_fields_with_capacity(
    "Title".to_string(),
    "Content".to_string(),
    100  // Reasonable limit
);
```

### 4. Consider field access patterns

Fields are read-only through `Deref`. This is intentional to ensure all changes go through the undo system:

```rust
// Good - reading is fine
let title = &doc.title;

// Not possible - fields are read-only
// doc.title = "New title".to_string(); // This won't compile!

// Good - use the type-safe update method
doc.update_title("New title".to_string());
```

## Advanced Features

### Working with complex types

The macro works with any `Clone + 'static` types:

```rust
#[undo_tree]
#[derive(Clone)]
struct ComplexState {
    tags: Vec<String>,
    metadata: HashMap<String, String>,
    created_at: SystemTime,
}
```

### Deriving additional traits

You can derive additional traits, and they'll be automatically applied to the inner struct:

```rust
#[undo_tree]
#[derive(Clone, Debug, PartialEq, Eq)]
struct MyStruct {
    value: i32,
}
```

### Branching behavior

When you undo and then make a new change, the redo history is cleared (creating a new branch):

```rust
doc.update_field("content", Box::new("Version 1".to_string())).unwrap();
doc.update_field("content", Box::new("Version 2".to_string())).unwrap();
doc.undo(); // Back to Version 1

// Can redo to Version 2
assert!(doc.can_redo());

// Make a new change - creates a branch
doc.update_field("content", Box::new("Version 3".to_string())).unwrap();

// Can no longer redo to Version 2!
assert!(!doc.can_redo());
```

## Next Steps

- Check out the [examples](examples/) directory for more complete examples
- Read the [README](README.md) for detailed API documentation
- Run the examples: `cargo run --example tree`

## Troubleshooting

### "the trait `Clone` is not implemented"

Make sure your struct derives `Clone`:

```rust
#[undo_tree]
#[derive(Clone)]  // Add this!
struct MyStruct { /* ... */ }
```

### "no method named `update_...`"

Make sure you're using the correct field name. The method name is `update_` followed by the field name:

```rust
struct MyStruct {
    my_field: i32,  // generates update_my_field()
}

// Correct
my_struct.update_my_field(42);

// Wrong - typo in field name
// my_struct.update_myfield(42); // ERROR!
```

### Type mismatch compile errors

The compiler will tell you if you pass the wrong type:

```rust
struct MyStruct {
    value: i32,
}

// my_struct.update_value("string"); // ERROR: expected i32, found &str
```

Just pass the correct type as shown in the error message.

### Large memory usage

If your struct is large or you have a long history, consider:
- Using `from_fields_with_capacity()` with a smaller history limit
- Calling `clear_history()` periodically
- Using `set_max_history()` to adjust the limit dynamically

## Getting Help

If you encounter issues or have questions:
- Check the [README](README.md) for detailed documentation
- Look at the [integration tests](tests/integration.rs) for usage examples
- File an issue on the project repository