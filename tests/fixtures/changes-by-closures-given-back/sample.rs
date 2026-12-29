struct Giver;
impl Giver {
    fn give<F: FnMut() -> usize>(&self, next: F) -> F {
        next
    }
}
fn same<F: FnMut() -> usize>(next: F) -> F {
    next
}
fn same_of_two<F: FnMut() -> usize>(next: F) -> F {
    same(next)
}
fn same_change<F: FnMut(&usize) -> usize>(change: F) -> F {
    change
}
fn lent<F: FnMut() -> usize>(next: &F) -> &F {
    next
}
fn taken(mut next: impl FnMut() -> usize) -> usize {
    next() * 10 + next()
}
fn size(values: &[usize]) -> usize {
    values.len() * 10 + values[0]
}

fn moved_once() -> usize {
    let mut count = 1;
    let next = same(move || {
        count += 1;
        count
    });
    let mut other = next;
    other() * 10 + other()
}
fn moved_behind_a_reference() -> usize {
    let mut count = 1;
    let next = Giver.give(move || {
        count += 1;
        count
    });
    let mut other = *lent(&next);
    other() * 10 + other()
}
fn moved_behind_a_reference_each_time(starts: &[usize]) -> usize {
    let mut total = 0;
    for start in starts {
        let mut count = *start;
        let next = same(move || {
            count += 1;
            count
        });
        let borrowed = vec![lent(&next)];
        let mut other = *borrowed[0];
        total = total * 100 + other() * 10 + other();
    }
    total
}
fn copied_in_one_branch_of_two(first: bool) -> usize {
    let mut count = 1;
    let mut next = same_of_two(move || {
        count += 1;
        count
    });
    if first {
        taken(next)
    } else {
        next() + next()
    }
}
fn copied_before_a_return(early: Option<usize>) -> usize {
    let mut count = 1;
    let mut next = Giver.give(move || {
        count += 1;
        count
    });
    let Some(more) = early else {
        return taken(next);
    };
    next() + more + next()
}
fn given_back_by_an_assignment() -> usize {
    let mut count = 1;
    let mut next = same(move || {
        count += 1;
        count
    });
    let mut total = 0;
    for _ in 0..3 {
        let mut other = next;
        total = total * 10 + other();
        next = other;
    }
    total * 10 + next()
}
fn copied_without_a_change(more: usize) -> usize {
    let next = same(move || more + 1);
    let other = next;
    taken(next) + taken(other) + taken(next)
}
fn called_by_another_closure() -> usize {
    let mut count = 1;
    let mut next = same(|| {
        count += 1;
        count
    });
    let mut twice = same(|| next() * next());
    twice() + twice() + count
}
fn moved_into_a_closure(mut values: Vec<usize>) -> usize {
    let next = same(move || {
        values.push(1);
        values.len()
    });
    let once = || taken(next);
    once()
}
fn before_a_read_of_a_local() -> Vec<usize> {
    let mut count = 1;
    let next = same(|| {
        count += 1;
        count
    });
    vec![taken(next), count]
}
fn before_a_read_of_an_element(mut values: Vec<usize>) -> usize {
    let next = same_of_two(|| {
        values[0] += 1;
        values[0]
    });
    taken(next) + values[0]
}
fn before_a_read_behind_a_reference(count: &mut usize) -> (usize, usize) {
    let next = Giver.give(move || {
        *count += 1;
        *count
    });
    (taken(next), 1)
}
fn before_a_borrow(mut values: Vec<usize>) {
    let next = same(|| {
        values.insert(0, 7);
        values.len()
    });
    println!("{} {}", taken(next), size(&values));
}
fn in_an_iterator(values: &[usize]) -> usize {
    let mut sum = 0;
    let change = same_change(|value| {
        sum += value;
        sum * 2
    });
    let mut changed = values.iter().map(change);
    changed.next().unwrap_or(0) + sum
}
fn in_a_whole_iterator(values: &[usize]) -> usize {
    let mut sums = vec![0];
    let change = same_change(|value| {
        sums.push(value + sums[sums.len() - 1]);
        sums.len()
    });
    values.iter().map(change).sum::<usize>() + sums[2]
}
fn shown_after_a_later_read(mut values: Vec<usize>) {
    let next = same(|| {
        values.push(1);
        values.len()
    });
    println!("{1} {0}", taken(next), values.len());
}
fn shown_after_a_later_read_with_a_closure_around_it(mut values: Vec<usize>) {
    let mut next = same_of_two(|| {
        values.push(1);
        values.len()
    });
    println!("{1} {0}", taken(|| next() + 1), values.len());
}
fn shown_after_a_later_read_with_an_iterator(mut values: Vec<usize>, added: &[usize]) {
    let change = same_change(|value| {
        values.push(*value);
        values.len()
    });
    let mut changed = added.iter().map(change);
    println!("{1} {0}", changed.next().unwrap_or(0), values.len());
}

pub fn run() {
    println!("{} {}", moved_once(), moved_behind_a_reference());
    println!("{}", moved_behind_a_reference_each_time(&vec![1, 4]));
    println!("{}", copied_in_one_branch_of_two(true));
    println!("{}", copied_in_one_branch_of_two(false));
    println!("{}", copied_before_a_return(None));
    println!("{}", copied_before_a_return(Some(7)));
    println!("{}", given_back_by_an_assignment());
    println!("{}", copied_without_a_change(3));
    println!("{}", called_by_another_closure());
    println!("{}", moved_into_a_closure(vec![4, 5]));
    println!("{:?}", before_a_read_of_a_local());
    println!("{}", before_a_read_of_an_element(vec![4, 5]));
    let mut count = 5;
    println!("{:?}", before_a_read_behind_a_reference(&mut count));
    println!("{count}");
    before_a_borrow(vec![4, 5]);
    println!("{}", in_an_iterator(&vec![4, 5]));
    println!("{}", in_a_whole_iterator(&vec![4, 5]));
    shown_after_a_later_read(vec![4, 5]);
    shown_after_a_later_read_with_a_closure_around_it(vec![4, 5]);
    shown_after_a_later_read_with_an_iterator(vec![4, 5], &vec![6, 7]);
}
