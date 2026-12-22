mod sample;

use sample::{File, Folder, Limits, Task, Tree};

fn main() {
    let one: &'static Tree = Box::leak(Box::new(sample::leaf(1)));
    let two: &'static Tree = Box::leak(Box::new(sample::joined(one, 2, one)));
    let three: &'static Tree = Box::leak(Box::new(sample::joined(two, 3, one)));
    let trees = [*one, *two, *three, sample::joined(one, 2, one), sample::joined(one, 3, two)];
    for a in &trees {
        println!("sum {:?}", sample::sum(a));
        println!("has_left {:?}", sample::has_left(*a));
        println!("far_left {:?}", sample::far_left(a));
        println!("left {:?}", sample::left(a).map(sample::sum));
        for b in &trees {
            println!("same {:?} {:?}", sample::same_tree(a, b), sample::same_left(a, b));
        }
    }

    let limits = Limits { least: 7 };
    let empty: &'static Folder = &Folder { first: None, inside: Limits { least: 7 } };
    let file: &'static File = Box::leak(Box::new(File { size: 1, folder: empty, limits }));
    let full: &'static Folder = Box::leak(Box::new(Folder { first: Some(file), inside: Limits { least: 8 } }));
    let files = [*file, sample::moved(file, 2), sample::moved(file, 1), File { size: 1, folder: full, limits }];
    for a in &files {
        println!("first_size {:?}", sample::first_size(a));
        println!("moved {:?}", sample::moved(a, 3).limits.least);
        println!("same_folder {:?} {:?}", sample::same_folder(a, empty), sample::same_folder(a, full));
        for b in &files {
            println!("same_file {:?}", sample::same_file(a, b));
        }
    }

    let mut tasks: Vec<&'static Task> = vec![Box::leak(Box::new(sample::new_task(None, false)))];
    for is_step in [false, true, true, false] {
        let last = tasks.last().copied();
        tasks.push(Box::leak(Box::new(sample::new_task(last, is_step))));
    }
    tasks.push(Box::leak(Box::new(sample::new_task(None, true))));
    tasks.push(Box::leak(Box::new(sample::new_task(Some(tasks[0]), false))));
    for a in &tasks {
        println!("length {:?}", sample::length(a));
        println!("steps {:?}", sample::steps(a));
        for b in &tasks {
            println!("same_task {:?}", sample::same_task(a, b));
        }
    }
}
