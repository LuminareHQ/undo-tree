# Implementation Notes

## Overview

This document describes the implementation details of the Undo Tree library, which provides automatic undo/redo functionality for Rust structs through procedural macros.

## Core Design

### Attribute Macro Approach

We use an **attribute macro** (`#[undo_tree]`) rather than a derive macro because:

1. **Struct Transformation Required**: We need to transform the struct definition itself, not just add implementations
2. **Hidden Field Addition**: The `__undo_history` field must be added to the struct
3. **Inner Struct Generation**: We create a separate `*Inner` struct to hold the actual data

Derive macros can only add trait implementations, not modify the struct itself.

### Struct Transformation

Given this input:

```rust
#[undo_tree]
#[derive(Clone, Debug)]
struct Counter {
    value: i32,
    name: String,
}
```

The macro generates:

```rust
// Inner struct with actual fields
#[derive(Clone, Debug)]
struct CounterInner {
    value: i32,
    name: String,
}

// Wrapper struct with history
struct Counter {
    __undo_history: UndoHistory<CounterInner>,
}

// Deref for transparent access
impl Deref for Counter {
    type Target = CounterInner;
    fn deref(&self) -> &Self::Target {
        self.__undo_history.current()
    }
}

// UndoTree trait implementation
impl UndoTree for Counter {
    fn undo(&mut self) -> bool { ... }
    fn redo(&mut self) -> bool { ... }
    // ... other methods
}

// Generated typed update methods
impl Counter {
    pub fn update_value(&mut self, value: i32) {
        let mut new_state = self.__undo_history.current().clone();
        new_state.value = value;
        self.__undo_history.record(new_state);
    }
    
    pub fn update_name(&mut self, value: String) {
        let mut new_state = self.__undo_history.current().clone();
        new_state.name = value;
        self.__undo_history.record(new_state);
    }
}

// Helper constructors
impl Counter {
    pub fn from_fields(value: i32, name: String) -> Self {
        let inner = CounterInner { value, name };
        Self {
            __undo_history: UndoHistory::new(inner),
        }
    }
}
```

## Key Implementation Details

### 1. Typed Update Methods

**Decision**: Generate `update_<field_name>` methods instead of a generic `update_field` method.

**Benefits**:
- Compile-time type checking (errors caught during build, not at runtime)
- No `Box<dyn Any>` overhead
- Better IDE autocomplete
- No need for error handling (can't fail)
- More idiomatic Rust

**Implementation**:
```rust
let update_methods = field_names
    .iter()
    .zip(field_types.iter())
    .map(|(field_name, field_type)| {
        let method_name = Ident::new(&format!("update_{}", field_name), field_name.span());
        quote! {
            pub fn #method_name(&mut self, value: #field_type) {
                let mut new_state = self.__undo_history.current().clone();
                new_state.#field_name = value;
                self.__undo_history.record(new_state);
            }
        }
    });
```

### 2. Deref Implementation

**Purpose**: Allows transparent read-only access to fields.

```rust
impl Deref for Counter {
    type Target = CounterInner;
    fn deref(&self) -> &Self::Target {
        self.__undo_history.current()
    }
}
```

This enables:
```rust
let value = counter.value;  // Direct field access
let name = &counter.name;   // Borrowing works
```

**Note**: No `DerefMut` implementation - this ensures all mutations go through the update methods, maintaining history integrity.

### 3. History Storage

**Data Structure**: `VecDeque<StateSnapshot<T>>`

```rust
pub struct UndoHistory<T> {
    past: VecDeque<StateSnapshot<T>>,     // Undo stack
    current: StateSnapshot<T>,             // Current state
    future: VecDeque<StateSnapshot<T>>,   // Redo stack
    max_history: usize,
}
```

**Operations**:
- `record(new_state)`: Pushes current to past, clears future, sets new current
- `undo()`: Pops from past, pushes current to future, restores popped state
- `redo()`: Pops from future, pushes current to past, restores popped state

**Memory Management**: When past exceeds `max_history`, oldest entries are removed via `pop_front()`.

### 4. Trait Propagation

Derive attributes from the outer struct are automatically propagated to the inner struct:

```rust
let mut inner_derives = Vec::new();
for attr in attrs {
    if attr.path().is_ident("derive") {
        inner_derives.push(attr.clone());
    }
}
```

This ensures traits like `PartialEq`, `Debug`, etc. work correctly on both structs.

### 5. Generics Support

The macro preserves generics from the original struct:

```rust
let generics = &input.generics;
let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

impl #impl_generics UndoTree for #name #ty_generics #where_clause { ... }
```

This allows the macro to work with generic structs (though not extensively tested).

## Snapshot Model

**Choice**: Full struct clones for each state.

**Advantages**:
- Simple implementation
- Predictable behavior
- Thread-safe snapshots possible
- Easy rollback
- No complex diffing logic

**Disadvantages**:
- Higher memory usage for large structs
- Clone cost on every update

**Mitigations**:
- Configurable `max_history` to limit memory
- Users can use `Arc<T>` for expensive-to-clone fields
- `clear_history()` to free memory when needed

## Branching Model

When a new change is made after undo:
1. Current state is moved to past
2. Future (redo) history is **cleared**
3. New state becomes current

This prevents confusing tree structures and follows standard undo/redo semantics.

```rust
pub fn record(&mut self, new_state: T) {
    let old_current = std::mem::replace(&mut self.current, StateSnapshot { state: new_state });
    self.past.push_back(old_current);
    self.future.clear();  // Branch point - clear redo
    
    // Trim history if needed
    if self.past.len() > self.max_history {
        self.past.pop_front();
    }
}
```

## Safety Considerations

### Unsafe Code

The implementation uses `unsafe` in two places for type transmutation:

```rust
fn history(&self) -> &UndoHistory<Self> {
    unsafe {
        &*((&self.__undo_history) as *const UndoHistory<Inner>
            as *const UndoHistory<Self>)
    }
}
```

**Justification**: `UndoHistory<Inner>` and `UndoHistory<Self>` have identical memory layout. The `Self` type is just a wrapper containing `UndoHistory<Inner>`, so this transmutation is safe.

**Alternative**: This could be avoided by not exposing `history()` and `history_mut()` methods, but they're useful for advanced use cases.

## Performance Characteristics

- **Update**: O(n) where n = struct size (due to clone)
- **Undo**: O(1)
- **Redo**: O(1)
- **History Query**: O(1)
- **Space**: O(k × n) where k = max_history, n = struct size

## Testing Strategy

1. **Unit Tests**: Core `UndoHistory` functionality
2. **Integration Tests**: Macro-generated code with real structs
3. **Examples**: End-to-end usage demonstrations
4. **Compile Tests**: Type safety (commented out code that shouldn't compile)

## Future Enhancements

Potential improvements (not currently implemented):

1. **Diff-Based Storage**: Store deltas instead of full snapshots
2. **Lazy Cloning**: Use copy-on-write semantics
3. **Async Support**: Async-safe undo/redo operations
4. **Serialization**: Save/load history to/from disk
5. **Custom Branching**: Support for true tree structures with multiple branches
6. **Compression**: Compress old history entries
7. **Field-Level Updates**: Track which fields changed for better granularity

## Limitations

1. **No Tuple/Unit Structs**: Only named structs supported
2. **Requires Clone**: All fields must implement `Clone`
3. **No Direct Mutation**: Fields are read-only via `Deref`
4. **Memory Usage**: Full clones can be expensive for large structs
5. **No Generics Testing**: Generic structs may work but aren't extensively tested

## API Design Decisions

### Why `from_fields` constructors?

Instead of requiring users to construct the full struct, we generate ergonomic constructors:

```rust
// Generated
Counter::from_fields(0, "Name".into())

// Instead of requiring
Counter::new(Counter { value: 0, name: "Name".into() })
```

This is more ergonomic and follows the builder pattern.

### Why no `DerefMut`?

If we implemented `DerefMut`, users could mutate fields directly:

```rust
counter.value = 42;  // Would bypass undo system!
```

By only implementing `Deref`, we ensure all mutations go through the update methods, maintaining history integrity.

### Why separate `UndoTree` trait?

The trait provides a common interface for undo/redo operations, allowing:
- Generic code that works with any undo-enabled type
- Testing without macro dependencies
- Extension points for custom implementations

## Conclusion

The implementation balances simplicity, safety, and usability. The typed update methods provide excellent compile-time safety while keeping the API clean and ergonomic. The snapshot model trades memory for simplicity and correctness.