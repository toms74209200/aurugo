pub fn many_lines() -> &'static str {
    "first
  second"
}

pub fn raw() -> &'static str {
    r"first
\
"
}

pub fn joined_lines() -> &'static str {
    "first \

     second"
}
