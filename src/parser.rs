use crate::command::{Command, PipeCommand, Redirect};
use crate::error::ShellError;

pub struct Parser;

impl Parser {
    pub fn new() -> Self {
        Parser
    }

    pub fn parse(&self, input: &str) -> Result<Command, ShellError> {
        let tokens = self.tokenize(input);

        if tokens.is_empty() {
            return Err(ShellError::ParseError("empty command".into()));
        }

        let program = tokens[0].clone();
        let mut args = Vec::new();
        let mut redirect = Redirect::None;

        let mut i = 1;

        while i < tokens.len() {
            match tokens[i].as_str() {
                ">" => {
                    if i + 1 >= tokens.len() {
                        return Err(ShellError::ParseError("missing output file".into()));
                    }

                    redirect = Redirect::Output(tokens[i + 1].clone());

                    i += 2;
                }

                ">>" => {
                    if i + 1 >= tokens.len() {
                        return Err(ShellError::ParseError("missing output file".into()));
                    }

                    redirect = Redirect::Append(tokens[i + 1].clone());

                    i += 2;
                }

                _ => {
                    args.push(tokens[i].clone());

                    i += 1;
                }
            }
        }

        let mut cmd = Command::new(program, args);

        cmd.redirect = redirect;

        Ok(cmd)
    }

    pub fn parse_pipe(&self, input: &str) -> Result<PipeCommand, ShellError> {
        let parts: Vec<&str> = input.split('|').collect();

        if parts.len() != 2 {
            return Err(ShellError::ParseError("only support one pipe".into()));
        }

        let mut right = self.parse(parts[1])?;

        Ok(PipeCommand {
            left: self.parse(parts[0])?,
            right,
        })
    }

    fn tokenize(&self, input: &str) -> Vec<String> {
        let mut result = Vec::new();

        let mut current = String::new();

        let mut quote = false;

        for c in input.chars() {
            match c {
                '"' => {
                    quote = !quote;
                }

                ' ' | '\t' if !quote => {
                    if !current.is_empty() {
                        result.push(current.clone());

                        current.clear();
                    }
                }

                _ => {
                    current.push(c);
                }
            }
        }

        if !current.is_empty() {
            result.push(current);
        }

        result
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn parse_test() {
        let parser = Parser::new();

        let cmd = parser.parse("echo hello").unwrap();

        assert_eq!(cmd.program, "echo");

        assert_eq!(cmd.args[0], "hello");
    }

    #[test]
    fn quote_test() {
        let parser = Parser::new();

        let cmd = parser.parse(r#"echo "hello world""#).unwrap();

        assert_eq!(cmd.args[0], "hello world");
    }

    #[test]
    fn pipe_test() {
        let parser = Parser::new();

        let pipe = parser.parse_pipe("dir | find txt").unwrap();

        assert_eq!(pipe.left.program, "dir");
    }
}
