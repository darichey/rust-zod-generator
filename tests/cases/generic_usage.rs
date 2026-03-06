struct Wrapper<T> {
    inner: T,
}

struct User {
    name: String,
    data: Wrapper<String>,
}
