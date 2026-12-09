use std::num::ParseIntError;

enum SizeError {
    MissingX,
    BadNumber(ParseIntError),
}

// ? calls From::from on the error, converting it to the function's error type
// if a conversion exists
impl From<ParseIntError> for SizeError {
    fn from(error: ParseIntError) -> Self {
        SizeError::BadNumber(error)
    }
}

fn parse_size(text: &str) -> Result<(u32, u32), SizeError> {
    let (w, h) = text.split_once('x').ok_or(SizeError::MissingX)?;
    let width = w.parse::<u32>()?;
    let height = h.parse::<u32>()?;
    Ok((width, height))
}

fn main() {
    for input in ["800x600", "800", "-800x600"] {
        match parse_size(input) {
            Ok((w, h)) => println!("{w} by {h}"),
            Err(SizeError::MissingX) => println!("{input}: no 'x'"),
            Err(SizeError::BadNumber(e)) => println!("{input}: {e}"),
        }
    }
}
