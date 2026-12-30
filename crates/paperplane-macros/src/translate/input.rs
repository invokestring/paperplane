use syn::parse::{Parse, ParseStream};
use syn::{Expr, Ident, LitStr, Token};

pub(super) struct Argument {
    pub(super) name: LitStr,
    pub(super) value: Expr,
}

pub(super) struct Translate {
    pub(super) i18n: Expr,
    pub(super) key: LitStr,
    pub(super) arguments: Vec<Argument>,
}

fn argument_name(input: ParseStream<'_>) -> syn::Result<LitStr> {
    if input.peek(LitStr) {
        return input.parse();
    }
    let name: Ident = input.call(syn::ext::IdentExt::parse_any)?;
    Ok(LitStr::new(&name.to_string(), name.span()))
}

impl Parse for Translate {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let i18n = input.parse()?;
        input.parse::<Token![,]>()?;
        let key = input.parse()?;
        let mut arguments: Vec<Argument> = Vec::new();
        while input.parse::<Option<Token![,]>>()?.is_some() && !input.is_empty() {
            let name = argument_name(input)?;
            input.parse::<Token![=]>()?;
            let value = input.parse()?;
            if arguments
                .iter()
                .any(|argument| argument.name.value() == name.value())
            {
                return Err(syn::Error::new(
                    name.span(),
                    format!("argument `{}` is passed twice", name.value()),
                ));
            }
            arguments.push(Argument { name, value });
        }
        if !input.is_empty() {
            return Err(input.error("expected `, name = value` or the end of t!"));
        }
        Ok(Self {
            i18n,
            key,
            arguments,
        })
    }
}
