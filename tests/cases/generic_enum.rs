enum MyResult<T, E> {
    Ok { value: T },
    Err { error: E },
}
