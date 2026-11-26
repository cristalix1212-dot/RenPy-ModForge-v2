use std::time::{Duration, Instant};

pub struct Typewriter {
    full: String,
    visible: String,
    index: usize,
    accumulator: f32,
    pause_until: Option<Instant>,
    done: bool,
}

impl Typewriter {
    pub fn new(full: &str) -> Self {
        Self {
            full: full.to_owned(),
            visible: String::new(),
            index: 0,
            accumulator: 0.0,
            pause_until: None,
            done: full.is_empty(),
        }
    }

    pub fn restored(full: &str) -> Self {
        Self {
            full: full.to_owned(),
            visible: strip_tags(full),
            index: full.len(),
            accumulator: 0.0,
            pause_until: None,
            done: true,
        }
    }

    pub fn visible(&self) -> &str {
        &self.visible
    }

    pub fn full(&self) -> &str {
        &self.full
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn tick(&mut self, dt: f32, now: Instant, chars_per_second: f32) {
        if self.done {
            return;
        }
        if let Some(pause_until) = self.pause_until {
            if now < pause_until {
                return;
            }
            self.pause_until = None;
        }

        self.accumulator += dt.clamp(0.0, 0.1) * chars_per_second.max(1.0);
        let mut budget = self.accumulator.floor() as u32;
        self.accumulator -= budget as f32;

        while budget > 0 && self.index < self.full.len() {
            let rest = &self.full[self.index..];

            if rest.starts_with("{w}") {
                self.index += 3;
                self.pause_until = Some(now + Duration::from_millis(450));
                return;
            }

            if rest.starts_with('{') {
                if let Some(end) = rest.find('}') {
                    self.index += end + 1;
                    continue;
                }
            }

            let Some(ch) = rest.chars().next() else {
                break;
            };
            self.visible.push(ch);
            self.index += ch.len_utf8();
            budget -= 1;
        }

        if self.index >= self.full.len() {
            self.done = true;
        }
    }

    pub fn finish(&mut self) {
        self.visible = strip_tags(&self.full);
        self.index = self.full.len();
        self.pause_until = None;
        self.done = true;
    }
}

pub fn strip_tags(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' {
            let mut closed = false;
            for next in chars.by_ref() {
                if next == '}' {
                    closed = true;
                    break;
                }
            }
            if !closed {
                result.push('{');
            }
        } else {
            result.push(ch);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::{strip_tags, Typewriter};

    #[test]
    fn types_and_finishes_instantly() {
        let mut typer = Typewriter::new("Hello");
        typer.finish();
        assert_eq!(typer.visible(), "Hello");
        assert!(typer.is_done());
    }

    #[test]
    fn skips_tags_and_pauses_on_wait() {
        assert_eq!(strip_tags("A {w} B {i}C{/i}"), "A  B C");
        let mut typer = Typewriter::new("A{w}B");
        typer.tick(10.0, Instant::now(), 1000.0);
        assert_eq!(typer.visible(), "A");
        assert!(!typer.is_done());
        typer.finish();
        assert_eq!(typer.visible(), "AB");
    }
}
