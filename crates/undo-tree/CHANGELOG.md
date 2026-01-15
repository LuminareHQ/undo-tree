# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2024-12-XX

### Added
- Typed `update_<field_name>` methods generated for each field
- Compile-time type safety for all field updates
- `from_fields()` constructor for ergonomic struct creation
- `from_fields_with_capacity()` constructor with custom history size
- Comprehensive examples showcasing the new API
- `API_COMPARISON.md` documenting the improvements
- `IMPLEMENTATION_NOTES.md` with detailed implementation details
- New `showcase.rs` example demonstrating type safety

### Changed
- **BREAKING**: Replaced generic `update_field(name, Box<dyn Any>)` with typed methods
- Update methods now accept values directly, not boxed `Any`
- Updates no longer return `Result` - they cannot fail (compile-time type checking)
- Field updates now have compile-time type checking instead of runtime
- Documentation updated to showcase new API

### Removed
- **BREAKING**: `update_field()` method from `UndoTree` trait
- Runtime type checking overhead
- `Box<dyn Any>` allocation for updates
- Error handling for field updates (no longer needed)

### Performance
- Eliminated boxing overhead for all updates
- Removed runtime type checking
- Direct method calls instead of string-based field lookup
- Zero-cost updates (besides the clone)

### Developer Experience
- Better IDE autocomplete - shows all `update_*` methods
- Type signatures visible in IDE tooltips
- Compile errors instead of runtime errors
- Method name typos caught at compile time
- No need to remember field names as strings

### Migration Guide

To migrate from 0.1.0 to 0.2.0:

**Before:**
```rust
counter.update_field("value", Box::new(10)).unwrap();
counter.update_field("name", Box::new("text".to_string())).unwrap();
```

**After:**
```rust
counter.update_value(10);
counter.update_name("text".to_string());
```

Simply:
1. Remove the field name string
2. Remove `Box::new()`
3. Remove `.unwrap()` or error handling
4. Change method name from `update_field` to `update_<field_name>`

## [0.1.0] - 2024-12-XX

### Added
- Initial release
- `#[undo_tree]` attribute macro for adding undo/redo to structs
- `UndoTree` trait with undo/redo operations
- `UndoHistory<T>` for managing state snapshots
- Generic `update_field()` method with runtime type checking
- Branching undo trees (redo cleared on new changes)
- Configurable history limits
- `Deref` implementation for transparent field access
- Comprehensive test suite
- Examples and documentation

### Features
- Zero boilerplate undo/redo
- Self-contained history storage
- Trait propagation to inner struct
- Memory-efficient `VecDeque` storage
- History management methods

[0.2.0]: https://github.com/username/undo-tree/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/username/undo-tree/releases/tag/v0.1.0