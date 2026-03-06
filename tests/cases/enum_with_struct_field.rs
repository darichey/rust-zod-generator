struct Metadata {
    author: String,
    timestamp: u64,
}

enum Event {
    Created { id: String, meta: Metadata },
    Deleted { id: String },
}
