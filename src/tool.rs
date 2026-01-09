use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;

pub struct Tool {
    pub name: String,

    pub script: String,
}

impl Tool {
    pub fn execute(&self, tx: Sender<String>) {
        let script = self.script.clone();

        thread::spawn(move || {
            _ = tx.send(format!("[script] \n{}\n\n", script));

            let mut child = match Command::new("bash")
                .arg("-c")
                .arg(&script)
                .env("TERM", "xterm-256color")
                .env("CLICOLOR_FORCE", "1")
                .env("FORCE_COLOR", "1")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(child) => child,
                Err(err) => {
                    _ = tx.send(format!("[error] failed to start: {err}\n"));
                    return;
                }
            };

            if let Some(stdout) = child.stdout.take() {
                let tx_stdout = tx.clone();
                thread::spawn(move || stream_lines(stdout, tx_stdout, ""));
            }
            if let Some(stderr) = child.stderr.take() {
                let tx_stderr = tx.clone();
                thread::spawn(move || stream_lines(stderr, tx_stderr, "err: "));
            }

            match child.wait() {
                Ok(status) => {
                    _ = tx.send(format!("[exit] {status}\n"));
                }
                Err(err) => {
                    _ = tx.send(format!("[error] wait failed: {err}\n"));
                }
            }
        });
    }
}

fn stream_lines<R: std::io::Read>(reader: R, tx: Sender<String>, prefix: &'static str) {
    let buf = BufReader::new(reader);
    for line in buf.lines() {
        match line {
            Ok(line) => {
                let _ = tx.send(format!("{prefix}{line}\n"));
            }
            Err(err) => {
                let _ = tx.send(format!("[error] read failed: {err}\n"));
                break;
            }
        }
    }
}
