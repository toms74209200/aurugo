fn shown(a: &[u8]) -> String {
    format!(
        "{a:?}
        {a:#x?}"
    )
}
