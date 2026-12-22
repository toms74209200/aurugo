#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tree {
    pub left: Option<&'static Tree>,
    pub value: u8,
    pub right: Option<&'static Tree>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Folder {
    pub first: Option<&'static File>,
    pub inside: Limits,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct File {
    pub size: u8,
    pub folder: &'static Folder,
    pub limits: Limits,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    pub least: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Task {
    pub next: Result<Option<&'static Task>, &'static str>,
    pub step: Step,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    Wait,
    After(Option<&'static Task>),
}

pub fn leaf(value: u8) -> Tree {
    Tree {
        left: None,
        value,
        right: None,
    }
}

pub fn joined(left: &'static Tree, value: u8, right: &'static Tree) -> Tree {
    Tree {
        right: Some(right),
        value,
        left: Some(left),
    }
}

pub fn sum(a: &Tree) -> u8 {
    let left = match a.left {
        Some(b) => sum(b),
        None => 0,
    };
    left + a.value
        + match a.right {
            Some(b) => sum(b),
            None => 0,
        }
}

pub fn has_left(a: Tree) -> bool {
    a.left != None
}

pub fn far_left(a: &Tree) -> Option<u8> {
    let b = a.left?;
    Some(b.left?.value)
}

pub fn left(a: &Tree) -> Option<&'static Tree> {
    a.left
}

pub fn same_tree(a: &Tree, b: &Tree) -> bool {
    a == b
}

pub fn same_left(a: &Tree, b: &Tree) -> bool {
    a.left == b.left
}

pub fn moved(a: &File, size: u8) -> File {
    File {
        folder: a.folder,
        limits: a.folder.inside,
        size,
    }
}

pub fn first_size(a: &File) -> Option<u8> {
    let first = a.folder.first?;
    Some(first.size)
}

pub fn same_file(a: &File, b: &File) -> bool {
    a == b
}

pub fn same_folder(a: &File, b: &Folder) -> bool {
    a.folder == b
}

pub fn new_task(next: Option<&'static Task>, is_step: bool) -> Task {
    Task {
        next: if is_step { Err("step") } else { Ok(next) },
        step: if is_step {
            Step::After(next)
        } else {
            Step::Wait
        },
    }
}

pub fn length(a: &Task) -> Result<u8, &'static str> {
    match (a.next)? {
        Some(b) => Ok(length(b)? + 1),
        None => Ok(1),
    }
}

pub fn steps(a: &Task) -> u8 {
    match a.step {
        Step::Wait => 0,
        Step::After(None) => 1,
        Step::After(Some(b)) => steps(b) + 2,
    }
}

pub fn same_task(a: &Task, b: &Task) -> bool {
    a == b
}
