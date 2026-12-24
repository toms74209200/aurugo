enum Token {
    End,
    Number(u8),
    Sum { left: u8, right: u8 },
}

struct Queue {
    numbers: Vec<u8>,
    limit: Option<u8>,
}

impl Queue {
    fn next(&mut self) -> Option<u8> {
        println!("next of {}", self.numbers.len());
        self.numbers.pop()
    }
}

fn below(a: u8, limit: u8) -> Option<u8> {
    println!("below {a} {limit}");
    if a < limit { Some(a + 1) } else { None }
}

fn token_at(a: u8) -> Token {
    match a {
        0 => Token::Number(3),
        1 => Token::Sum { left: 1, right: 2 },
        _ => Token::End,
    }
}

pub fn stack() {
    let mut stack = vec![5, 0, 3, 4];
    while let Some(top) = stack.pop() {
        if top == 3 {
            stack.push(1);
            continue;
        }
        if top == 0 {
            break;
        }
        println!("top {top}, left {}", stack.len());
    }
    println!("left {}", stack.len());
}

pub fn place() {
    let mut a = Some(1);
    while let Some(b) = a {
        println!("a {b}");
        a = below(b, 3);
    }
    let mut queue = Queue { numbers: Vec::new(), limit: Some(6) };
    while let Some(limit @ 1..) = queue.limit && queue.numbers.len() < 3 {
        queue.numbers.push(limit);
        queue.limit = if limit > 5 { Some(limit - 5) } else { None };
    }
    println!("numbers {}", queue.numbers.len());
}

pub fn calls() {
    let mut a = 0;
    while let Some(b) = below(a, 4) && b != 3 {
        a = b;
    }
    println!("a {a}");
    let mut queue = Queue { numbers: vec![9, 7, 2, 4], limit: Some(5) };
    while let Some(limit) = queue.limit && let Some(number) = queue.next() && number < limit {
        println!("number {number}");
    }
    println!("left {}", queue.numbers.len());
}

pub fn labels() {
    let mut rows = vec![vec![1, 2], vec![], vec![0, 6], vec![4, 5]];
    let mut sum = 0;
    'rows: while let Some(mut row) = rows.pop() {
        println!("row of {}", row.len());
        while let Some(number) = row.pop() {
            match number {
                0 => break 'rows,
                4 => continue 'rows,
                6 => {
                    sum += 10;
                    break;
                }
                _ => sum += number,
            }
        }
        rows.push(vec![0]);
    }
    println!("sum {sum}, rows {}", rows.len());
}

pub fn enums() {
    let mut turn = 0;
    while let Token::Number(a) | Token::Sum { left: a, .. } = token_at(turn) {
        println!("turn {turn} {a}");
        turn += 1;
    }
    while let Token::Sum { left, right } = token_at(turn - 1) && left < right {
        println!("sum {}", left + right);
        turn += 1;
    }
    println!("turn {turn}");
}

pub fn always() -> u8 {
    let mut a = 0;
    while let b = a + 1 {
        a = b;
        if b > 3 {
            break;
        }
    }
    while let Some(_) = below(a, 6) && let c = a * 2 && c < 10 {
        a += 1;
    }
    a
}

pub fn first_even(mut numbers: Vec<u8>) -> Option<u8> {
    while let Some(number) = numbers.pop() {
        if number % 2 == 0 {
            return Some(number);
        }
    }
    None
}

pub fn returned() {
    for numbers in vec![vec![1, 2, 3], vec![1, 3]] {
        if let Some(number) = first_even(numbers) {
            println!("even {number}");
        } else {
            println!("all odd");
        }
    }
    println!("always {}", always());
}
