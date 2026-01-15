# Undo Tree - Project Summary

## Overview

Undo Tree is a Rust library that provides automatic undo/redo functionality for structs through an attribute macro. All state history is stored in hidden fields within the struct itself, and all updates are intercepted through the `UndoTree` trait.

## Architecture

### Components

1. **`undo-tree` (Runtime Library)**
   - Core trait definitions and data structures
   - `UndoTree` trait for undo/redo operations
   - `UndoHistory<T>` for managing state snapshots
   - `StateSnapshot<T>` for individual state records

2. **`undo-tree-derive` (Procedural Macro)**
   - `#[undo_tree]` attribute macro for transforming structs
   - Generates inner struct to hold actual data
   - Implements `Deref` for transparent field access
   - Creates helper constructors (`from_fields`, `from_fields_with_capacity`)

### How It Works

When you apply `#[undo_tree]` to a struct:

```rust
#[undo_tree]
#[derive(Clone)]
struct MyStruct {
    field1: Type1,
    field2: Type2,
}
```

The macro generates:

1. **Inner Struct**: `MyStructInner` containing the actual fields
2. **Wrapper Struct**: `MyStruct` with a hidden `__undo_history` field
3. **Deref Implementation**: Allows transparent read access to fields
4. **UndoTree Implementation**: Provides undo/redo functionality
5. **Helper Constructors**: `from_fields()` and `from_fields_with_capacity()`

### State Management

- **History Storage**: Uses `VecDeque` for efficient push/pop operations
- **Branching**: Creating a new change after undo clears the redo history
- **Memory Control**: Configurable max history size prevents unbounded growth
- **Snapshot Model**: Each change creates a full clone of the struct state

## Key Features

✅ **Zero Boilerplate**: Just add `#[undo_tree]` attribute
✅ **Compile-Time Type Safety**: Generated typed update methods
✅ **Self-Contained**: History stored within the struct
✅ **Transparent Access**: Read fields directly via `Deref`
✅ **Branching Support**: New changes after undo create new branches
✅ **Memory Control**: Configurable history limits
✅ **Trait Propagation**: Derives automatically applied to inner struct

## API Surface

### Generated Methods (per field)

- `update_<field_name>(&mut self, value: FieldType)` - Type-safe field update

### Trait Methods

- `new(initial: Self) -> Self` - Create with default history (100)
- `with_capacity(initial: Self, max_history: usize) -> Self` - Custom history size
- `undo(&mut self) -> bool` - Undo last change
- `redo(&mut self) -> bool` - Redo last undone change
- `can_undo(&self) -> bool` - Check if undo available
- `can_redo(&self) -> bool` - Check if redo available
- `clear_history(&mut self)` - Clear all history
- `past_len(&self) -> usize` - Count of past states
- `future_len(&self) -> usize` - Count of future states
- `max_history(&self) -> usize` - Get max history size
- `set_max_history(&mut self, max: usize)` - Set max history size

### Generated Constructors

- `from_fields(field1, field2, ...) -> Self` - Ergonomic constructor
- `from_fields_with_capacity(field1, field2, ..., max_history: usize) -> Self` - With custom limit

### Why Typed Update Methods?

Instead of a generic `update_field(name: &str, value: Box<dyn Any>)`, we generate typed methods:
- **Compile-time type checking** - Errors caught during compilation, not runtime
- **Better IDE support** - Autocomplete shows all available update methods
- **No boxing overhead** - Direct value passing, no `Box<dyn Any>`
- **Cleaner API** - `update_value(10)` vs `update_field("value", Box::new(10))`

## Design Decisions

### Why Attribute Macro Instead of Derive?

Derive macros cannot modify the struct definition itself - they can only add implementations. Since we need to replace the struct with a wrapper containing `__undo_history`, an attribute macro is required.

### Why Clone for Every Update?

This provides:
- Simple, predictable semantics
- Thread-safe snapshots (if using Arc)
- Easy rollback without complex diffing
- Clear memory usage model

Trade-off: Higher memory usage for large structs.

### Why Generated Typed Methods?

This provides compile-time type safety and better ergonomics. Benefits:
- Type errors caught at compile time, not runtime
- No need for `Box<dyn Any>` - direct value passing
- Better IDE autocomplete and documentation
- Cleaner, more idiomatic Rust code

### Why VecDeque?

- O(1) push/pop at both ends (efficient undo/redo)
- Efficient memory management with front popping
- Simple iteration for history trimming

## Usage Examples

### Basic Usage

```rust
use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone)]
struct Document {
    title: String,
    content: String,
}

let mut doc = Document::from_fields("Title".into(), "Content".into());
doc.update_content("New content".into());  // Type-safe!
doc.undo(); // Revert to original content
doc.redo(); // Restore change
```

### With History Limit

```rust
let mut doc = Document::from_fields_with_capacity(
    "Title".into(), 
    "Content".into(),
    50  // Keep only 50 states
);
```

### Type Safety

```rust
// Compile-time type checking - no error handling needed!
doc.update_content("new".into());  // ✓ Compiles
// doc.update_content(42);         // ✗ Compile error: expected String, found i32
```

## Testing

- **Unit Tests**: Core `UndoHistory` functionality (3 tests)
- **Integration Tests**: Macro-generated code (12 tests)
- **Examples**: `basic.rs` and `tree.rs` demonstrating usage

All tests pass with 100% success rate.

## Performance Considerations

- **Time Complexity**:
  - Update: O(n) where n is struct size (due to clone)
  - Undo/Redo: O(1)
  - History access: O(1)

- **Space Complexity**: O(k * n) where k is max history and n is struct size

- **Optimization Strategies**:
  - Set reasonable `max_history` limits
  - Use `Arc<T>` for expensive-to-clone fields
  - Call `clear_history()` periodically if needed

## Requirements

- Rust 2021 edition or later
- Struct must implement `Clone`
- All fields must be `Clone + 'static`
- Only named structs supported (not tuple/unit structs)

## Future Enhancements

Potential improvements:
- Diff-based storage instead of full snapshots
- Async-safe operations
- Serialization support for persistence
- Time-travel debugging features
- Custom branching strategies
- Compression for old states

## Documentation

- `README.md` - Main documentation with API reference
- `GETTING_STARTED.md` - Tutorial for new users
- `examples/basic.rs` - Simple calculator example
- `examples/tree.rs` - Comprehensive feature demonstration
- Inline documentation in source code

## License

Dual-licensed under MIT or Apache 2.0