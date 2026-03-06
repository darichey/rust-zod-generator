use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage: {} <input.rs>", args[0]);
        process::exit(1);
    }

    let input_path = &args[1];
    let source = match fs::read_to_string(input_path) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading {}: {}", input_path, e);
            process::exit(1);
        }
    };

    match generate_zod(&source) {
        Ok(output) => print!("{}", output),
        Err(e) => {
            eprintln!("Error generating zod schema: {}", e);
            process::exit(1);
        }
    }
}

fn generate_zod(source: &str) -> Result<String, String> {
    let file = syn::parse_file(source).map_err(|e| format!("Parse error: {}", e))?;

    let mut output = String::from("import { z } from \"zod\";\n");

    for item in file.items {
        match item {
            syn::Item::Struct(s) => {
                output.push_str(&generate_struct(&s)?);
            }
            _ => {} // Skip other items for now
        }
    }

    Ok(output)
}

fn generate_struct(s: &syn::ItemStruct) -> Result<String, String> {
    let name = &s.ident;

    let mut result = String::new();
    result.push_str(&format!("\nexport const {} = z.object({{\n", name));

    if let syn::Fields::Named(fields) = &s.fields {
        for field in &fields.named {
            let field_name = field.ident.as_ref().ok_or("Unnamed field")?;
            let zod_type = rust_type_to_zod(&field.ty)?;
            result.push_str(&format!("  {}: {},\n", field_name, zod_type));
        }
    }

    result.push_str("});\n");
    result.push_str(&format!(
        "\nexport type {} = z.infer<typeof {}>;\n",
        name, name
    ));

    Ok(result)
}

fn rust_type_to_zod(ty: &syn::Type) -> Result<String, String> {
    match ty {
        syn::Type::Path(type_path) => {
            let segment = type_path
                .path
                .segments
                .last()
                .ok_or("Empty type path")?;
            let ident = segment.ident.to_string();

            match ident.as_str() {
                "String" | "str" => Ok("z.string()".to_string()),
                "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "f32" | "f64"
                | "isize" | "usize" => Ok("z.number()".to_string()),
                "bool" => Ok("z.boolean()".to_string()),
                "Option" => {
                    if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                        if let Some(syn::GenericArgument::Type(inner)) = args.args.first() {
                            let inner_zod = rust_type_to_zod(inner)?;
                            return Ok(format!("{}.optional()", inner_zod));
                        }
                    }
                    Err("Invalid Option type".to_string())
                }
                "Vec" => {
                    if let syn::PathArguments::AngleBracketed(args) = &segment.arguments {
                        if let Some(syn::GenericArgument::Type(inner)) = args.args.first() {
                            let inner_zod = rust_type_to_zod(inner)?;
                            return Ok(format!("{}.array()", inner_zod));
                        }
                    }
                    Err("Invalid Vec type".to_string())
                }
                other => Ok(format!("{}", other)), // Reference to another type
            }
        }
        _ => Err("Unsupported type".to_string()),
    }
}
