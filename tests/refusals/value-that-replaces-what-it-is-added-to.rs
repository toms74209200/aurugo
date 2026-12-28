fn f<'a>(mut a: &'a mut String, b: &'a mut String) {
    *a += {
        a = b;
        "c"
    };
}
