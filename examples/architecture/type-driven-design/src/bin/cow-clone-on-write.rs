use std::borrow::Cow;

// ANCHOR: sanitize_cow
fn sanitize_log_line<'a>(raw: &'a str) -> Cow<'a, str> {
    if raw.contains('\t') {
        Cow::Owned(raw.replace('\t', " "))
    } else {
        Cow::Borrowed(raw)
    }
}

fn write_audit_entry(line: &str) {
    println!("  -> audit entry: `{line}`");
}
// ANCHOR_END: sanitize_cow

// ANCHOR: cow_to_mut
fn append_warning_if_needed(text: &mut Cow<'_, str>, is_suspicious: bool) {
    if is_suspicious {
        text.to_mut().push_str(" [WARN: suspicious request]");
    }
}
// ANCHOR_END: cow_to_mut

fn main() {
    let clean_input = "GET /api/orders 200 OK";
    let res1 = sanitize_log_line(clean_input);
    println!("[clean] borrowed = {}", matches!(res1, Cow::Borrowed(_)));
    write_audit_entry(&res1);

    let dirty_input = "POST\t/api/login\t401";
    let res2 = sanitize_log_line(dirty_input);
    println!("[escaped] owned = {}", matches!(res2, Cow::Owned(_)));
    write_audit_entry(&res2);

    let mut msg: Cow<'_, str> = Cow::Borrowed("client 10.0.0.8");
    append_warning_if_needed(&mut msg, false);
    assert!(matches!(msg, Cow::Borrowed(_)));

    append_warning_if_needed(&mut msg, true);
    assert!(matches!(msg, Cow::Owned(_)));
    println!("[to_mut] `{msg}`");
}
