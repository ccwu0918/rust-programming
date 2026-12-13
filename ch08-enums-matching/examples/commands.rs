//! 解析控制指令並驅動馬達狀態機：enum 帶資料、match 必須窮盡所有情況。
//!
//! cargo run -p ch08-enums-matching --example commands

#[derive(Debug)]
enum Command {
    Start,
    Stop,
    SetRpm(u32),
    Status,
}

#[derive(Debug)]
enum State {
    Idle,
    Running { rpm: u32 },
    Fault(String),
}

fn parse(line: &str) -> Option<Command> {
    let mut words = line.split_whitespace();
    match (words.next()?, words.next()) {
        ("start", None) => Some(Command::Start),
        ("stop", None) => Some(Command::Stop),
        ("status", None) => Some(Command::Status),
        ("set", Some(n)) => n.parse().ok().map(Command::SetRpm),
        _ => None,
    }
}

/// 狀態轉移：用 (目前狀態, 指令) 一起比對
fn step(state: State, cmd: &Command) -> State {
    match (state, cmd) {
        (s, Command::Status) => {
            println!("    狀態：{s:?}");
            s
        }
        (State::Fault(why), _) => {
            println!("    故障中（{why}），忽略指令");
            State::Fault(why)
        }
        (State::Idle, Command::Start) => State::Running { rpm: 0 },
        (State::Running { rpm }, Command::Stop) => {
            println!("    從 {rpm} rpm 停止");
            State::Idle
        }
        (State::Running { .. }, Command::SetRpm(r)) if *r > 3000 => {
            State::Fault(format!("轉速 {r} 超過上限"))
        }
        (State::Running { .. }, Command::SetRpm(r)) => State::Running { rpm: *r },
        (s, c) => {
            println!("    在 {s:?} 狀態下無法執行 {c:?}");
            s
        }
    }
}

fn main() {
    let script = [
        "status", "set 1000", "start", "set 1500", "status", "fly", "set 5000", "start", "status",
    ];
    let mut state = State::Idle;
    for line in script {
        match parse(line) {
            Some(cmd) => {
                println!("> {line:<9} → {cmd:?}");
                state = step(state, &cmd);
            }
            None => println!("> {line:<9} → 看不懂的指令"),
        }
    }
}
