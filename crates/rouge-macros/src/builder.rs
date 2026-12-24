use crate::component::function;
use crate::view::root;
use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use syn::{
    Error, Expr, Field, Fields, GenericArgument, GenericParam, Ident, ItemStruct, Meta,
    PathArguments, ReturnType, Type, TypeParamBound, TypeTraitObject, parse_quote,
};

pub(crate) fn builder(mut item: ItemStruct) -> syn::Result<TokenStream> {
    let Fields::Named(fields) = &mut item.fields else {
        return Err(Error::new_spanned(
            item,
            "a struct component needs named fields",
        ));
    };
    let root = root()?;
    let vis = &item.vis;
    let (mut params, mut markers) = (Vec::new(), Vec::<GenericParam>::new());
    let (mut values, mut setters) = (Vec::new(), Vec::new());
    let mut style = None;
    for field in &mut fields.named {
        let start = Start::take(field)?;
        let Some(name) = &field.ident else { continue };
        let ty = &field.ty;
        let (initial, setter) = match start {
            Start::Required => {
                let marker = format_ident!("__T{}", markers.len());
                let input = Input::new(ty, name, &marker, &root);
                markers.extend(input.marker);
                let (arg, value) = (input.arg, input.value);
                let (param, value) = match value {
                    Some(_) if input.into => (quote!(#[prop(into)] #name: #ty), quote!(#name)),
                    Some(value) => (quote!(#name: #arg), quote!(#name: #value)),
                    None => (quote!(#name: #arg), quote!(#name)),
                };
                params.push(param);
                values.push(value);
                continue;
            }
            Start::Style => {
                if style.replace(name.clone()).is_some() {
                    return Err(Error::new_spanned(name, "a component has one style"));
                }
                (default(), None)
            }
            Start::Manual(value) => (value, None),
            Start::Flag => {
                let setter = (None, None, quote!(true));
                (parse_quote!(false), Some(setter))
            }
            Start::Default(value) => {
                let input = Input::new(ty, name, &format_ident!("__T"), &root);
                let converted = input.value.unwrap_or_else(|| name.to_token_stream());
                let setter = (input.marker, Some(input.arg), converted);
                (value, Some(setter))
            }
            Start::Optional => {
                let input = Input::new(inner(ty)?, name, &format_ident!("__T"), &root);
                let value = input.value.unwrap_or_else(|| name.to_token_stream());
                let value = quote!(::core::option::Option::Some(#value));
                let setter = (input.marker, Some(input.arg), value);
                (parse_quote!(::core::option::Option::None), Some(setter))
            }
        };
        values.push(quote!(#name: #initial));
        if let Some((marker, arg, value)) = setter {
            let docs = field
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("doc"));
            let marker = marker.map(|marker| quote!(<#marker>));
            let arg = arg.map(|arg| quote!(#name: #arg));
            setters.push(quote! {
                #(#docs)*
                #vis fn #name #marker(mut self, #arg) -> Self {
                    self.#name = #value;
                    self
                }
            });
        }
    }
    let name = &item.ident;
    let (outer, args, bounds) = item.generics.split_for_impl();
    let mut generics = item.generics.clone();
    generics.params.extend(markers);
    let (declared, _, _) = generics.split_for_impl();
    let constructor = Ident::new(&snake_case(&name.to_string()), name.span());
    let constructor = function(parse_quote! {
        #vis fn #constructor #declared(#(#params),*) -> #name #args #bounds {
            #name { #(#values),* }
        }
    })?;
    let setters = (!setters.is_empty()).then(|| {
        quote! {
            impl #outer #name #args #bounds {
                #(#setters)*
            }
        }
    });
    let style = style.map(|style| {
        quote! {
            impl #outer #root::DelegateStyle for #name #args #bounds {
                fn style_target(
                    &mut self,
                ) -> &mut (impl #root::Styled + ::core::default::Default) {
                    &mut self.#style
                }
            }
        }
    });
    Ok(quote! {
        #[allow(clippy::struct_field_names, clippy::type_complexity)]
        #item
        #constructor
        #setters
        #style
    })
}

enum Start {
    Required,
    Optional,
    Default(Expr),
    Flag,
    Manual(Expr),
    Style,
}

impl Start {
    fn take(field: &mut Field) -> syn::Result<Start> {
        let mut start = None;
        for attr in field
            .attrs
            .extract_if(.., |attr| attr.path().is_ident("prop"))
        {
            let meta: Meta = attr.parse_args()?;
            let word = meta.path().get_ident().map(ToString::to_string);
            let parsed = match (word.as_deref(), &meta) {
                (Some("flag"), Meta::Path(_)) => Start::Flag,
                (Some("default"), Meta::Path(_)) => Start::Default(default()),
                (Some("default"), Meta::NameValue(meta)) => Start::Default(meta.value.clone()),
                (Some("manual"), Meta::Path(_)) => Start::Manual(default()),
                (Some("manual"), Meta::NameValue(meta)) => Start::Manual(meta.value.clone()),
                _ => {
                    return Err(Error::new_spanned(
                        meta,
                        "expected `default`, `default = value`, `flag`, `manual` or `manual = value`",
                    ));
                }
            };
            if start.replace(parsed).is_some() {
                return Err(Error::new_spanned(meta, "a field takes one `#[prop(...)]`"));
            }
        }
        Ok(start.unwrap_or_else(|| match last(&field.ty).as_deref() {
            Some("Option") => Start::Optional,
            Some("StyleDelta") => Start::Style,
            _ => Start::Required,
        }))
    }
}

struct Input {
    arg: TokenStream,
    value: Option<TokenStream>,
    marker: Option<GenericParam>,
    into: bool,
}

impl Input {
    fn new(ty: &Type, name: &Ident, marker: &Ident, root: &TokenStream) -> Input {
        let kind = last(ty);
        let plain = Input {
            arg: ty.to_token_stream(),
            value: None,
            marker: None,
            into: false,
        };
        match (kind.as_deref(), inner(ty)) {
            (Some("String" | "Callback"), _) => Input {
                arg: quote!(impl ::core::convert::Into<#ty>),
                value: Some(quote!(::core::convert::Into::into(#name))),
                into: true,
                ..plain
            },
            (Some("AnyView"), _) => Input {
                arg: quote!(impl #root::View),
                value: Some(quote!(#root::View::into_any(#name))),
                ..plain
            },
            (Some("Prop"), Ok(inner)) => Input {
                arg: quote!(impl #root::IntoProp<#inner, #marker>),
                value: Some(quote!(#root::IntoProp::into_prop(#name))),
                marker: Some(parse_quote!(#marker)),
                ..plain
            },
            (Some(pointer @ ("Rc" | "Box")), Ok(Type::TraitObject(object))) => {
                closure(pointer, object, name, marker, root).unwrap_or(plain)
            }
            _ => plain,
        }
    }
}

fn closure(
    pointer: &str,
    object: &TypeTraitObject,
    name: &Ident,
    marker: &Ident,
    root: &TokenStream,
) -> Option<Input> {
    let new = if pointer == "Rc" {
        quote!(::std::rc::Rc::new)
    } else {
        quote!(::std::boxed::Box::new)
    };
    let mut bounds = object.bounds.clone();
    let signature = bounds.iter_mut().find_map(|bound| match bound {
        TypeParamBound::Trait(bound) => match &mut bound.path.segments.last_mut()?.arguments {
            PathArguments::Parenthesized(signature) => Some(signature),
            _ => None,
        },
        _ => None,
    })?;
    let (mut value, mut generic) = (name.to_token_stream(), None);
    if let ReturnType::Type(_, output) = &mut signature.output
        && last(output).as_deref() == Some("AnyView")
    {
        let args: Vec<Ident> = (0..signature.inputs.len())
            .map(|index| format_ident!("__arg{index}"))
            .collect();
        value = quote!(move |#(#args),*| #root::View::into_any(#name(#(#args),*)));
        generic = Some(parse_quote!(#marker: #root::View));
        **output = parse_quote!(#marker);
    }
    Some(Input {
        arg: quote!(impl #bounds + 'static),
        value: Some(quote!(#new(#value))),
        marker: generic,
        into: false,
    })
}

fn default() -> Expr {
    parse_quote!(::core::default::Default::default())
}

fn last(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) if path.qself.is_none() => {
            Some(path.path.segments.last()?.ident.to_string())
        }
        _ => None,
    }
}

fn inner(ty: &Type) -> syn::Result<&Type> {
    if let Type::Path(path) = ty
        && let Some(segment) = path.path.segments.last()
        && let PathArguments::AngleBracketed(args) = &segment.arguments
        && let Some(GenericArgument::Type(inner)) = args.args.first()
    {
        return Ok(inner);
    }
    Err(Error::new_spanned(ty, "expected a type argument"))
}

fn snake_case(name: &str) -> String {
    let mut snake = String::with_capacity(name.len() + 4);
    for (index, letter) in name.char_indices() {
        if letter.is_uppercase() && index > 0 {
            snake.push('_');
        }
        snake.extend(letter.to_lowercase());
    }
    snake
}
