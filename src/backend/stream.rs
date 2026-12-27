use super::engine::base_command;
use super::models::Profile;
use crate::tf;
use std::io::{BufRead, BufReader};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

const MAX_LINES: usize = 4000;

/// A line-oriented stream backed by a long-running engine CLI process
/// (`logs -f` or `events -f`). The UI polls `snapshot()` and tracks how many
/// lines it has already consumed.
pub struct LineStream {
    lines: Arc<Mutex<Vec<String>>>,
    child: Arc<Mutex<Option<Child>>>,
}

impl LineStream {
    pub fn spawn(profile: &Profile, args: Vec<String>) -> Result<Self, String> {
        let mut cmd = base_command(profile);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| tf!("无法启动流式命令 `{}`：{}", profile.binary, e))?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));

        if let Some(out) = stdout {
            let buf = Arc::clone(&lines);
            thread::spawn(move || {
                let reader = BufReader::new(out);
                for line in reader.lines().map_while(Result::ok) {
                    push_line(&buf, line);
                }
            });
        }
        if let Some(err) = stderr {
            let buf = Arc::clone(&lines);
            thread::spawn(move || {
                let reader = BufReader::new(err);
                for line in reader.lines().map_while(Result::ok) {
                    let l = line.trim().to_string();
                    if !l.is_empty() {
                        push_line(&buf, line);
                    }
                }
            });
        }

        Ok(Self {
            lines,
            child: Arc::new(Mutex::new(Some(child))),
        })
    }

    pub fn snapshot(&self) -> Vec<String> {
        self.lines.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn stop(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut child) = guard.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    /// Returns false once the underlying process has exited.
    pub fn is_running(&self) -> bool {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(child) = guard.as_mut() {
                return matches!(child.try_wait(), Ok(None));
            }
        }
        false
    }
}

impl Drop for LineStream {
    fn drop(&mut self) {
        self.stop();
    }
}

fn push_line(buf: &Arc<Mutex<Vec<String>>>, line: String) {
    if let Ok(mut guard) = buf.lock() {
        if guard.len() >= MAX_LINES {
            let drop_count = guard.len() - MAX_LINES / 2;
            guard.drain(0..drop_count);
        }
        guard.push(line);
    }
}
