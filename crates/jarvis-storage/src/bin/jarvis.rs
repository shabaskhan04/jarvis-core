use jarvis_storage::{Error, Result, Store, MAX_ARCHIVE};
use std::io::{self, Read, Write};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).take(4).collect();
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    let mut db = Store::open("jarvis.db")?;
    match args.as_slice() {
        ["export"] => io::stdout()
            .lock()
            .write_all(&db.export()?)
            .map_err(|_| Error::Invalid),
        ["import"] => {
            let mut data = Vec::new();
            io::stdin()
                .lock()
                .take(MAX_ARCHIVE as u64 + 1)
                .read_to_end(&mut data)
                .map_err(|_| Error::Invalid)?;
            db.import(&data)
        }
        ["purge"] => db.purge(),
        ["snapshot", path] => db.snapshot(path),
        ["forget", "fact", subject, key] => db.forget_fact(subject, key),
        ["forget", "vault", label] => db.forget_vault(label),
        ["forget", "chunk", text] => db.forget_chunk(text),
        _ => Err(Error::Invalid),
    }
}
