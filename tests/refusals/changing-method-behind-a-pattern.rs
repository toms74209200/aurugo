enum Light {
    Red,
    Green,
}

impl Light {
    fn turn(&mut self) {
        *self = Light::Green;
    }
}

enum Lamp {
    Lit(Light),
    Broken,
}

impl Lamp {
    fn turn(&mut self) {
        if let Lamp::Lit(light) = self {
            light.turn();
        }
    }
}
