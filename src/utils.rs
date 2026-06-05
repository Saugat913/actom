use syn::{ItemImpl, Type};

pub fn extract_impl_self_ident(input: &ItemImpl) -> syn::Ident {
    let _self = match &*input.self_ty {
        Type::Path(type_path) => {
            let ident = &type_path.path.segments.last().unwrap().ident;
            ident
        }
        _ => panic!("Unsupported Type"),
    };
    _self.to_owned()
}
