fn show<T: Clone>(a: &T) {
    println!("{:#?}", vec![a.clone()]);
}
