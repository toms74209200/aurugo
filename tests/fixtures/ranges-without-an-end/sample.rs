fn seen<T: std::fmt::Debug>(name: &str, value: T) -> T {
    println!("  {name} {value:?}");
    value
}

fn sum(a: u8, b: u8) -> Option<u8> {
    if a > u8::MAX - b { None } else { Some(a + b) }
}

pub fn mapped(a: u8) {
    let values: Vec<u8> = (a..).map(|x| seen("map", x) / 2).take(3).collect();
    println!("{values:?}");
    println!(
        "{}",
        (a..).take(4).map(|x| seen("take", x) as u32).sum::<u32>()
    );
    println!(
        "{:?}",
        (a..).enumerate().map(|x| seen("enumerate", x)).nth(2)
    );
}

pub fn sought(a: u8) {
    println!("{:?}", (a..).find(|x| seen("find", *x) % 2 == 0));
    println!("{:?}", (a..).position(|x| seen("position", x) % 3 == 0));
    println!("{}", (a..).any(|x| seen("any", x) == 254));
    println!("{}", (a..).all(|x| seen("all", x) < 254));
    println!("{:?}", (a..).find_map(|x| sum(x, 2)));
}

pub fn by_number(a: u8, count: usize) {
    println!("{:?}", (a..).nth(count));
    println!("{:?}", (a..).skip(count).next());
    println!("{:?}", (a..).skip(count).map(|x| seen("skip", x)).nth(1));
    println!("{:?}", (a..).map(|x| seen("map", x)).skip(count).next());
}

pub fn while_it_holds(a: u8) {
    let low = (a..).take_while(|x| seen("take_while", *x) < 253);
    println!("{}", low.count());
    let kept = (a..).map_while(|x| sum(seen("map_while", x), 3));
    println!("{:?}", kept.last());
    println!(
        "{:?}",
        (a..).skip_while(|x| seen("skip_while", *x) < 253).next()
    );
    println!("{:?}", (a..).filter(|x| seen("filter", *x) % 4 == 0).next());
    println!("{:?}", (a..).filter_map(|x| sum(x, 0)).nth(1));
}

pub fn numbered(a: u8, values: &[u8]) {
    for (value, number) in values.iter().zip((a..).map(|x| seen("right", x))) {
        println!("{value} {number}");
    }
    let left = values.iter().map(|x| seen("left", *x));
    println!("{:?}", left.zip(a..).last());
    let left = values.iter().map(|x| seen("left", x + 1));
    let texts: Vec<String> = left.zip(a..).map(|(x, y)| format!("{x} {y}")).collect();
    println!("{texts:?}");
}

pub fn numbered_first(a: u8, values: &[u8]) {
    println!("{:?}", (a..).zip(values).nth(1));
    println!("{}", (a..).zip(values).any(|(x, _)| seen("any", x) == 0));
    for (number, value) in (a..).zip(values) {
        println!("{number} {value}");
    }
}

pub fn counted(a: u8) -> u8 {
    for i in a.. {
        if i % 4 == 1 {
            continue;
        }
        println!("  counted {i}");
        if i == 252 {
            break;
        }
    }
    let mut steps = 0;
    'outer: for i in a.. {
        for j in i.. {
            steps += 1;
            if j % 5 == 0 {
                continue 'outer;
            }
            if steps > 6 {
                break 'outer;
            }
        }
    }
    println!("{steps}");
    for i in a.. {
        if i % 7 == 0 {
            return i;
        }
    }
    0
}

pub fn first_from(a: u8, wanted: impl Fn(u8) -> bool) -> u8 {
    for i in a.. {
        if wanted(i) {
            return i;
        }
    }
    panic!("nothing is wanted")
}

pub fn in_turn(a: u8, values: &[u8]) {
    let inner = values
        .iter()
        .flat_map(|x| (a..).map(move |y| (*x, y)).take(2));
    println!("{:?}", inner.collect::<Vec<_>>());
    let endless = values.iter().flat_map(|_| (a..).map(|y| seen("inner", y)));
    println!("{:?}", endless.take(3).last());
    let outer = (a..).flat_map(|x| vec![x; (x % 3) as usize]);
    println!("{:?}", outer.take(4).collect::<Vec<_>>());
    let filtered = (a..).filter(|x| x % 2 == 0).map(|x| seen("even", x));
    println!("{:?}", filtered.zip(values).next());
}

pub fn chained(a: u8, values: &[u8]) {
    let after = values.iter().copied().chain(a..);
    println!("{:?}", after.take(5).collect::<Vec<_>>());
    let before = (a..).chain(values.iter().copied());
    println!("{:?}", before.map(|x| seen("chain", x)).nth(3));
}

pub fn to_the_largest(a: u8) {
    println!("{}", (a..).map(|x| seen("sum", x) as u32).sum::<u32>());
}

pub fn counted_to_the_largest(a: u8) {
    for i in a.. {
        println!("  body {i}");
    }
}

pub fn held(a: u8, is_low: bool, values: &[u8]) {
    let mut ids = (a..).map(|x| seen("id", x));
    println!("{:?} {:?}", ids.next(), ids.next());
    for (value, id) in values.iter().zip(ids.by_ref()) {
        println!("{id} {value}");
    }
    println!("{:?}", ids.next());
    let mut chosen = if is_low {
        (0..).zip(values)
    } else {
        (a..).zip(values)
    };
    println!("{:?}", chosen.next());
    chosen = (a / 2..).zip(values);
    println!("{:?}", chosen.nth(1));
}

pub fn signed(a: i8) {
    println!("{:?}", (a..).skip(1).take(2).collect::<Vec<_>>());
    println!("{:?}", (-1..).zip(vec![a]).next());
    println!("{:?}", (i8::MIN..).nth(255));
}

pub fn characters(a: char, count: usize) {
    println!("{:?}", (a..).nth(count).map(|x| x as u32));
    for (i, x) in (a..).enumerate() {
        println!("  char {}", x as u32);
        if i == count {
            break;
        }
    }
}

pub fn literals(values: &[u8]) {
    println!("{:?}", (1usize..).zip(values).collect::<Vec<_>>());
    println!("{}", (1u64..).zip(values).map(|(x, _)| x).sum::<u64>());
    println!("{:?}", (-2i64..).zip(values).min_by_key(|x| x.1));
    let names: Vec<String> = (0..).map(|x| format!("a{x}")).take(values.len()).collect();
    println!("{names:?}");
    let mut kept = vec![9];
    kept.extend((1u64..).zip(values).map(|(x, y)| x * *y as u64));
    kept.extend((5..).take(2));
    println!("{kept:?}");
}

pub fn after(values: &[u8], from: usize) -> Option<usize> {
    (from..)
        .take_while(|&i| i < values.len())
        .find(|&i| values[i] == 0)
}
