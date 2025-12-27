use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data, Fields, Ident, LitStr, Type};

/// Derive macro for deserializing OCL elements into structs
///
/// # Attributes
///
/// - `#[ocl(positional)]` - Field gets value from positional attribute (by order)
/// - `#[ocl(attribute)]` - Field gets value from named attribute (uses field name)
/// - `#[ocl(attribute = "name")]` - Field gets value from named attribute with given name
/// - `#[ocl(child)]` - Field gets value from child element (uses field name)
/// - `#[ocl(child = "name")]` - Field gets value from child element with given name
/// - `#[ocl(children)]` - Field gets all child elements (Vec<T>)
/// - `#[ocl(children = "name")]` - Field gets all child elements with given name
#[proc_macro_derive(FromOcl, attributes(ocl))]
pub fn derive_from_ocl(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let name = &input.ident;

    let fields = match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return syn::Error::new_spanned(&input, "FromOcl only supports structs with named fields")
                    .to_compile_error()
                    .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(&input, "FromOcl only supports structs")
                .to_compile_error()
                .into();
        }
    };

    let mut positional_index = 0usize;
    let mut field_extractors = Vec::new();
    let mut field_names = Vec::new();

    for field in fields.iter() {
        let field_name = field.ident.as_ref().unwrap();
        let field_type = &field.ty;
        field_names.push(field_name);

        let mut kind = FieldKind::Attribute(field_name.to_string());

        // Parse #[ocl(...)] attributes
        for attr in &field.attrs {
            if !attr.path().is_ident("ocl") {
                continue;
            }

            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("positional") {
                    kind = FieldKind::Positional(positional_index);
                    positional_index += 1;
                } else if meta.path.is_ident("attribute") {
                    if meta.input.peek(syn::Token![=]) {
                        let _eq: syn::Token![=] = meta.input.parse()?;
                        let lit: LitStr = meta.input.parse()?;
                        kind = FieldKind::Attribute(lit.value());
                    } else {
                        kind = FieldKind::Attribute(field_name.to_string());
                    }
                } else if meta.path.is_ident("child") {
                    if meta.input.peek(syn::Token![=]) {
                        let _eq: syn::Token![=] = meta.input.parse()?;
                        let lit: LitStr = meta.input.parse()?;
                        kind = FieldKind::Child(lit.value());
                    } else {
                        kind = FieldKind::Child(field_name.to_string());
                    }
                } else if meta.path.is_ident("children") {
                    if meta.input.peek(syn::Token![=]) {
                        let _eq: syn::Token![=] = meta.input.parse()?;
                        let lit: LitStr = meta.input.parse()?;
                        kind = FieldKind::Children(Some(lit.value()));
                    } else {
                        kind = FieldKind::Children(None);
                    }
                }
                Ok(())
            }).ok();
        }

        let extractor = generate_field_extractor(field_name, field_type, &kind);
        field_extractors.push(extractor);
    }

    let expanded = quote! {
        impl ::ocl::FromOcl for #name {
            fn from_element(element: &::ocl::Element) -> ::std::result::Result<Self, ::ocl::FromOclError> {
                #(#field_extractors)*

                Ok(#name {
                    #(#field_names,)*
                })
            }
        }
    };

    TokenStream::from(expanded)
}

enum FieldKind {
    Positional(usize),
    Attribute(String),
    Child(String),
    Children(Option<String>),
}

fn generate_field_extractor(
    field_name: &Ident,
    field_type: &Type,
    kind: &FieldKind,
) -> proc_macro2::TokenStream {
    let is_option = is_option_type(field_type);
    let _is_vec = is_vec_type(field_type);

    match kind {
        FieldKind::Positional(index) => {
            if is_option {
                quote! {
                    let #field_name = element.positional_attr(#index)
                        .map(|v| ::ocl::FromOclValue::from_value(v))
                        .transpose()?;
                }
            } else {
                quote! {
                    let #field_name = element.positional_attr(#index)
                        .ok_or_else(|| ::ocl::FromOclError::missing_positional(#index))
                        .and_then(|v| ::ocl::FromOclValue::from_value(v))?;
                }
            }
        }
        FieldKind::Attribute(name) => {
            if is_option {
                quote! {
                    let #field_name = element.named_attr(#name)
                        .map(|v| ::ocl::FromOclValue::from_value(v))
                        .transpose()?;
                }
            } else {
                quote! {
                    let #field_name = element.named_attr(#name)
                        .ok_or_else(|| ::ocl::FromOclError::missing_attribute(#name))
                        .and_then(|v| ::ocl::FromOclValue::from_value(v))?;
                }
            }
        }
        FieldKind::Child(name) => {
            if is_option {
                quote! {
                    let #field_name = element.child(#name)
                        .map(|e| ::ocl::FromOcl::from_element(e))
                        .transpose()?;
                }
            } else {
                quote! {
                    let #field_name = element.child(#name)
                        .ok_or_else(|| ::ocl::FromOclError::missing_child(#name))
                        .and_then(|e| ::ocl::FromOcl::from_element(e))?;
                }
            }
        }
        FieldKind::Children(name) => {
            if let Some(name) = name {
                quote! {
                    let #field_name = element.children_named(#name)
                        .map(|e| ::ocl::FromOcl::from_element(e))
                        .collect::<::std::result::Result<Vec<_>, _>>()?;
                }
            } else {
                quote! {
                    let #field_name = element.children.iter()
                        .map(|e| ::ocl::FromOcl::from_element(e))
                        .collect::<::std::result::Result<Vec<_>, _>>()?;
                }
            }
        }
    }
}

fn is_option_type(ty: &Type) -> bool {
    if let Type::Path(type_path) = ty {
        if let Some(segment) = type_path.path.segments.last() {
            return segment.ident == "Option";
        }
    }
    false
}

fn is_vec_type(ty: &Type) -> bool {
    if let Type::Path(type_path) = ty {
        if let Some(segment) = type_path.path.segments.last() {
            return segment.ident == "Vec";
        }
    }
    false
}
