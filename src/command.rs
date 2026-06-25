use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum CommandType {
    Builtin,
    External,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Redirect {
    None,
    Output(String),
    Append(String),
}

#[derive(Debug, Clone)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    pub cmd_type: CommandType,
    pub redirect: Redirect,
}

impl Command {
    pub fn new(program: String, args: Vec<String>) -> Self {
        let cmd_type = match program.as_str() {
            "cd" | "exit" | "pwd" | "history" | "help" => CommandType::Builtin,
            _ => CommandType::External,
        };
        Command {
            program,
            args,
            cmd_type,
            redirect: Redirect::None,
        }
    }

    pub fn arg_count(&self) -> usize {
        self.args.len()
    }
}

pub trait Executable {
    fn name(&self) -> &str;
    fn info(&self) -> String;
}

impl Executable for Command {
    fn name(&self) -> &str {
        &self.program
    }

    fn info(&self) -> String {
        format!("{} {:?}", self.program, self.args)
    }
}

#[derive(Debug, Clone)]
pub struct PipeCommand {
    pub left: Command,
    pub right: Command,
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {:?}", self.program, self.args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_command() {
        let c = Command::new("echo".into(), vec!["hello".into()]);

        assert_eq!(c.program, "echo");
        assert_eq!(c.arg_count(), 1);
    }

    #[test]
    fn builtin_detect() {
        let c = Command::new("cd".into(), vec![]);

        assert_eq!(c.cmd_type, CommandType::Builtin);
    }

    #[test]
    fn trait_test() {
        let c = Command::new("dir".into(), vec![]);

        assert_eq!(c.name(), "dir");
    }
}
