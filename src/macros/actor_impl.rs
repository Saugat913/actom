use convert_case::{Case, Casing};
use proc_macro::TokenStream;
use quote::quote;
use syn::{ItemImpl, parse_macro_input};

use crate::{
    generate::{generate_dispatch, generate_handle, generate_message},
    utils::extract_impl_self_ident,
};

pub fn actor_impl(_attrib: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as ItemImpl);

    // way to get the impl self name
    // Means impl actor {} give the actor ident
    let actor = extract_impl_self_ident(&input);

    let actor_cased = actor.to_string().to_case(Case::Pascal);
    let message = generate_message(&input, &actor_cased);
    let handle = generate_handle(&input, &actor_cased);

    let dispatch = generate_dispatch(&input, &actor_cased);

    TokenStream::from(quote! {
        #input

        #message

        #handle

        #dispatch
    })
}
