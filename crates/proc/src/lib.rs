use proc_macro::{TokenStream};
use quote::{quote_spanned};
use syn::{LitStr, parse_macro_input};

#[proc_macro]
pub fn clyle(tokens: TokenStream) -> TokenStream {
    let source = parse_macro_input!(tokens as LitStr);
     let span = source.span();
    let parsed = clyle_core::clyle(&source.value());

    let expanded = quote_spanned!(span=> #parsed);

    TokenStream::from(expanded)
}
