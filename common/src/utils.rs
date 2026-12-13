pub fn get_train_date_num(params: &[String]) -> (Option<String>, String) {
    let mut params = params.iter();

    let first = params.next().cloned().unwrap_or_default();
    let second_args = params.cloned().collect::<Vec<String>>();
    let second = second_args.join("/");

    if first.contains('-') && first.len() == 10 {
        (Some(first), second)
    } else {
        (None, format!("{first}/{second}"))
    }
}
