use rusqlite::{Connection, OpenFlags, OptionalExtension, Result};
use std::path::Path;

pub struct Entry {
    pub word: String,
    pub phonetic: String,
    pub meaning: String,
    pub examples: Vec<(String, String)>,
}

pub struct Dictionary {
    db: Connection,
}

pub fn normalize(query: &str) -> String {
    query
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace('’', "'")
}

impl Dictionary {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        Ok(Self { db })
    }

    pub fn search(&self, input: &str) -> Result<Vec<String>> {
        let query = normalize(input);
        if query.is_empty() {
            return Ok(Vec::new());
        }
        // Bind the escaped prefix so SQLite can use the NOCASE indexes.
        let pattern = query
            .replace('!', "!!")
            .replace('%', "!%")
            .replace('_', "!_")
            + "%";
        let mut words = Vec::new();
        if let Some(exact) = self
            .db
            .query_row("SELECT word FROM entries WHERE word=?1", [&query], |r| {
                r.get(0)
            })
            .optional()?
        {
            words.push(exact);
        }
        for sql in [
            "SELECT word FROM entries WHERE frequency_rank>0 AND word LIKE ?1 ESCAPE '!'
                ORDER BY frequency_rank,word LIMIT 12",
            "SELECT word FROM entries WHERE word LIKE ?1 ESCAPE '!' ORDER BY word LIMIT 12",
        ] {
            let mut stmt = self.db.prepare_cached(sql)?;
            let rows = stmt.query_map([&pattern], |row| row.get::<_, String>(0))?;
            for row in rows {
                let word = row?;
                if !words.contains(&word) {
                    words.push(word);
                }
                if words.len() >= 12 {
                    return Ok(words);
                }
            }
        }
        Ok(words)
    }

    pub fn lookup(&self, word: &str) -> Result<Entry> {
        let (word, phonetic, meaning): (String, String, String) = self.db.query_row(
            "SELECT word,phonetic,meaning FROM entries WHERE word=?1",
            [word],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let mut stmt = self.db.prepare_cached(
            "SELECT english,chinese FROM examples WHERE word=?1 ORDER BY position LIMIT 2",
        )?;
        let examples = stmt
            .query_map([&word], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>>>()?;
        Ok(Entry {
            word,
            phonetic,
            meaning,
            examples,
        })
    }
}
