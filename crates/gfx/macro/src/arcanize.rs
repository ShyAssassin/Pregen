use proc_macro::TokenStream;
use quote::{quote, format_ident};
use syn::parse::{Parse, ParseStream, Result};
use syn::{parse_macro_input, DeriveInput, Error};

struct ArcanizeParams {}

impl Parse for ArcanizeParams {
    fn parse(_input: ParseStream) -> Result<Self> {
        return Ok(Self {});
    }
}

// TODO: generics.split_for_impl()
pub fn arcanize_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);
    let _args = parse_macro_input!(attr as ArcanizeParams);

    let vis = &input.vis;
    let attrs = &input.attrs;
    let generics = &input.generics;
    let wrapper = input.ident.clone();
    let inner = format_ident!("{}Inner", wrapper);

    let fields = match &input.data {
        syn::Data::Struct(data) => match &data.fields {
            syn::Fields::Named(fields) => fields,
            _ => {
                return Error::new_spanned(&input.ident,
                    "arcanize only supports named fields"
                ).to_compile_error().into();
            }
        },
        _ => {
            return Error::new_spanned(&input.ident,
                "arcanize only supports struct types"
            ).to_compile_error().into();
        }
    };

    return TokenStream::from(quote! {
        #(#attrs)*
        #vis struct #inner #generics #fields

        #vis struct #wrapper #generics (
            std::sync::Arc<#inner #generics>
        );

        impl #generics #wrapper #generics {
            pub fn refcount(&self) -> usize {
                return std::sync::Arc::strong_count(&self.0);
            }

            pub fn inner(&self) -> &std::sync::Arc<#inner #generics> {
                return &self.0;
            }
        }

        // Allow the wrapped Arc to be cloned
        // TODO: i hate that clone is the name for getting a new reference to the same data.
        // I dont have a better name for it but i wish it was something else. Maybe "refclone" or "arc" or something.
        impl #generics Clone for #wrapper #generics {
            fn clone(&self) -> Self {
                return Self(self.0.clone());
            }
        }

        // Transparently access the inner type's members
        impl #generics std::ops::Deref for #wrapper #generics {
            type Target = #inner #generics;

            fn deref(&self) -> &Self::Target {
                return &self.0;
            }
        }

        // Conversion from the inner type to the wrapper type
        impl #generics From<#inner #generics> for #wrapper #generics {
            fn from(value: #inner #generics) -> Self {
                return Self(std::sync::Arc::new(value));
            }
        }

        // Conversion from the wrapper type to the inner type
        impl #generics From<#wrapper #generics> for std::sync::Arc<#inner #generics> {
            fn from(value: #wrapper #generics) -> Self {
                return value.0;
            }
        }
    });
}
