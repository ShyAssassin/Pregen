mod arcanize;
mod overtrait;

use proc_macro::TokenStream;

#[proc_macro]
// Implement trait based overloading for a type
pub fn overtrait(item: TokenStream) -> TokenStream {
    return overtrait::overtrait_impl(item);
}

#[proc_macro_attribute]
/// Arcanize a struct to be reference counted via Arc<T>
pub fn arcanize(attr: TokenStream, item: TokenStream) -> TokenStream {
    return arcanize::arcanize_impl(attr, item);
}

