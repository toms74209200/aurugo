struct Row<'a> {
    cells: &'a [u8],
}

fn f<'a>(rows: &mut [Row<'a>], cells: &'a [u8]) -> u8 {
    rows[0].cells[{
        rows[0].cells = cells;
        0
    }]
}
