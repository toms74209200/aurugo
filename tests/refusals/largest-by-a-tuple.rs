fn oldest(users: &[(u8, String)]) -> Option<&(u8, String)> {
    users
        .iter()
        .max_by_key(|user| (user.0, user.1.len()))
}
