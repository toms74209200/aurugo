trait Area {
    fn size(&self) -> u32;
}

trait Text {
    fn size(&self) -> bool;
    fn length(&self) -> u32;
}

fn length<T: Area + Text>(value: &T) -> u32 {
    value.length()
}
