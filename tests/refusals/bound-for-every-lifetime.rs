fn same<T>(value: T) -> T
where
    T: for<'a> PartialEq<&'a T>,
{
    value
}
