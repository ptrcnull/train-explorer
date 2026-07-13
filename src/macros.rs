macro_rules! timed {
    ($action:literal, $block:block) => {{
        eprint!("{}... ", $action);
        let now = std::time::Instant::now();
        let res = $block;
        let elapsed = now.elapsed();
        eprintln!("done! {elapsed:?}");
        res
    }};
    ($action:literal, $expr:expr) => {{
        eprint!("{}... ", $action);
        let now = std::time::Instant::now();
        let res = $expr;
        let elapsed = now.elapsed();
        eprintln!("done! {elapsed:?}");
        res
    }};
}
pub(crate) use timed;
