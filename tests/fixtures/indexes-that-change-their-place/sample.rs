#[derive(Clone, Copy)]
struct Line<'a> {
    cells: &'a [i32],
}

struct Row<'a> {
    cells: &'a [i32],
    behind: &'a Line<'a>,
    boxed: Box<Line<'a>>,
    pair: (&'a [i32], usize),
    lines: &'a [&'a [i32]],
    counts: Vec<Vec<i32>>,
    seen: usize,
}

impl Row<'_> {
    fn advance(&mut self, cell: usize) -> usize {
        self.seen += 1;
        self.cells = &self.cells[1..];
        self.boxed.cells = &self.boxed.cells[1..];
        self.pair.0 = &self.pair.0[1..];
        println!("advanced {}", self.seen);
        cell
    }
}

fn started<'a>(line: &'a Line<'a>, lines: &'a [&'a [i32]]) -> Row<'a> {
    let first = line.cells[0];
    Row {
        cells: line.cells,
        behind: line,
        boxed: Box::new(*line),
        pair: (line.cells, 0),
        lines,
        counts: vec![
            vec![first, first + 1],
            vec![first + 2, first + 3, first + 4],
        ],
        seen: 0,
    }
}

fn show(rows: &[Row]) {
    for row in rows {
        println!(
            "{:?} {:?} {:?} {:?} {:?} {}",
            row.cells, row.behind.cells, row.boxed.cells, row.pair.0, row.counts, row.seen
        );
    }
}

fn advance_all(rows: &mut [Row], cell: usize) -> usize {
    for i in 0..rows.len() {
        rows[i].advance(cell);
    }
    cell
}

pub fn read(kind: u8, at: usize, cell: usize) {
    let (near, far) = (vec![1, 2, 3, 4], vec![10, 20, 30]);
    let near = Line { cells: &near };
    let far = Line { cells: &far };
    let lines = vec![near.cells, far.cells];
    let mut both = vec![started(&near, &lines), started(&far, &lines)];
    let rows = &mut both[..];
    let mut i = at;
    let found = match kind {
        0 => rows[at].cells[rows[at].advance(cell)],
        1 => {
            rows[at].cells[{
                rows[at].cells = far.cells;
                cell
            }]
        }
        2 => {
            rows[at].cells[{
                rows[at] = started(&far, &lines);
                cell
            }]
        }
        3 => {
            rows[at].cells[{
                rows[at].seen += cell;
                rows[at].seen
            }]
        }
        4 => rows[at].cells[advance_all(rows, cell)],
        5 => rows[at].boxed.cells[rows[at].advance(cell)],
        6 => {
            rows[at].boxed.cells[{
                rows[at].boxed = Box::new(far);
                cell
            }]
        }
        7 => {
            rows[at].behind.cells[{
                rows[at].behind = &far;
                cell
            }]
        }
        8 => rows[at].pair.0[rows[at].advance(cell)],
        9 => {
            rows[i].cells[{
                i = 0;
                rows[i].advance(cell)
            }]
        }
        10 => {
            rows[{
                i += 1;
                i - 1
            }]
            .cells[{
                i = 0;
                rows[i].advance(cell)
            }]
        }
        11 => rows[at].cells[rows[at].advance(cell)] * 100 + rows[at].cells[rows[at].advance(cell)],
        12 => {
            let found = &rows[at].cells[rows[at].advance(cell)];
            *found
        }
        13 => {
            let mut inside = || rows[at].cells[rows[at].advance(cell)];
            inside() * 100 + inside()
        }
        14 => (&*rows[at].cells)[rows[at].advance(cell)],
        15 => rows[at].cells[1..][rows[at].advance(cell)],
        16 => {
            rows[at].lines[1][{
                rows[at].seen += 1;
                cell
            }]
        }
        _ => {
            rows[at].counts[1][{
                rows[at].seen += 1;
                cell
            }]
        }
    };
    println!("{found} {i}");
    show(rows);
}

pub fn read_slices(kind: u8, at: usize, cell: usize) {
    let (near, far) = (vec![1, 2, 3], vec![4, 5, 6, 7]);
    let mut both = vec![&near[..2], &near[..]];
    let lines = &mut both[..];
    let found = match kind {
        0 => {
            lines[at][{
                lines[at] = &far;
                println!("replaced");
                cell
            }]
        }
        1 => {
            lines[at][{
                lines[at] = &lines[at][1..];
                println!("shortened");
                cell
            }]
        }
        _ => {
            lines[at][{
                lines[0] = &far[4..];
                println!("emptied");
                cell
            }]
        }
    };
    println!("{found} {lines:?}");
}

pub fn assigned(kind: u8, at: usize, cell: usize) {
    let near = vec![1, 2, 3, 4];
    let near = Line { cells: &near };
    let lines = vec![near.cells];
    let mut both = vec![started(&near, &lines), started(&near, &lines)];
    let rows = &mut both[..];
    match kind {
        0 => {
            rows[at].counts[1][{
                rows[at].seen += 1;
                println!("seen");
                cell
            }] = 7
        }
        1 => {
            rows[at].counts[1][{
                rows[at].cells = &rows[at].cells[2..];
                println!("seen");
                cell
            }] += rows[at].cells[0]
        }
        2 => rows[at].counts[{
            rows[at].seen += 1;
            println!("seen");
            cell
        }]
        .push(7),
        3 => {
            let count = &mut rows[at].counts[1][{
                rows[at].seen += 1;
                println!("seen");
                cell
            }];
            *count += 7;
        }
        4 => {
            let counts = &mut rows[at].counts[1][{
                rows[at].seen += 1;
                println!("seen");
                cell
            }..];
            counts[0] = 7;
        }
        5 => {
            rows[at].counts[1][cell] = rows[at].cells[rows[at].advance(cell)];
        }
        _ => {
            rows[at].counts[1][cell] += rows[at].cells[rows[at].advance(cell)];
        }
    }
    show(rows);
}
