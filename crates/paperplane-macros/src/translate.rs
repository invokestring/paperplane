mod catalog;
mod input;

use std::path::Path;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::LitStr;

use catalog::DefaultLocale;
use input::Translate;

fn missing_arguments(input: &Translate, required: impl Iterator<Item = String>) -> Vec<String> {
    required
        .filter(|variable| {
            !input
                .arguments
                .iter()
                .any(|argument| argument.name.value() == *variable)
        })
        .collect()
}

fn tracked(files: &[std::path::PathBuf]) -> syn::Result<Vec<LitStr>> {
    files
        .iter()
        .map(|file| {
            file.to_str()
                .map(|path| LitStr::new(path, Span::call_site()))
                .ok_or_else(|| {
                    syn::Error::new(
                        Span::call_site(),
                        format!("{} is not a UTF-8 path", file.display()),
                    )
                })
        })
        .collect()
}

pub(super) fn expand(tokens: TokenStream, manifest: &Path) -> syn::Result<TokenStream> {
    let input: Translate = syn::parse2(tokens)?;
    let catalog = DefaultLocale::load(manifest)
        .map_err(|reason| syn::Error::new(Span::call_site(), reason))?;
    let variables = catalog
        .variables(&input.key.value())
        .map_err(|reason| syn::Error::new(input.key.span(), reason))?;
    let missing = missing_arguments(&input, variables.into_iter());
    if !missing.is_empty() {
        let names: Vec<String> = missing.iter().map(|name| format!("${name}")).collect();
        return Err(syn::Error::new(
            input.key.span(),
            format!(
                "message `{}` uses {}; pass {}",
                input.key.value(),
                names.join(", "),
                missing
                    .iter()
                    .map(|name| format!("{name} = ..."))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    let files = tracked(&catalog.files)?;
    let i18n = &input.i18n;
    let key = &input.key;
    let names = input.arguments.iter().map(|argument| &argument.name);
    let values = input.arguments.iter().map(|argument| &argument.value);
    Ok(quote! {
        {
            #( const _: &[u8] = ::core::include_bytes!(#files); )*
            ::paperplane::i18n::I18n::message(
                &(#i18n),
                #key,
                &[ #( (#names, ::paperplane::i18n::Argument::from(#values)) ),* ],
            )
        }
    })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use quote::quote;

    use super::*;

    fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
        let root = tempfile::tempdir().unwrap();
        for (path, contents) in files {
            let path = root.path().join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, contents).unwrap();
        }
        root
    }

    fn error(tokens: TokenStream, root: &Path) -> String {
        expand(tokens, root).unwrap_err().to_string()
    }

    const RU: &str = "greeting = Привет, { $name }!\nunread = { $count ->\n    [one] Одно { $kind }\n   *[other] Много: { $count }\n}\nfull = { greeting } { NUMBER($amount) } { -brand }\n-brand = Самолётик\nmenu =\n    .title = Меню\n";

    #[test]
    fn a_known_key_with_its_arguments_expands_to_a_tracked_lookup() {
        let root = project(&[("locales/ru/main.ftl", RU)]);
        let expanded = expand(
            quote!(i18n, "greeting", name = user.first_name),
            root.path(),
        )
        .unwrap()
        .to_string();
        assert!(expanded.contains("include_bytes"), "{expanded}");
        assert!(expanded.contains("main.ftl"), "{expanded}");
        assert!(
            expanded.contains(":: paperplane :: i18n :: I18n :: message"),
            "{expanded}"
        );
        assert!(expanded.contains("\"name\""), "{expanded}");
    }

    #[test]
    fn an_unknown_key_names_the_default_locale() {
        let root = project(&[("locales/ru/main.ftl", RU)]);
        let message = error(quote!(i18n, "gretting", name = 1), root.path());
        assert!(
            message.contains("message `gretting` is not defined in the default locale `ru`"),
            "{message}"
        );
    }

    #[test]
    fn every_variable_of_the_message_and_its_references_must_be_passed() {
        let root = project(&[("locales/ru/main.ftl", RU)]);
        let message = error(quote!(i18n, "greeting"), root.path());
        assert!(message.contains("uses $name; pass name = ..."), "{message}");
        let message = error(quote!(i18n, "unread", count = 2), root.path());
        assert!(message.contains("uses $kind"), "{message}");
        let message = error(quote!(i18n, "full"), root.path());
        assert!(message.contains("uses $amount, $name"), "{message}");
        assert!(
            expand(
                quote!(i18n, "full", name = "Аня", amount = 3, extra = 1),
                root.path()
            )
            .is_ok()
        );
        assert!(
            expand(
                quote!(i18n, "unread", count = 2, kind = "сообщение",),
                root.path()
            )
            .is_ok()
        );
    }

    #[test]
    fn hyphenated_variables_are_passed_by_string_name() {
        let root = project(&[("locales/ru.ftl", "hello = Привет, { $first-name }\n")]);
        assert!(expand(quote!(i18n, "hello", "first-name" = name), root.path()).is_ok());
        let message = error(
            quote!(i18n, "hello", name = name, name = other),
            root.path(),
        );
        assert!(
            message.contains("argument `name` is passed twice"),
            "{message}"
        );
    }

    #[test]
    fn a_message_without_a_value_cannot_be_formatted() {
        let root = project(&[("locales/ru/main.ftl", RU)]);
        let message = error(quote!(i18n, "menu"), root.path());
        assert!(message.contains("has only attributes"), "{message}");
    }

    #[test]
    fn several_locales_need_a_configured_default() {
        let files = [
            ("locales/ru/main.ftl", "hello = Привет\n"),
            ("locales/en.ftl", "hello = Hello\nonly-en = Only\n"),
        ];
        let root = project(&files);
        let message = error(quote!(i18n, "hello"), root.path());
        assert!(
            message.contains("set `default_locale` in i18n.toml"),
            "{message}"
        );
        let mut configured = files.to_vec();
        configured.push(("i18n.toml", "default_locale = \"RU\"\n"));
        let root = project(&configured);
        assert!(expand(quote!(i18n, "hello"), root.path()).is_ok());
        let message = error(quote!(i18n, "only-en"), root.path());
        assert!(message.contains("default locale `ru`"), "{message}");
        let expanded = expand(quote!(i18n, "hello"), root.path())
            .unwrap()
            .to_string();
        assert!(expanded.contains("i18n.toml"), "{expanded}");
    }

    #[test]
    fn the_directory_and_its_problems_are_reported() {
        let root = project(&[
            (
                "i18n.toml",
                "dir = \"translations\"\ndefault_locale = \"ru\"\n",
            ),
            ("translations/ru.ftl", "hello = Привет\n"),
        ]);
        assert!(expand(quote!(i18n, "hello"), root.path()).is_ok());
        let missing = project(&[]);
        assert!(
            error(quote!(i18n, "hello"), missing.path()).contains("t! checks keys at compile time")
        );
        let broken = project(&[("locales/ru.ftl", "hello = {\n")]);
        assert!(error(quote!(i18n, "hello"), broken.path()).contains("Fluent syntax errors"));
        let duplicate = project(&[("locales/ru.ftl", "hello = 1\nhello = 2\n")]);
        assert!(error(quote!(i18n, "hello"), duplicate.path()).contains("defined twice"));
        let typo = project(&[
            ("i18n.toml", "default = \"ru\"\n"),
            ("locales/ru.ftl", "hello = 1\n"),
        ]);
        assert!(error(quote!(i18n, "hello"), typo.path()).contains("unknown key `default`"));
        let absent = project(&[
            ("i18n.toml", "default_locale = \"de\"\n"),
            ("locales/ru.ftl", "hello = 1\n"),
        ]);
        assert!(
            error(quote!(i18n, "hello"), absent.path())
                .contains("`de` from i18n.toml has no translations")
        );
    }

    #[test]
    fn malformed_invocations_are_rejected() {
        let root = project(&[("locales/ru.ftl", "hello = 1\n")]);
        assert!(expand(quote!(i18n), root.path()).is_err());
        assert!(expand(quote!(i18n, hello), root.path()).is_err());
        assert!(expand(quote!(i18n, "hello", name), root.path()).is_err());
    }
}
