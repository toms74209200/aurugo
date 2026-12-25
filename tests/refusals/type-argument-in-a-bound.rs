trait Holds<'a> {
    fn get(&self) -> &'a str;
}

fn length<'a, T>(value: T) -> usize
where
    T: 'a + Holds<'a, u8>,
{
    value.get().len()
}
