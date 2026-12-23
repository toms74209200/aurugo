trait Area {
    fn size(&self) -> u32;
}

trait Text {
    fn get_size(&self) -> bool;
}

struct Square {
    size: u32,
}

impl Area for Square {
    fn size(&self) -> u32 {
        self.size
    }
}

fn is_large<T>(value: &T) -> bool
where
    T: Area,
    T: Text,
{
    value.size() > 9 && value.get_size()
}
