enum Command {
    Append(&'static str),
    Clear,
}

enum ConnState {
    Active { buf: String, ops: usize },
    Closed { total_ops: usize },
}

// ANCHOR: state_apply
impl ConnState {
    fn apply(&mut self, cmd: Command) {
        match (self, cmd) {
            (ConnState::Active { buf, ops }, Command::Append(chunk)) => {
                buf.push_str(chunk);
                *ops += 1;
            }
            (ConnState::Active { buf, ops }, Command::Clear) => {
                buf.clear();
                *ops += 1;
            }
            (ConnState::Closed { .. }, _) => {}
        }
    }

    fn close(&mut self) {
        if let ConnState::Active { ops, .. } = self {
            *self = ConnState::Closed { total_ops: *ops };
        }
    }
}
// ANCHOR_END: state_apply

fn main() {
    let mut state = ConnState::Active {
        buf: String::with_capacity(32),
        ops: 0,
    };
    let ptr_before = match &state {
        ConnState::Active { buf, .. } => buf.as_ptr(),
        ConnState::Closed { .. } => std::ptr::null(),
    };

    for cmd in [Command::Append("PING"), Command::Clear, Command::Append("PONG")] {
        state.apply(cmd);
    }

    if let ConnState::Active { buf, ops } = &state {
        assert_eq!(buf.as_ptr(), ptr_before);
        println!("active: {buf:?}, ops = {ops} (same heap buffer)");
    }

    state.close();
    if let ConnState::Closed { total_ops } = state {
        println!("closed after {total_ops} ops");
    }
}
