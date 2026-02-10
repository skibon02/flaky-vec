#![no_main]

use arbitrary::Arbitrary;
use flaky_vec::FlakyVec;
use libfuzzer_sys::fuzz_target;

#[derive(Arbitrary, Debug)]
enum Op {
    Push(u8),
    Pop,
    Insert { index: u16, value: u8 },
    Remove { index: u16 },
    Get { index: u16 },
    Clear,
}

fuzz_target!(|ops: Vec<Op>| {
    let mut flaky: FlakyVec<_> = FlakyVec::new();
    let mut reference = Vec::new();

    for op in &ops {
        match op {
            Op::Push(v) => {
                flaky.push(*v);
                reference.push(*v);
            }
            Op::Pop => {
                let a = flaky.pop();
                let b = reference.pop();
                assert_eq!(a, b);
            }
            Op::Insert { index, value } => {
                if reference.is_empty() {
                    flaky.insert(0, *value);
                    reference.insert(0, *value);
                } else {
                    let i = (*index as usize) % (reference.len() + 1);
                    flaky.insert(i, *value);
                    reference.insert(i, *value);
                }
            }
            Op::Remove { index } => {
                if reference.is_empty() {
                    continue;
                }
                let i = (*index as usize) % reference.len();
                let a = flaky.remove(i);
                let b = reference.remove(i);
                assert_eq!(a, b);
            }
            Op::Get { index } => {
                if reference.is_empty() {
                    assert_eq!(flaky.get(0), None);
                    continue;
                }
                let i = (*index as usize) % reference.len();
                assert_eq!(flaky.get(i), Some(&reference[i]));
            }
            Op::Clear => {
                flaky.clear();
                reference.clear();
            }
        }

        assert_eq!(flaky.len(), reference.len(), "length diverged on {op:?}");

        let flaky_contents: Vec<u8> = flaky.iter().copied().collect();
        assert_eq!(flaky_contents, reference, "contents diverged on {op:?}");

        flaky.check_invariants();
    }
});
