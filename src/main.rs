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
            syn::Item::Enum(e) => {
                output.push_str(&generate_enum(&e)?);
            }
            _ => {}
        }
    }

    Ok(output)
}

fn generate_enum(e: &syn::ItemEnum) -> Result<String, String> {
    let name = &e.ident;

    let variants: Vec<String> = e
        .variants
        .iter()
        .map(|v| format!("z.literal(\"{}\")", v.ident))
        .collect();

    let mut result = String::new();
    result.push_str(&format!(
        "\nexport const {} = z.union([{}]);\n",
        name,
        variants.join(", ")
    ));
    result.push_str(&format!(
        "\nexport type {} = z.infer<typeof {}>;\n",
        name, name
    ));

    Ok(result)
}
