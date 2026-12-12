use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::Value;
use std::process::Stdio;
use std::time::{Duration, Instant};

use crate::agent_tools::{validation, BuiltinTool};

#[derive(Debug, Deserialize)]
struct ShellArgs {
    command: String,
    #[serde(default)]
    timeout: Option<u64>,
}

pub fn shell_tool() -> BuiltinTool {
    crate::define_tool!(
        "shell",
        "Execute a shell command and return its output. Use with caution.",
        serde_json::json!({
            "type": "object",
            "properties": {
                "command": {
                    "type": "string",
                    "description": "The shell command to execute"
                },
                "timeout": {
                    "type": "integer",
                    "description": "Optional timeout in seconds (default: 30)",
                    "minimum": 1,
                    "maximum": 300
                }
            },
            "required": ["command"]
        }),
        shell
    )
}

// Program allowlist for the shell tool. The command still runs through
// `sh -c`, so we additionally reject shell metacharacters below; together
// these form a real boundary rather than a substring blacklist.
const ALLOWED_PROGRAMS: &[&str] = &[
    "cat",
    "ls",
    "echo",
    "grep",
    "find",
    "head",
    "tail",
    "wc",
    "sort",
    "uniq",
    "date",
    "pwd",
    "true",
    "false",
    "git",
    "jj",
];

// Shell metacharacters that would let a command escape the allowlisted
// program or smuggle in a second command / substitution.
const SHELL_METACHARACTERS: &[char] = &[';', '|', '&', '$', '`', '>', '<', '(', ')', '\n', '*', '?', '[', ']', '{', '}', '~', '!'];

fn validate_shell_command(command: &str) -> Result<()> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return Err(anyhow::anyhow!("Empty command"));
    }

    // 1. The program (first whitespace-separated token) must be allowlisted.
    let program = trimmed
        .split_whitespace()
        .next()
        .ok_or_else(|| anyhow::anyhow!("Empty command"))?;
    if !ALLOWED_PROGRAMS.contains(&program) {
        return Err(anyhow::anyhow!(
            "Command blocked by sandbox: program '{program}' is not in the allowlist"
        ));
    }

    // 2. No shell metacharacters anywhere in the command.
    for ch in command.chars() {
        if SHELL_METACHARACTERS.contains(&ch) {
            return Err(anyhow::anyhow!(
                "Command blocked by sandbox: contains shell metacharacter '{ch}'"
            ));
        }
    }

    // 3. Defense in depth: keep the old catastrophic-pattern blacklist.
    let forbidden = [
        "rm -rf /",
        ":(){ :|:& };:",
        "dd if=/dev/zero",
        "mkfs",
        "> /dev/sda",
        "mv / /dev/null",
    ];
    validation::forbidden(
        command,
        &forbidden,
        "Command blocked by sandbox: contains forbidden pattern '{pattern}'",
    )
}

pub fn shell(args: Value) -> Result<String> {
    let args: ShellArgs = serde_json::from_value(args)?;
    let timeout_secs = args.timeout.unwrap_or(30);

    if args.command.trim().is_empty() {
        return Err(anyhow::anyhow!("Empty command"));
    }

    validate_shell_command(&args.command)?;

    let command = args.command.clone();
    let mut child = std::process::Command::new("sh")
        .arg("-c")
        .arg(&command)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Failed to execute command: {}", args.command))?;

    // Poll instead of blocking, so a timeout can kill the child explicitly
    // instead of orphaning it.
    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(anyhow::anyhow!(
                        "Command timed out after {} seconds: {}",
                        timeout_secs,
                        args.command
                    ));
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                return Err(anyhow::anyhow!(
                    "Failed to execute command: {} ({e})",
                    args.command
                ));
            }
        }
    };

    let output = child.wait_with_output().with_context(|| {
        format!("Failed to collect output: {}", args.command)
    })?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    let mut result = String::new();
    result.push_str(&stdout);
    if !stderr.is_empty() {
        if !result.is_empty() {
            result.push('\n');
        }
        result.push_str(&stderr);
    }
    if !status.success() {
        if !result.is_empty() {
            result.push('\n');
        }
        result.push_str(&format!("[exit code: {}]", status.code().unwrap_or(-1)));
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_echo_works() {
        let result = shell(serde_json::json!({"command": "echo hello"})).unwrap();
        assert!(result.contains("hello"));
    }

    #[test]
    fn shell_empty_command_fails() {
        let result = shell(serde_json::json!({"command": ""}));
        assert!(result.is_err());
    }

    #[test]
    fn shell_rejects_program_outside_allowlist() {
        let result = shell(serde_json::json!({"command": "python3 -c 'print(1)'"}));
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("allowlist"));
    }

    #[test]
    fn shell_rejects_metacharacters() {
        // The old substring blacklist missed this; metachar rejection catches it.
        let result = shell(serde_json::json!({"command": "echo hi; rm -rf /"}));
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("metacharacter"));
    }

    #[test]
    fn shell_timeout_kills_child() {
        // tail -f /dev/null blocks forever; with a 1s timeout the child
        // must be killed and the call must return a timeout error.
        let result = shell(serde_json::json!({"command": "tail -f /dev/null", "timeout": 1}));
        let err = result.unwrap_err().to_string();
        assert!(err.contains("timed out"), "expected timeout error, got: {err}");
    }
}
