use std::error::Error;
use std::hint::black_box;
use std::io::{self, BufRead, Write};
use std::time::Instant;

use paperplane_types as paperplane;
use teloxide_core::types as teloxide;

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;

fn verify(case: &str, data: &[u8]) -> Result<()> {
    let left: paperplane::Update = serde_json::from_slice(data)?;
    let right: teloxide::Update = serde_json::from_slice(data)?;
    let valid = match (case, left.kind, right.kind) {
        ("text", paperplane::UpdateKind::Message(a), teloxide::UpdateKind::Message(b)) => {
            a.text.as_deref() == Some("sample") && b.text() == Some("sample")
        }
        ("photo", paperplane::UpdateKind::Message(a), teloxide::UpdateKind::Message(b)) => {
            a.photo.len() == 1 && b.photo().is_some_and(|photos| photos.len() == 1)
        }
        (
            "callback_query",
            paperplane::UpdateKind::CallbackQuery(a),
            teloxide::UpdateKind::CallbackQuery(b),
        ) => a.chat_instance == "sample" && b.chat_instance == "sample",
        _ => false,
    };
    if !valid || left.update_id != 1 || right.id.0 != 1 {
        return Err(format!("unexpected or unsupported {case} update").into());
    }
    Ok(())
}

fn measure<'a, T>(
    data: &'a [u8],
    iterations: usize,
    parse: fn(&'a [u8]) -> serde_json::Result<T>,
) -> Result<u128> {
    let start = Instant::now();
    for _ in 0..iterations {
        drop(black_box(parse(black_box(data))?));
    }
    Ok(start.elapsed().as_nanos())
}

fn main() -> Result<()> {
    let mut cases = std::collections::BTreeMap::new();
    for arg in std::env::args().skip(1) {
        let (case, file) = arg.split_once('=').ok_or("expected case=path")?;
        let data = std::fs::read(file)?;
        verify(case, &data)?;
        cases.insert(case.to_owned(), data);
    }
    let mut output = io::stdout().lock();
    for request in io::stdin().lock().lines() {
        let request = request?;
        let mut fields = request.split_whitespace();
        let model = fields.next().ok_or("missing model")?;
        let data = cases
            .get(fields.next().ok_or("missing case")?)
            .ok_or("unknown case")?;
        let iterations = fields.next().ok_or("missing iteration count")?.parse()?;
        let ns = match model {
            "paperplane" => {
                measure::<paperplane::Update>(data, iterations, serde_json::from_slice)?
            }
            "teloxide" => measure::<teloxide::Update>(data, iterations, serde_json::from_slice)?,
            _ => return Err("unknown model".into()),
        };
        writeln!(output, "{ns}")?;
        output.flush()?;
    }
    Ok(())
}
