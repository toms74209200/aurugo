trait Area {
    fn area(&self) -> u32;

    fn total(
        &self,
        other: &impl Area,
    ) -> u32;
}
