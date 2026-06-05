use convert_case::{Case, Casing};
use proc_macro2::Span;
use quote::quote;
use syn::{ImplItem::Fn, ItemImpl};
pub fn generate_message(impl_input: &ItemImpl, actor_name: &str) -> proc_macro2::TokenStream {
    // convert raw string to ident type
    let message_name = syn::Ident::new(&format!("{actor_name}Message"), Span::call_site());

    // get pnly function in impl block and iter to get the name of method name
    let message_variants: Vec<_> = impl_input
        .items
        .iter()
        .filter_map(|item| {
            let Fn(method) = item else {
                return None;
            };

            let output = match &method.sig.output {
                syn::ReturnType::Default => None,
                syn::ReturnType::Type(_, ty) => Some(ty),
            };

            let pascal_cased_name = method.sig.ident.to_string().to_case(Case::Pascal);

            let variant_ident = syn::Ident::new(&pascal_cased_name, method.sig.ident.span());

            Some(if let Some(ty) = output {
                quote! {
                    #variant_ident {
                        respond_to:
                tokio::sync::oneshot::Sender<#ty>
                    }
                }
            } else {
                quote! {
                    #variant_ident
                }
            })
        })
        .collect();

    quote! {
        enum #message_name{
            # ( #message_variants),*
        }
    }
}
