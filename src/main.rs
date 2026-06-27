fn main() {
    // Hello World in brainfuck
    let program = "++++++++[>++++[>++>+++>+++>+<<<<-]>+>+>->>+[<]<-]>>.>---.+++++++..+++.>>.<-.<.+++.------.--------.>>+.>++.";

    let mut tape = [0u8; 30000];
    let mut dp: usize = 0;
    let mut pc: usize = 0;

    let brackets = precompute_brackets(program);
    let bytes = program.as_bytes();

    while pc < bytes.len() {
        match bytes[pc] {
            b'>' => dp += 1,
            b'<' => dp -= 1,
            b'+' => tape[dp] = tape[dp].wrapping_add(1),
            b'-' => tape[dp] = tape[dp].wrapping_sub(1),
            b'.' => print!("{}", tape[dp] as char),
            b',' => {}
            b'[' => {
                if tape[dp] == 0 {
                    pc = brackets[pc];
                }
            }
            b']' => {
                if tape[dp] != 0 {
                    pc = brackets[pc];
                }
            }
            _ => {}
        }
        pc += 1
    }
    println!();
}

fn precompute_brackets(program: &str) -> Vec<usize> {
    let len = program.len();
    let bytes = program.as_bytes();
    let mut stack = Vec::<usize>::new();
    let mut map = vec![0usize; len];

    for idx in 0..len {
        match bytes[idx] {
            b'[' => {
                stack.push(idx);
            }
            b']' => {
                let open_idx = stack.pop().expect("Unmatched ]");
                map[open_idx] = idx;
                map[idx] = open_idx;
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        panic!("Unmatched ]")
    }
    map
}
