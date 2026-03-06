# rust-zod-generator

A proof-of-concept code generator that converts Rust type definitions to TypeScript [Zod](https://zod.dev/) validators.

## Setup

Requires [devenv](https://devenv.sh/). Enter the development shell:

```bash
devenv shell
```

This provides Rust 1.93 and Node 20 with Zod installed.

## Usage

```bash
cargo build
./target/debug/rust-zod-generator input.rs > output.ts
```

## Supported Types

### Primitives

| Rust | Zod |
|------|-----|
| `String`, `&str` | `z.string()` |
| `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `isize`, `usize` | `z.number()` |
| `f32`, `f64` | `z.number()` |
| `bool` | `z.boolean()` |

### Containers

| Rust | Zod |
|------|-----|
| `Option<T>` | `{inner}.optional()` |
| `Vec<T>` | `z.array({inner})` |

### Structs

```rust
struct User {
    name: String,
    age: u32,
}
```

```typescript
export const User = z.object({
  name: z.string(),
  age: z.number(),
});

export type User = z.infer<typeof User>;
```

### Enums (Simple)

```rust
enum Status {
    Active,
    Inactive,
}
```

```typescript
export const Status = z.union([z.literal("Active"), z.literal("Inactive")]);

export type Status = z.infer<typeof Status>;
```

### Enums (Tagged Unions)

```rust
enum Message {
    Text { content: String },
    Image { url: String, width: u32 },
}
```

```typescript
export const Message = z.discriminatedUnion("type", [
  z.object({ type: z.literal("Text"), content: z.string() }),
  z.object({ type: z.literal("Image"), url: z.string(), width: z.number() }),
]);

export type Message = z.infer<typeof Message>;
```

### Generics

```rust
struct Container<T> {
    value: T,
}
```

```typescript
export const Container = <T extends z.ZodTypeAny>(t: T) =>
  z.object({
    value: t,
  });
```

Usage: `Container(z.string())`

## Tests

Run tests:

```bash
./tests/run.sh
```

Update snapshots:

```bash
./tests/run.sh -u
```

Test cases live in `tests/cases/`. Each test has a `.rs` input file and a `.ts` expected output file.

## Not Yet Supported

- `HashMap<K, V>`
- Tuple structs: `struct Point(f64, f64)`
- Tuple enum variants: `enum Msg { Data(String) }`
- `Box<T>`, `Arc<T>`, `Rc<T>`
- Serde attributes (`#[serde(rename = "...")]`)
