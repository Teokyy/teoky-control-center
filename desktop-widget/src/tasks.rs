use rusqlite::{params, Connection, Result};
use std::{env, fs, path::PathBuf};

#[derive(Clone, Debug)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

pub struct TaskStore(Connection);

impl TaskStore {
    pub fn open() -> Result<Self> {
        let root = env::var_os("APPDATA").map(PathBuf::from)
            .unwrap_or_else(env::temp_dir).join("TEOKY");
        fs::create_dir_all(&root).ok();
        let db = Connection::open(root.join("desktop-widget.sqlite3"))?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS tasks (
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               title TEXT NOT NULL CHECK(length(trim(title)) > 0),
               done INTEGER NOT NULL DEFAULT 0 CHECK(done IN (0,1)),
               created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
             );"
        )?;
        Ok(Self(db))
    }

    pub fn list(&self) -> Result<Vec<Task>> {
        let mut stmt = self.0.prepare(
            "SELECT id, title, done FROM tasks ORDER BY done ASC, id DESC LIMIT 8"
        )?;
        let rows = stmt.query_map([], |r| Ok(Task {
            id: r.get(0)?, title: r.get(1)?, done: r.get::<_, i64>(2)? != 0
        }))?;
        rows.collect()
    }

    pub fn add(&self, title: &str) -> Result<()> {
        let title = title.trim();
        if !title.is_empty() {
            self.0.execute("INSERT INTO tasks(title) VALUES (?1)", params![title])?;
        }
        Ok(())
    }

    pub fn toggle(&self, id: i64) -> Result<()> {
        self.0.execute(
            "UPDATE tasks SET done = CASE done WHEN 0 THEN 1 ELSE 0 END WHERE id=?1", [id]
        )?;
        Ok(())
    }

    pub fn counts(&self) -> Result<(u32, u32)> {
        self.0.query_row(
            "SELECT COALESCE(SUM(done=0),0), COALESCE(SUM(done=1),0) FROM tasks",
            [], |r| Ok((r.get::<_, i64>(0)? as u32, r.get::<_, i64>(1)? as u32))
        )
    }
}
