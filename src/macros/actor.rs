use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemStruct, parse_macro_input};

use crate::generate::generate_spawn;

pub fn actor(_attrib: TokenStream, item: TokenStream) -> TokenStream {
    // this make ensure that we are using this attribute macro at the struct type only
    let input = parse_macro_input!(item as ItemStruct);
    let spawn = generate_spawn(&input.ident.to_string());

    TokenStream::from(quote! {
        #input

        #spawn
    })
}
