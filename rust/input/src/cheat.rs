//! Codes that are typed while the game goes on (C: m_cheat.c).

/// A cheat code and how much of it has been typed.
pub struct Cheat {
    code: &'static [u8],
    /// How many characters of the player's choice follow the code, at most 2.
    parameters: usize,
    /// How many characters of the code and the parameters have been typed.
    typed: usize,
    parameter: [u8; 2],
}

impl Cheat {
    pub const fn new(code: &'static str) -> Self {
        Self::with_parameters(code, 0)
    }

    pub const fn with_parameters(code: &'static str, parameters: usize) -> Self {
        Self {
            code: code.as_bytes(),
            parameters,
            typed: 0,
            parameter: [0; 2],
        }
    }

    /// Feeds the next character; its parameters if that completes the cheat.
    ///
    /// A wrong character starts the code over, and does not count as the first one itself.
    pub fn check(&mut self, character: u8) -> Option<[u8; 2]> {
        match self.code.get(self.typed) {
            Some(&expected) if character != expected => self.typed = 0,
            Some(_) => self.typed += 1,
            None => {
                self.parameter[self.typed - self.code.len()] = character;
                self.typed += 1;
            }
        }
        if self.typed < self.code.len() + self.parameters {
            return None;
        }
        self.typed = 0;
        Some(self.parameter)
    }
}
