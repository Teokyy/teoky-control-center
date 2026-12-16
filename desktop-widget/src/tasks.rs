use chrono::Utc;
use directories::ProjectDirs;
use rusqlite::{params, Connection, Result};
use std::{fs, path::PathBuf};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub due_at: Option<String>,
    pub done: bool,
}

pub struct TaskStore(Connection);

impl TaskStore {
    pub fn open() -> Result<Self> {
        let path: PathBuf = ProjectDirs::from("com", "TEOKY", "ControlCenter")
            .ok_or(rusqlite::Error::InvalidQuery)?
            .data_dir()
            .join("teoky.sqlite3");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        }
        let db = Connection::open(path)?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS tasks (
               id TEXT PRIMARY KEY, title TEXT NOT NULL, project TEXT NOT NULL DEFAULT '',
               priority TEXT NOT NULL DEFAULT 'Normal', done INTEGER NOT NULL DEFAULT 0,
               created_at TEXT NOT NULL, due_at TEXT, last_notified_at TEXT
              );
              CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY, value TEXT NOT NULL
              );",
        )?;
        let mut stmt = db.prepare("PRAGMA table_info(tasks)")?;
        let cols = stmt
            .query_map([], |r| r.get::<_, String>(1))?
            .collect::<Result<Vec<_>>>()?;
        drop(stmt);
        if !cols.iter().any(|c| c == "due_at") {
            db.execute("ALTER TABLE tasks ADD COLUMN due_at TEXT", [])?;
        }
        if !cols.iter().any(|c| c == "last_notified_at") {
            db.execute("ALTER TABLE tasks ADD COLUMN last_notified_at TEXT", [])?;
        }
        Ok(Self(db))
    }

    pub fn list(&self) -> Result<Vec<Task>> {
        let mut stmt = self.0.prepare(
            "SELECT id,title,due_at,done FROM tasks
             ORDER BY done ASC,
             CASE priority WHEN 'Urgent' THEN 0 WHEN 'High' THEN 1 WHEN 'Normal' THEN 2 ELSE 3 END,
             due_at IS NULL, due_at ASC, created_at DESC LIMIT 4",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Task {
                id: r.get(0)?,
                title: r.get(1)?,
                due_at: r.get(2)?,
                done: r.get::<_, i64>(3)? != 0,
            })
        })?;
        rows.collect()
    }

    pub fn add(&self, title: &str) -> Result<()> {
        let title = title.trim();
        if title.is_empty() {
            return Ok(());
        }
        self.0.execute(
            "INSERT INTO tasks (id,title,project,priority,done,created_at,due_at)
             VALUES (?1,?2,'','Normal',0,?3,NULL)",
            params![Uuid::new_v4().to_string(), title, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    pub fn toggle(&self, id: &str) -> Result<()> {
        self.0.execute(
            "UPDATE tasks SET done = CASE done WHEN 0 THEN 1 ELSE 0 END WHERE id=?1",
            [id],
        )?;
        Ok(())
    }

    pub fn counts(&self) -> Result<(u32, u32)> {
        self.0.query_row(
            "SELECT COALESCE(SUM(CASE WHEN done=0 THEN 1 ELSE 0 END),0),
                    COALESCE(SUM(CASE WHEN done=1 THEN 1 ELSE 0 END),0) FROM tasks",
            [],
            |r| Ok((r.get::<_, i64>(0)? as u32, r.get::<_, i64>(1)? as u32)),
        )
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        match self.0.query_row(
            "SELECT value FROM settings WHERE key=?1",
            params![key],
            |row| row.get::<_, String>(0),
        ) {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(error),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.0.execute(
            "INSERT INTO settings (key,value) VALUES (?1,?2)
             ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}
