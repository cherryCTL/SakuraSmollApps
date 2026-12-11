//! Internal child-process modes shared by every frontend binary.
//!
//! The SSH service launches interactive child tasks by re-invoking the
//! *current executable* with `--ssh-terminal` / `--ssh-server-action`
//! arguments inside a fresh terminal window. Whichever binary is running
//! (launcher, GUI or TUI) must therefore handle these modes before starting
//! any frontend. The modes print plain text, never touch a UI toolkit, and
//! keep the user's real TTY attached so sudo prompts and ssh itself behave
//! normally.

use crate::services::ssh;
use anyhow::{Result, bail};

/// Run an internal child mode when the argument vector starts with one.
/// Returns `Ok(true)` when the mode ran and the process should exit; the
/// caller returns immediately in that case.
pub fn run_if_internal(args: &[String]) -> Result<bool> {
    if args.first().is_some_and(|value| value == "--ssh-terminal") {
        run_ssh_terminal(&args[1..])?;
        return Ok(true);
    }
    if args
        .first()
        .is_some_and(|value| value == "--ssh-server-action")
    {
        run_ssh_server_action(&args[1..])?;
        return Ok(true);
    }
    Ok(false)
}

fn run_ssh_terminal(args: &[String]) -> Result<()> {
    use std::io::{self, IsTerminal};

    if args.len() != 4 {
        bail!("invalid internal SSH terminal arguments");
    }
    let host = &args[0];
    let user = &args[1];
    let port = if args[2].is_empty() {
        None
    } else {
        Some(args[2].as_str())
    };
    let pending_path = std::path::Path::new(&args[3]);

    println!("Sakura NetScope — SSH");
    let destination = if user.is_empty() {
        host.to_string()
    } else {
        format!("{user}@{host}")
    };
    println!("Connecting to {destination}…");
    println!(
        "Host verification and authentication use your normal OpenSSH configuration, keys and agent. Passwords are never saved by NetScope.\n"
    );
    match ssh::run_ssh_terminal_session(host, user, port, pending_path) {
        Ok(0) => println!("\nSSH session closed successfully."),
        Ok(code) => eprintln!("\nSSH session ended with exit code {code}."),
        Err(error) => eprintln!("\nSSH terminal task failed: {error:#}"),
    }

    if io::stdin().is_terminal() {
        wait_for_enter();
    }
    Ok(())
}

fn run_ssh_server_action(args: &[String]) -> Result<()> {
    use std::io::{self, IsTerminal};

    if args.len() != 5 {
        bail!("invalid internal SSH service-action arguments");
    }

    let action = &args[0];
    let manager = &args[1];
    let unit = &args[2];
    let boot_state = &args[3];
    let result_path = std::path::Path::new(&args[4]);

    println!("Sakura NetScope — SSH service");
    println!("Action: {action} {unit} ({manager})");
    println!(
        "A system privilege prompt may appear below. Enter your normal sudo password if requested.\n"
    );

    match ssh::run_server_action_task(action, manager, unit, boot_state, result_path) {
        Ok(0) => println!("\nSSH service action completed successfully."),
        Ok(code) => eprintln!("\nSSH service action failed with exit code {code}."),
        Err(error) => eprintln!("\nSSH service action failed: {error:#}"),
    }

    if io::stdin().is_terminal() {
        wait_for_enter();
    }
    Ok(())
}

fn wait_for_enter() {
    use std::io::{self, BufRead, Write};
    print!("Press Enter to close this terminal… ");
    let _ = io::stdout().flush();
    let mut line = String::new();
    let _ = io::stdin().lock().read_line(&mut line);
}

#[cfg(test)]
mod tests {
    #[test]
    fn ordinary_arguments_are_not_internal_modes() {
        let args = vec!["--gui".to_string()];
        assert!(!super::run_if_internal(&args).unwrap());
    }
}
