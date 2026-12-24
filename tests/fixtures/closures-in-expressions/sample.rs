use std::collections::HashMap;
#[derive(Clone)]
struct T {
    items: Vec<i32>,
    last: Option<i32>,
    name: String,
}
fn tr(s: &str) -> i32 {
    println!("t {s}");
    s.len() as i32
}
fn sub(a: i32, b: i32) -> i32 {
    a - b
}
impl T {
    fn max(&self) -> Option<i32> {
        let mut m: Option<i32> = None;
        for i in &self.items {
            m = m.map(|b| if *i > b { *i } else { b }).or_else(|| Some(*i));
        }
        m
    }
    fn set(&mut self, n: i32) -> i32 {
        self.last = self
            .last
            .map(|l| {
                self.items.push(l);
                l + n
            })
            .or_else(|| Some(n));
        self.items.len() as i32
    }
}
fn parse(n: i32) -> Result<i32, String> {
    if n < 5 {
        Ok(n)
    } else {
        Err(format!("big {n}"))
    }
}
fn chain(n: i32) -> Result<i32, String> {
    let a = parse(n).map(|x| x * 3)?;
    parse(a).and_then(|b| {
        let c = parse(b)?;
        Ok(c + 1)
    })
}
pub fn run() {
    let mut t = T {
        items: vec![3, 9, 2],
        last: None,
        name: "t".to_string(),
    };
    println!("{}", t.max().unwrap());
    println!("{} {} {}", t.set(1), t.set(2), t.last.unwrap());
    for n in 0..6 {
        println!("{}", chain(n).unwrap_or_else(|e| { tr(&e) * -1 }));
    }
    let f = |a: &str| tr(a);
    println!("{}", sub(f("aa"), tr("b")) + f("cccc") * tr("dd"));
    println!(
        "{}",
        (if f("x") == 1 {
            |a: i32| a + 1
        } else {
            |a: i32| a - 1
        })(5)
    );
    let k = |a: i32| -> Result<i32, String> {
        let b = parse(a)?;
        Ok(b)
    };
    println!("{} {}", k(1).is_ok(), k(9).is_err());
    let len = t.items.len();
    let last = move || t.items[len - 1];
    println!("{}", last());
    let mut seen: HashMap<i32, i32> = HashMap::new();
    let mut add = |k: i32| {
        let n = seen.get(&k).copied().unwrap_or_else(|| 0) + 1;
        seen.insert(k, n);
        n
    };
    add(1);
    add(1);
    println!("{}", add(1));
    println!("{}", seen.len());
    let mut x = 1;
    let y = {
        let mut g = || {
            x *= 2;
            x
        };
        g() + g()
    };
    println!("{y} {x}");
    let mut log = String::new();
    let mut p = |s: &str| -> bool {
        log.push_str(s);
        s.len() > 1
    };
    if p("a") || p("bb") && !p("c") {
        println!("then");
    }
    let r = p("zz") && p("d");
    println!("{r} {log}");
    let mut i = 0;
    let mut next = || {
        i += 1;
        if i < 4 { Some(i) } else { None }
    };
    while let Some(n) = next() {
        println!("n {n}");
    }
    println!("{i}");
    let mut b = 3;
    let v = vec![
        b,
        {
            let mut g = || {
                b -= 1;
                b
            };
            g()
        },
        b,
    ];
    println!("{} {} {}", v[0], v[1], v[2]);
    let mut z = 10;
    z -= {
        let mut g = || {
            z += 5;
            z
        };
        g()
    };
    println!("{z}");
    let w = Some(2).map(|a| Some(a).map(|b| Some(b).map(|c| a + b + c)));
    println!("{}", w.unwrap().unwrap().unwrap());
    let nn: Option<Option<i32>> = Some(None);
    println!("{}", nn.and_then(|o| o).is_none());
    println!("{}", nn.map(|o| o.unwrap_or_else(|| 7)).unwrap());
    let e = |a: u8| a + 250;
    let j = |a: i32| 10 / a;
    println!("{} {}", e(5), j(3));
}
