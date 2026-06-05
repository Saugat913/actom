mod generate;
mod macros;
mod utils;

use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn actor_impl(_attrib: TokenStream, item: TokenStream) -> TokenStream {
    pub use macros::actor_impl::actor_impl;
    actor_impl(_attrib, item)
}

#[proc_macro_attribute]
pub fn actor(_attrib: TokenStream, item: TokenStream) -> TokenStream {
    pub use macros::actor::actor;
    actor(_attrib, item)
}
