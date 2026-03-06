enum Message {
    Text { content: String },
    Image { url: String, width: u32 },
}
