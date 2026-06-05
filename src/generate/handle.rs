use convert_case::{Case, Casing};
use proc_macro2::Span;
use quote::quote;
use syn::{ImplItem::Fn, ItemImpl};

pub fn generate_handle(impl_input: &ItemImpl, actor_name: &str) -> proc_macro2::TokenStream {
    let handle_name = syn::Ident::new(&format!("{actor_name}Handle"), Span::call_site());
    let message_name = syn::Ident::new(&format!("{actor_name}Message"), Span::call_site());

    let handle_struct = quote! {
        pub struct #handle_name {
            sender:  tokio::sync::mpsc::Sender<#message_name>,
            control_sender: tokio::sync::mpsc::Sender<u8>,
        }
    };

    let handle_methods: Vec<_> = impl_input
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

            let method_name = &method.sig.ident;

            let pascal_cased_name = method.sig.ident.to_string().to_case(Case::Pascal);

            let variant_ident = syn::Ident::new(&pascal_cased_name, method.sig.ident.span());

            Some(if let Some(ty) = output {
                quote! {
                pub async fn #method_name(
                    &self
                ) -> #ty {

                    let (tx, rx) =
                        tokio::sync::oneshot::channel();

                    let _ =
                        self.sender
                            .send(
                                #message_name::
                                #variant_ident {
                                    respond_to: tx
                                }
                            )
                            .await;

                    rx.await.unwrap()
                }
                            }
            } else {
                quote! {
                pub async fn #method_name(
                    &self
                ) {
                    let _ =
                        self.sender
                            .send(
                                #message_name::
                                #variant_ident
                            )
                            .await;
                }
                            }
            })
        })
        .collect();

    quote! {
        #handle_struct

        impl #handle_name{
            #(#handle_methods)*
        }
    }
}
