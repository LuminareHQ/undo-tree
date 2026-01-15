# Undo Tree

A Rust library for adding undo/redo functionality to structs through an attribute macro. All state history is stored in hidden fields within the struct itself, and all updates are intercepted through the `UndoTree` trait.

## Features

- 🚀 **Easy to use** - Just add `#[undo_tree]` to your struct
- 📦 **Self-contained** - History stored directly in the struct as hidden fields
- 🔒 **Type-safe** - All updates are type-checked at runtime
- 🌳 **Branching support** - Creating a new change after undo clears the redo history
- ⚡ **Configurable** - Set maximum history size to control memory usage
- 🎯 **Zero boilerplate** - No manual trait implementation needed

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
undo-tree = "0.1.0"
```

## Quick Start

```rust
use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone, Debug)]
struct Counter {
    value: i32,
    name: String,
}

fn main() {
    // Create a new instance with undo/redo support
    let mut counter = Counter::from_fields(0, "MyCounter".to_string());

    // Access fields directly (read-only)
    println!("Value: {}", counter.value);

    // Update fields with type-safe methods
    counter.update_value(10);  // Compile-time type checking!
    counter.update_value(20);
    
    println!("Current value: {}", counter.value); // 20

    // Undo changes
    counter.undo();
    println!("After undo: {}", counter.value); // 10

    counter.undo();
    println!("After undo: {}", counter.value); // 0

    // Redo changes
    counter.redo();
    println!("After redo: {}", counter.value); // 10
}
```

## How It Works

When you apply the `#[undo_tree]` attribute macro, it:

1. Creates an internal `*Inner` struct that holds your actual fields
2. Transforms your struct to contain a hidden `__undo_history` field
3. Implements `Deref` so you can access fields directly (read-only)
4. Implements the `UndoTree` trait for state management
5. Provides helper constructors like `from_fields()` and `from_fields_with_capacity()`

### Before Macro

```rust
#[undo_tree]
#[derive(Clone)]
struct Counter {
    value: i32,
    name: String,
}
```

### After Macro (conceptually)

```rust
#[derive(Clone)]
struct CounterInner {
    value: i32,
    name: String,
}

struct Counter {
    __undo_history: UndoHistory<CounterInner>,
}

impl Deref for Counter {
    type Target = CounterInner;
    fn deref(&self) -> &Self::Target {
        self.__undo_history.current()
    }
}

impl UndoTree for Counter {
    // ... implementation ...
}

impl Counter {
    fn from_fields(value: i32, name: String) -> Self { /* ... */ }
    fn from_fields_with_capacity(value: i32, name: String, max_history: usize) -> Self { /* ... */ }
}
```

## API Reference

### Generated Methods

The `#[undo_tree]` macro automatically generates:

#### Constructors

- `fn from_fields(field1, field2, ...) -> Self` - Create with default history size (100)
- `fn from_fields_with_capacity(field1, field2, ..., max_history: usize) -> Self` - Create with custom history size

#### Update Methods

For each field in your struct, a typed update method is generated:

- `fn update_<field_name>(&mut self, value: FieldType)` - Type-safe field update with automatic history recording

Example: A struct with `value: i32` and `name: String` will have:
- `fn update_value(&mut self, value: i32)`
- `fn update_name(&mut self, value: String)`

### UndoTree Trait

You can also use the trait methods for construction:

- `fn new(initial: Self) -> Self` - Create with default history size (100)
- `fn with_capacity(initial: Self, max_history: usize) -> Self` - Create with custom history size

#### Undo/Redo

- `fn undo(&mut self) -> bool` - Undo the last change (returns `true` if successful)
- `fn redo(&mut self) -> bool` - Redo the last undone change (returns `true` if successful)
- `fn can_undo(&self) -> bool` - Check if undo is available
- `fn can_redo(&self) -> bool` - Check if redo is available

#### History Management

- `fn past_len(&self) -> usize` - Get number of past states
- `fn future_len(&self) -> usize` - Get number of future states (redo)
- `fn clear_history(&mut self)` - Clear all history (keeps current state)
- `fn max_history(&self) -> usize` - Get maximum history size
- `fn set_max_history(&mut self, max: usize)` - Set maximum history size

## Examples

### Example 1: Simple Counter

```rust
use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone)]
struct Counter {
    value: i32,
}

let mut counter = Counter::from_fields(0);

counter.update_value(5);
counter.update_value(10);

assert_eq!(counter.value, 10);
counter.undo();
assert_eq!(counter.value, 5);
counter.redo();
assert_eq!(counter.value, 10);
```

### Example 2: Point with Coordinates

```rust
#[undo_tree]
#[derive(Clone)]
struct Point {
    x: f64,
    y: f64,
}

let mut point = Point::from_fields(0.0, 0.0);

point.update_x(1.0);
point.update_y(2.0);

assert_eq!(point.x, 1.0);
assert_eq!(point.y, 2.0);

// Undo twice to get back to origin
point.undo();
point.undo();
assert_eq!(point.x, 0.0);
assert_eq!(point.y, 0.0);
```

### Example 3: Branching History

When you undo and then make a new change, the redo history is cleared (creating a new branch):

```rust
let mut counter = Counter::from_fields(0);

counter.update_value(10);
counter.update_value(20);

counter.undo(); // value = 10
assert!(counter.can_redo());

// Create a new branch
counter.update_value(15);
assert!(!counter.can_redo()); // Redo history cleared!
```

### Example 4: Limited History

Control memory usage by limiting history size:

```rust
let mut counter = Counter::from_fields_with_capacity(0, 3);

for i in 1..=10 {
    counter.update_value(i);
}

// Can only undo 3 times
assert_eq!(counter.past_len(), 3);
```

### Example 5: Compile-Time Type Safety

```rust
let mut counter = Counter::from_fields(0);

// Type-safe updates - these compile
counter.update_value(42);
assert_eq!(counter.value, 42);

// These would fail at compile time (not runtime!):
// counter.update_value("not a number"); // ERROR: expected i32, found &str
// counter.update_value(3.14); // ERROR: expected i32, found f64
```

## Requirements

- Your struct must implement or derive `Clone`
- All fields must implement `Clone` and be `'static`
- Only named structs are supported (not tuple structs or unit structs)

## Limitations

- Field access is read-only through `Deref`. Use `update_<field>()` methods to modify fields.
- History is stored in memory; very large structs or long histories may use significant memory
- Each update creates a full clone of the struct state

## Performance Considerations

- Each update clones the entire struct state
- History is stored as a `VecDeque` of state snapshots
- Consider setting a reasonable `max_history` for memory-constrained environments
- For large structs, consider using `Arc` or similar for expensive-to-clone fields

## Advanced Usage

### Direct History Access

```rust
let counter = Counter::from_fields(0);

// Access the underlying history
let history = counter.history();
println!("Past states: {}", history.past_len());
println!("Can undo: {}", history.can_undo());
```

### Custom History Management

```rust
let mut counter = Counter::from_fields(0);

// Make changes
counter.update_value(10);
counter.update_value(20);

// Clear history but keep current state
counter.clear_history();
assert!(!counter.can_undo());
assert_eq!(counter.value, 20);

// Adjust history size dynamically
counter.set_max_history(50);
```

## Testing

Run the test suite:

```bash
cargo test
```

Run the examples:

```bash
cargo run --example tree
```

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

This library provides a convenient way to add undo/redo functionality to Rust structs without requiring external state management or complex architecture changes.