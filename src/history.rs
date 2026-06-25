#[derive(Debug)]
pub struct History {
    commands: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        History {
            commands: Vec::new(),
        }
    }

    pub fn add(&mut self, command: String) {
        self.commands.push(command);
    }

    pub fn print(&self) {
        if self.commands.is_empty() {
            println!("No history");

            return;
        }

        for (index, command) in self.commands.iter().enumerate() {
            println!("{} {}", index + 1, command);
        }
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }
}

#[cfg(test)]

mod tests {

    use super::*;

    #[test]

    fn history_add() {
        let mut h = History::new();

        h.add("pwd".into());

        assert_eq!(h.len(), 1);
    }
}
