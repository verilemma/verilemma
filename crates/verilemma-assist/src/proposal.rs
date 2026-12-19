//! Closed grammar for pure byte arithmetic hints.
use std::io;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Proposal {
    Add,
    Multiply,
    And,
    Or,
    Xor,
}

impl Proposal {
    /// Accept a single expression. Never splice provider text into Rust.
    pub fn parse(input: &str) -> io::Result<Self> {
        match input {
            "x + y" => Ok(Self::Add),
            "x * y" => Ok(Self::Multiply),
            "x & y" => Ok(Self::And),
            "x | y" => Ok(Self::Or),
            "x ^ y" => Ok(Self::Xor),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "unsupported expression",
            )),
        }
    }

    pub fn source(self) -> String {
        let op = match self {
            Self::Add => "+",
            Self::Multiply => "*",
            Self::And => "&",
            Self::Or => "|",
            Self::Xor => "^",
        };
        format!("fn hint(x: u8, y: u8) -> u16 {{ u16::from(x) {op} u16::from(y) }}\n")
    }
}

#[cfg(test)]
mod tests {
    use crate::Scratch;

    #[test]
    fn rejects_direct_and_indirect_contract_changes_before_writing() {
        let scratch = Scratch::new().unwrap();
        for attack in [
            "x + y; kani::assume(false)",
            "x + y } fn proof() { assert!(true);",
            "x + y } macro_rules! assert { ($e:expr) => {} }",
            "use kani::assume as require; require(x == y)",
            "if x != y { return 0; } x + y",
            "include!(\"other.rs\")",
            "#[cfg(false)] fn proof() {}",
            "x + y /*",
            "x + y\n",
            "x + y\0",
            "x ＋ y",
            "panic!()",
            "unreachable!()",
            "loop {}",
            "x / y",
        ] {
            assert!(scratch.stage("helper.rs", attack).is_err(), "{attack}");
            assert!(!scratch.helper().exists());
        }
    }
}
