pub fn value(a: Option<u8>) -> u8 {
    a.unwrap()
}

pub fn expected(a: &Option<u8>, name: &str) -> u8 {
    a.expect(&format!("no {name}"))
}

pub fn text(r: Result<u8, &str>) -> u8 {
    r.unwrap()
}

pub fn owned(r: Result<u8, String>) -> u8 {
    r.expect("bad\ntext")
}

pub fn borrowed(r: &Result<u8, String>) -> u8 {
    *r.as_ref().unwrap()
}

pub fn number(r: Result<bool, i64>) -> bool {
    r.unwrap()
}

pub fn truth(r: Result<String, bool>) -> String {
    r.unwrap()
}

pub fn unit(r: Result<u8, ()>) -> u8 {
    r.unwrap()
}

pub fn in_order(a: Option<u8>, b: Option<u8>) -> u8 {
    let sum = a.expect("no first") + b.expect("no second");
    sum + a.ok_or(sum).unwrap()
}

pub fn before(a: Option<u8>, items: &[&str]) -> u8 {
    a.expect(items[0])
}

pub fn unused(a: Option<u8>) {
    a.unwrap();
}

pub fn after(a: Option<u8>, b: u8) -> u8 {
    a.unwrap_or(b + 200)
}

pub fn found(names: &[String], index: usize) -> usize {
    names.get(index).unwrap().len()
}
