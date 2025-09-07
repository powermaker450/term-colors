use core::time;
use std::{io::{self}, thread};
use crossterm::{cursor, execute, queue, style::{self, Color, Print}, terminal};
use rand::{distr::Alphanumeric, Rng};

fn get_color() -> Color {
    let mut rng = rand::rng();
    Color::Rgb {
        r: rng.random_range(0..=255),
        g: rng.random_range(0..=255),
        b: rng.random_range(0..=255)
    }
}

fn main() -> io::Result<()> {
    let mut rng = rand::rng();
    let mut stdout = io::stdout();
    execute!(stdout, terminal::Clear(terminal::ClearType::All))?;

    loop {
        for _ in 0..100 {
            let (cols, rows) = terminal::size()?;
            let x = rng.random_range(0..cols);

            for y in 0..rows {
                let s: String = rand::rng()
                    .sample_iter(&Alphanumeric)
                    .take(7)
                    .map(char::from)
                    .collect();

                queue!(
                    stdout,
                    cursor::MoveTo(x, y),
                    style::SetBackgroundColor(Color::Black),
                    style::SetForegroundColor(get_color()),
                    Print(s)
                )?;

                thread::sleep(time::Duration::from_millis(2));
            }
        }

        execute!(stdout, terminal::Clear(terminal::ClearType::All))?;
    }
}
