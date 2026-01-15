# API Comparison: Before and After

This document shows the improvements made by switching from a generic `update_field` method to typed `update_<field_name>` methods.

## Old API (Generic update_field)

### Usage

```rust
use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone)]
struct Counter {
    value: i32,
    name: String,
}

let mut counter = Counter::from_fields(0, "MyCounter".to_string());

// Old API - runtime type checking
counter.update_field("value", Box::new(10)).unwrap();
counter.update_field("name", Box::new("NewName".to_string())).unwrap();

// Runtime errors possible
match counter.update_field("value", Box::new("not a number".to_string())) {
    Err(e) => println!("Runtime error: {}", e),
    Ok(_) => unreachable!(),
}
```

### Problems

❌ **Runtime Type Checking**: Type errors only caught at runtime  
❌ **Boxing Overhead**: Every value must be wrapped in `Box<dyn Any>`  
❌ **Error Handling**: Must handle `Result` for every update  
❌ **No IDE Support**: Method signatures don't show available fields  
❌ **String Literals**: Field names as strings, prone to typos  
❌ **Poor Autocomplete**: Generic method doesn't help IDE suggest fields  

## New API (Typed Methods)

### Usage

```rust
use undo_tree::{undo_tree, UndoTree};

#[undo_tree]
#[derive(Clone)]
struct Counter {
    value: i32,
    name: String,
}

let mut counter = Counter::from_fields(0, "MyCounter".to_string());

// New API - compile-time type checking
counter.update_value(10);
counter.update_name("NewName".to_string());

// Compile-time errors - won't even build!
// counter.update_value("not a number"); // ERROR: expected i32, found &str
// counter.update_name(42);              // ERROR: expected String, found i32
// counter.update_typo(value);           // ERROR: no method named `update_typo`
```

### Advantages

✅ **Compile-Time Type Safety**: Type errors caught during compilation  
✅ **No Boxing**: Direct value passing, zero overhead  
✅ **No Error Handling**: Updates cannot fail (types are checked at compile time)  
✅ **Excellent IDE Support**: Autocomplete shows all `update_*` methods  
✅ **Type Signatures**: IDE shows exact parameter types  
✅ **Catch Typos**: Method name typos caught at compile time  

## Side-by-Side Comparison

### Simple Update

**Old API:**
```rust
counter.update_field("value", Box::new(42)).unwrap();
```

**New API:**
```rust
counter.update_value(42);
```

### Multiple Updates

**Old API:**
```rust
point.update_field("x", Box::new(1.0)).unwrap();
point.update_field("y", Box::new(2.0)).unwrap();
point.update_field("z", Box::new(3.0)).unwrap();
```

**New API:**
```rust
point.update_x(1.0);
point.update_y(2.0);
point.update_z(3.0);
```

### Error Handling

**Old API:**
```rust
match counter.update_field("value", Box::new(value)) {
    Ok(_) => println!("Updated successfully"),
    Err(e) => eprintln!("Failed to update: {}", e),
}
```

**New API:**
```rust
counter.update_value(value); // Cannot fail!
println!("Updated successfully");
```

## Generated Code

For this struct:

```rust
#[undo_tree]
#[derive(Clone)]
struct Point {
    x: f64,
    y: f64,
}
```

The macro generates:

```rust
impl Point {
    /// Update the `x` field and record the change in history
    pub fn update_x(&mut self, value: f64) {
        let mut new_state = self.__undo_history.current().clone();
        new_state.x = value;
        self.__undo_history.record(new_state);
    }

    /// Update the `y` field and record the change in history
    pub fn update_y(&mut self, value: f64) {
        let mut new_state = self.__undo_history.current().clone();
        new_state.y = value;
        self.__undo_history.record(new_state);
    }
}
```

## Performance Comparison

### Old API
- ✗ Boxing allocation for every update
- ✗ Runtime type checking with `downcast_ref`
- ✗ String comparison for field name matching
- ✗ Result allocation and error handling

### New API
- ✓ Direct value passing (no allocation)
- ✓ Zero runtime type checking
- ✓ Direct method call (no lookup)
- ✓ No Result overhead

## IDE Experience

### Old API
```rust
counter.update_field(  // IDE shows: (field_name: &str, value: Box<dyn Any>) -> Result<(), String>
```
Not helpful - doesn't tell you what fields exist or what types they need!

### New API
```rust
counter.update_  // IDE autocomplete shows:
                // - update_value(value: i32)
                // - update_name(name: String)
```
IDE shows exactly what's available and what types are needed!

## Migration Guide

If you have old code using `update_field`:

**Before:**
```rust
obj.update_field("field_name", Box::new(value)).unwrap();
```

**After:**
```rust
obj.update_field_name(value);
```

Simple pattern: Remove the quotes, remove the Box, remove the unwrap!

## Conclusion

The new typed method API provides:
- **Better Type Safety**: Errors caught at compile time
- **Better Performance**: No boxing or runtime checks
- **Better Ergonomics**: Cleaner, more idiomatic code
- **Better IDE Support**: Autocomplete and type hints work perfectly

This is a significant improvement that makes the library much more pleasant to use while catching errors earlier in the development cycle.