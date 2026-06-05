use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::Ident;

pub fn generate_spawn(actor_name: &str) -> TokenStream {
    let actor_ident = Ident::new(actor_name, Span::call_site());
    let handle_name = syn::Ident::new(&format!("{actor_name}Handle"), Span::call_site());
    let message_name = syn::Ident::new(&format!("{actor_name}Message"), Span::call_site());

    quote! {
        impl #actor_ident{
            pub fn spawn(self)->#handle_name{
                let (msg_tx, mut msg_rx) = tokio::sync::mpsc::channel(16);
                let (ctrl_tx, mut ctrl_rx) = tokio::sync::mpsc::channel(16);
                let handle = #handle_name {
                    sender: msg_tx,
                    control_sender: ctrl_tx,
                };

                tokio::spawn(async move {
                    let mut actor = self;
                    let mut paused = false;
                    let mut buffer: Vec<#message_name> = Vec::new();

                    loop {
                        tokio::select! {
                            cmd = ctrl_rx.recv() => {
                                match cmd {
                                    Some(0) => paused = true,
                                    Some(1) => {
                                        paused = false;
                                        for msg in buffer.drain(..) {
                                            dispatch(&mut actor,msg).await;
                                        }
                                    }
                                    Some(2) | None => break,
                                    _ => {}
                                }
                            }
                            msg = msg_rx.recv() => {
                                let Some(msg) = msg else { break };
                                if paused { buffer.push(msg); }
                                else{dispatch(&mut actor,msg).await;}
                            }
                        }
                    }
                });

                handle
            }
        }
    }
}
