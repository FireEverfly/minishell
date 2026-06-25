use crate::command::{Command, CommandType, PipeCommand, Redirect};
use crate::error::ShellError;
use crate::history::History;

use std::env;
use std::fs::{File, OpenOptions};
use std::process::{Command as ProcessCommand, Stdio};

pub struct Executor {
    pub history: History,

    running: bool,
}

impl Executor {
    pub fn new() -> Self {
        Executor {
            history: History::new(),

            running: true,
        }
    }

    pub fn execute(&mut self, command: Command) -> Result<bool, ShellError> {
        match command.cmd_type {
            CommandType::Builtin => self.execute_builtin(command),

            CommandType::External => {
                self.execute_external(command)?;

                Ok(false)
            }
        }
    }

    fn execute_builtin(&mut self, command: Command) -> Result<bool, ShellError> {
        match command.program.as_str() {
            "exit" => {
                self.running = false;

                Ok(true)
            }

            "cd" => {
                if command.args.is_empty() {
                    return Err(ShellError::ExecuteError("cd requires path".into()));
                }

                env::set_current_dir(&command.args[0])?;

                Ok(false)
            }

            "pwd" => {
                let path = env::current_dir()?;

                println!("{}", path.display());

                Ok(false)
            }

            "history" => {
                self.history.print();

                Ok(false)
            }

            "help" => {
                println!("Built-in commands:");

                println!("cd <path>");

                println!("pwd");

                println!("history");

                println!("exit");

                Ok(false)
            }

            _ => Err(ShellError::ExecuteError("unknown command".into())),
        }
    }

    fn execute_external(&self, command: Command) -> Result<(), ShellError> {
        let mut process;

        if command.program == "dir" || command.program == "echo" || command.program == "type" {
            process = ProcessCommand::new("cmd");

            process.arg("/C");

            process.arg(command.program);

            process.args(command.args);
        } else {
            process = ProcessCommand::new(&command.program);

            process.args(&command.args);
        }

        match command.redirect {
            Redirect::None => {}

            Redirect::Output(path) => {
                let file = File::create(path)?;

                process.stdout(Stdio::from(file));
            }

            Redirect::Append(path) => {
                let file = OpenOptions::new().create(true).append(true).open(path)?;

                process.stdout(Stdio::from(file));
            }
        }

        let status = process.status()?;

        if !status.success() {
            return Err(ShellError::ExecuteError(format!(
                "program exit code:{}",
                status
            )));
        }

        Ok(())
    }

    pub fn execute_pipe(&self, pipe: PipeCommand) -> Result<(), ShellError> {
        let mut left = if pipe.left.program == "dir"
            || pipe.left.program == "echo"
            || pipe.left.program == "type"
        {
            let mut cmd = ProcessCommand::new("cmd");

            cmd.arg("/C");

            let mut text = pipe.left.program.clone();

            for arg in &pipe.left.args {
                text.push(' ');
                text.push_str(arg);
            }

            cmd.arg(text);

            cmd
        } else {
            let mut cmd = ProcessCommand::new(&pipe.left.program);

            cmd.args(&pipe.left.args);

            cmd
        };

        let mut first = left.stdout(Stdio::piped()).spawn()?;

        let stdout = first
            .stdout
            .take()
            .ok_or(ShellError::ExecuteError("pipe output error".into()))?;

        let mut right = ProcessCommand::new(&pipe.right.program);

        if pipe.right.program == "find" && !pipe.right.args.is_empty() {
            right.arg(format!("\"{}\"", pipe.right.args[0]));
        } else {
            right.args(&pipe.right.args);
        }

        let mut second = right.stdin(Stdio::from(stdout)).spawn()?;

        second.wait()?;

        first.wait()?;

        Ok(())
    }
}

#[cfg(test)]

mod tests {

    use super::*;

    #[test]

    fn executor_create() {
        let e = Executor::new();

        assert_eq!(e.running, true);
    }
}
