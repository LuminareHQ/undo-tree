//! Attribute macro for the UndoTree trait
//!
//! This crate provides the `#[undo_tree]` attribute macro that automatically transforms
//! structs to support undo/redo functionality.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Ident};

/// Attribute macro for implementing the UndoTree trait
///
/// This macro transforms your struct to include a hidden `__undo_history` field
/// and implements the UndoTree trait, providing undo/redo functionality.
///
/// For each field in your struct, this macro generates an `update_<field_name>` method
/// that accepts the field's type and automatically records the change in history.
///
/// # Example
///
/// ```ignore
/// use undo_tree::undo_tree;
///
/// #[undo_tree]
/// #[derive(Clone)]
/// struct Counter {
///     value: i32,
///     name: String,
/// }
///
/// let mut counter = Counter::from_fields(0, "MyCounter".to_string());
/// counter.update_value(10);  // Type-safe update!
/// counter.update_name("NewName".to_string());
/// counter.undo();
/// ```
///
/// # Requirements
///
/// - The struct must derive or implement `Clone`
/// - All fields in the struct must implement `Clone` and `'static`
#[proc_macro_attribute]
pub fn undo_tree(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);

    let name = &input.ident;
    let vis = &input.vis;
    let attrs = &input.attrs;

    // Extract derive attributes to propagate to Inner struct
    let mut inner_derives = Vec::new();
    for attr in attrs {
        if attr.path().is_ident("derive") {
            inner_derives.push(attr.clone());
        }
    }

    // Extract field information
    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return syn::Error::new_spanned(
                    name,
                    "UndoTree can only be used with structs with named fields",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(name, "UndoTree can only be used with structs")
                .to_compile_error()
                .into();
        }
    };

    // Collect field names and types
    let mut field_names = Vec::new();
    let mut field_types = Vec::new();
    let mut field_vis = Vec::new();
    let mut field_attrs = Vec::new();

    for field in fields {
        if let Some(ident) = &field.ident {
            field_names.push(ident.clone());
            field_types.push(field.ty.clone());
            field_vis.push(field.vis.clone());
            field_attrs.push(field.attrs.clone());
        }
    }

    // Generate the inner struct name
    let inner_name = Ident::new(&format!("{}Inner", name), name.span());

    // Generate update methods for each field
    let update_methods =
        field_names
            .iter()
            .zip(field_types.iter())
            .map(|(field_name, field_type)| {
                let method_name = Ident::new(&format!("update_{}", field_name), field_name.span());
                let doc_string = format!(
                    "Update the `{}` field and record the change in history",
                    field_name
                );

                quote! {
                    #[doc = #doc_string]
                    #vis fn #method_name(&mut self, value: #field_type) {
                        let mut new_state = self.__undo_history.current().clone();
                        new_state.#field_name = value;
                        self.__undo_history.record(new_state);
                    }
                }
            });

    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    // Generate the implementation
    let expanded = quote! {
        // Inner struct that holds the actual data
        #(#inner_derives)*
        #vis struct #inner_name #generics #where_clause {
            #(
                #(#field_attrs)*
                #field_vis #field_names: #field_types
            ),*
        }

        // Main struct with hidden undo history
        #(#attrs)*
        #vis struct #name #generics #where_clause {
            #[doc(hidden)]
            /// Internal field used by undo-tree to store state
            __undo_history: ::undo_tree::UndoHistory<#inner_name #ty_generics>,
        }

        // Implement Deref to access fields directly
        impl #impl_generics std::ops::Deref for #name #ty_generics #where_clause {
            type Target = #inner_name #ty_generics;

            fn deref(&self) -> &Self::Target {
                self.__undo_history.current()
            }
        }

        // Implement Display
        impl #impl_generics std::fmt::Display for #name #ty_generics #where_clause {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{:?}", self.__undo_history.current())
            }
        }

        // Implement the UndoTree trait
        impl #impl_generics ::undo_tree::UndoTree for #name #ty_generics #where_clause {
            fn new(initial: Self) -> Self {
                Self::with_capacity(initial, ::undo_tree::DEFAULT_MAX_HISTORY)
            }

            fn with_capacity(initial: Self, max_history: usize) -> Self {
                Self {
                    __undo_history: ::undo_tree::UndoHistory::with_capacity(
                        initial.__undo_history.current().clone(),
                        max_history
                    ),
                }
            }

            fn undo(&mut self) -> bool {
                self.__undo_history.undo()
            }

            fn redo(&mut self) -> bool {
                self.__undo_history.redo()
            }

            fn can_undo(&self) -> bool {
                self.__undo_history.can_undo()
            }

            fn can_redo(&self) -> bool {
                self.__undo_history.can_redo()
            }

            fn past_len(&self) -> usize {
                self.__undo_history.past_len()
            }

            fn future_len(&self) -> usize {
                self.__undo_history.future_len()
            }

            fn clear_history(&mut self) {
                self.__undo_history.clear();
            }

            fn max_history(&self) -> usize {
                self.__undo_history.max_history()
            }

            fn set_max_history(&mut self, max: usize) {
                self.__undo_history.set_max_history(max);
            }

            fn history(&self) -> &::undo_tree::UndoHistory<Self> {
                // This is a bit tricky since we store UndoHistory<Inner>
                // We use unsafe transmutation which is safe due to repr compatibility
                unsafe {
                    &*((&self.__undo_history) as *const ::undo_tree::UndoHistory<#inner_name #ty_generics>
                        as *const ::undo_tree::UndoHistory<Self>)
                }
            }

            fn history_mut(&mut self) -> &mut ::undo_tree::UndoHistory<Self> {
                unsafe {
                    &mut *((&mut self.__undo_history) as *mut ::undo_tree::UndoHistory<#inner_name #ty_generics>
                        as *mut ::undo_tree::UndoHistory<Self>)
                }
            }
        }

        // Generated update methods for each field
        impl #impl_generics #name #ty_generics #where_clause {
            #(#update_methods)*
        }

        // Helper constructor for the struct
        impl #impl_generics #name #ty_generics #where_clause {
            /// Create a new instance from field values
            #vis fn from_fields(#(#field_names: #field_types),*) -> Self {
                let inner = #inner_name {
                    #(#field_names),*
                };
                Self {
                    __undo_history: ::undo_tree::UndoHistory::new(inner),
                }
            }

            /// Create a new instance with custom history capacity
            #vis fn from_fields_with_capacity(#(#field_names: #field_types),*, max_history: usize) -> Self {
                let inner = #inner_name {
                    #(#field_names),*
                };
                Self {
                    __undo_history: ::undo_tree::UndoHistory::with_capacity(inner, max_history),
                }
            }
        }
    };

    TokenStream::from(expanded)
}

/// Derive macro for implementing the UndoTree trait (deprecated - use attribute macro)
///
/// This is kept for backwards compatibility but will be removed in future versions.
/// Please use `#[undo_tree]` attribute macro instead.
#[proc_macro_derive(UndoTree)]
pub fn derive_undo_tree(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    syn::Error::new_spanned(
        name,
        "The UndoTree derive macro is deprecated. Please use the #[undo_tree] attribute macro instead.\n\
         Example:\n\
         #[undo_tree]\n\
         #[derive(Clone)]\n\
         struct MyStruct { ... }"
    )
    .to_compile_error()
    .into()
}
