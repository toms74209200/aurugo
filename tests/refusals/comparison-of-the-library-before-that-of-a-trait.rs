#[derive(PartialEq)]
struct Coin(u8);

trait Same {
    fn eq(self, other: &Coin) -> bool;
}

impl Same for Coin {
    fn eq(self, other: &Coin) -> bool {
        self.0 == other.0 + 1
    }
}

fn compared(coin: &Coin, other: &Coin) -> bool {
    coin.eq(other)
}
