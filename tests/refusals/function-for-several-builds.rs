pub fn f() {}

#[cfg(any(test, unix))]
fn g() {}
