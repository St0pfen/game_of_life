use std::io::Write;
use std::ops::RangeInclusive;
use std::str::FromStr;

/// Asks the user for a number until one inside `range` is entered.
///
/// Every line that cannot be parsed, and every parsed number outside `range`,
/// is answered with `invalid_message` and the prompt is repeated. Returns
/// `None` when the input stream ends (EOF) so callers can shut down instead
/// of panicking on a closed stdin.
pub fn ask_number<T, I, W>(
    lines: &mut I,
    out: &mut W,
    prompt: &str,
    range: RangeInclusive<T>,
    invalid_message: &str,
) -> Option<T>
where
    T: FromStr + Copy + PartialOrd,
    I: Iterator<Item = String>,
    W: Write,
{
    loop {
        if out.write_all(prompt.as_bytes()).is_err() || out.flush().is_err() {
            return None;
        }
        let line = lines.next()?;
        match line.trim().parse::<T>() {
            Ok(value) if range.contains(&value) => return Some(value),
            _ => {
                let _ = writeln!(out, "{}", invalid_message);
            }
        }
    }
}

/// One line-oriented view of stdin, shared by all prompts.
pub fn stdin_lines() -> impl Iterator<Item = String> {
    std::io::stdin().lines().map_while(Result::ok)
}

#[cfg(test)]
mod tests {
    use super::ask_number;

    fn ask(input: &[&str]) -> (Option<usize>, String) {
        let mut lines = input.iter().map(|line| line.to_string());
        let mut out = Vec::new();
        let value = ask_number(
            &mut lines,
            &mut out,
            "Please enter the size of the board (2-500): ",
            2..=500,
            "Please enter a value between 2 and 500.",
        );
        (value, String::from_utf8(out).unwrap())
    }

    #[test]
    fn reprompts_after_non_numeric_input() {
        let (value, output) = ask(&["abc", "42"]);
        assert_eq!(value, Some(42));
        assert!(output.contains("Please enter a value between 2 and 500."));
        assert_eq!(output.matches("Please enter the size").count(), 2);
    }

    #[test]
    fn reprompts_after_out_of_range_input() {
        let (value, output) = ask(&["1", "501", "7"]);
        assert_eq!(value, Some(7));
        assert_eq!(output.matches("Please enter a value").count(), 2);
    }

    #[test]
    fn rejects_floats_and_negative_numbers() {
        // `usize::from_str` rejects a sign, so both lines fall back to the prompt.
        let (value, output) = ask(&["2.5", "-4", "5"]);
        assert_eq!(value, Some(5));
        assert_eq!(output.matches("Please enter a value").count(), 2);
    }

    #[test]
    fn accepts_the_range_bounds() {
        assert_eq!(ask(&["2"]).0, Some(2));
        assert_eq!(ask(&["500"]).0, Some(500));
    }

    #[test]
    fn returns_none_on_eof_instead_of_panicking() {
        let (value, output) = ask(&["abc"]);
        assert_eq!(value, None);
        assert!(output.contains("Please enter a value between 2 and 500."));
    }
}
