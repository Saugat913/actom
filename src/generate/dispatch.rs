use convert_case::{Case, Casing};
use proc_macro2::Span;
use quote::quote;
use syn::{ImplItem::Fn, ItemImpl};

pub fn generate_dispatch(impl_input: &ItemImpl, actor_name: &str) -> proc_macro2::TokenStream {
    let actor_ident = syn::Ident::new(actor_name, Span::call_site());
    let message_name = syn::Ident::new(&format!("{actor_name}Message"), Span::call_site());

    let arms: Vec<_> = impl_input
        .items
        .iter()
        .filter_map(|item| {
            let Fn(method) = item else { return None };
            let output = match &method.sig.output {
                syn::ReturnType::Default => None,
                syn::ReturnType::Type(_, ty) => Some(ty),
            };
            let pascal = method.sig.ident.to_string().to_case(Case::Pascal);
            let variant = syn::Ident::new(&pascal, method.sig.ident.span());
            let name = &method.sig.ident;

            Some(if output.is_some() {
                quote! {
                    #message_name::#variant { respond_to } => {
                        let _ = respond_to.send(actor.#name().await);
                    }
                }
            } else {
                quote! {
                    #message_name::#variant => { actor.#name().await; }
                }
            })
        })
        .collect();

    quote! {
        async fn dispatch(actor:&mut #actor_ident, msg: #message_name) {
            match msg { #(#arms)* }
        }
    }
}
