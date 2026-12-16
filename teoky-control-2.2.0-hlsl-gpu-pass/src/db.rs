use anyhow::Result;
use directories::ProjectDirs;
use rusqlite::{params, Connection};
use std::{fs, path::PathBuf};
use crate::model::{Priority, Task};

pub struct Store { conn: Connection }

impl Store {
    pub fn open() -> Result<Self> {
        let path = data_file()?;
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL;
            CREATE TABLE IF NOT EXISTS tasks (
                id TEXT PRIMARY KEY, title TEXT NOT NULL, project TEXT NOT NULL DEFAULT '',
                priority TEXT NOT NULL DEFAULT 'Normal', done INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL, due_at TEXT, last_notified_at TEXT
            );
            CREATE TABLE IF NOT EXISTS projects (
                id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, description TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS transactions (
                id TEXT PRIMARY KEY, kind TEXT NOT NULL, amount REAL NOT NULL,
                category TEXT NOT NULL DEFAULT '', note TEXT NOT NULL DEFAULT '',
                happened_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS recurring_payments (
                id TEXT PRIMARY KEY, title TEXT NOT NULL, amount REAL NOT NULL,
                category TEXT NOT NULL DEFAULT '', note TEXT NOT NULL DEFAULT '',
                next_due TEXT NOT NULL, cadence TEXT NOT NULL DEFAULT 'monthly',
                active INTEGER NOT NULL DEFAULT 1, last_notified_at TEXT
            );")?;
        // Safe migrations for databases created by earlier versions.
        let mut payment_stmt = conn.prepare("PRAGMA table_info(recurring_payments)")?;
        let payment_cols = payment_stmt.query_map([], |r| r.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(payment_stmt);
        if !payment_cols.iter().any(|c| c == "last_notified_at") {
            conn.execute("ALTER TABLE recurring_payments ADD COLUMN last_notified_at TEXT", [])?;
        }

        let mut stmt = conn.prepare("PRAGMA table_info(tasks)")?;
        let cols = stmt.query_map([], |r| r.get::<_, String>(1))?.collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        if !cols.iter().any(|c| c == "due_at") { conn.execute("ALTER TABLE tasks ADD COLUMN due_at TEXT", [])?; }
        if !cols.iter().any(|c| c == "last_notified_at") { conn.execute("ALTER TABLE tasks ADD COLUMN last_notified_at TEXT", [])?; }
        Ok(Self { conn })
    }

    pub fn list_tasks(&self) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare("SELECT id,title,project,priority,done,created_at,due_at,last_notified_at FROM tasks ORDER BY done ASC, CASE priority WHEN 'Urgent' THEN 0 WHEN 'High' THEN 1 WHEN 'Normal' THEN 2 ELSE 3 END, due_at IS NULL, due_at ASC, created_at DESC")?;
        let rows = stmt.query_map([], |row| {
            let p: String = row.get(3)?;
            Ok(Task { id: row.get(0)?, title: row.get(1)?, project: row.get(2)?, priority: match p.as_str() { "Urgent"=>Priority::Urgent,"High"=>Priority::High,"Low"=>Priority::Low,_=>Priority::Normal }, done: row.get::<_,i64>(4)? != 0, created_at: row.get(5)?, due_at: row.get(6)?, last_notified_at: row.get(7)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn add_task(&self, title: &str, project: &str, priority: Priority, due_at: Option<&str>) -> Result<()> {
        let id = uuid::Uuid::new_v4().to_string();
        let p = match priority { Priority::Low=>"Low",Priority::Normal=>"Normal",Priority::High=>"High",Priority::Urgent=>"Urgent" };
        self.conn.execute("INSERT INTO tasks (id,title,project,priority,done,created_at,due_at) VALUES (?1,?2,?3,?4,0,?5,?6)", params![id,title.trim(),project.trim(),p,chrono::Utc::now().to_rfc3339(),due_at])?;
        Ok(())
    }
    pub fn update_task(&self, id: &str, title: &str, project: &str, priority: Priority, due_at: Option<&str>) -> Result<()> {
        let p = match priority { Priority::Low=>"Low",Priority::Normal=>"Normal",Priority::High=>"High",Priority::Urgent=>"Urgent" };
        self.conn.execute(
            "UPDATE tasks SET title=?1, project=?2, priority=?3, due_at=?4, last_notified_at=NULL WHERE id=?5",
            params![title.trim(), project.trim(), p, due_at, id]
        )?;
        Ok(())
    }
    pub fn set_done(&self, id: &str, done: bool) -> Result<()> { self.conn.execute("UPDATE tasks SET done=?1 WHERE id=?2",params![done as i64,id])?; Ok(()) }
    pub fn delete_task(&self, id: &str) -> Result<()> { self.conn.execute("DELETE FROM tasks WHERE id=?1",[id])?; Ok(()) }
    pub fn mark_notified(&self, id: &str, at: &str) -> Result<()> { self.conn.execute("UPDATE tasks SET last_notified_at=?1 WHERE id=?2",params![at,id])?; Ok(()) }

    pub fn list_projects(&self) -> Result<Vec<(String, String)>> {
        let mut stmt = self.conn.prepare("SELECT name, description FROM projects ORDER BY name COLLATE NOCASE")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
    pub fn add_project(&self, name: &str, description: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO projects (id,name,description,created_at) VALUES (?1,?2,?3,?4)",
            params![uuid::Uuid::new_v4().to_string(), name.trim(), description.trim(), chrono::Utc::now().to_rfc3339()]
        )?;
        Ok(())
    }
    pub fn update_project(&self, old_name: &str, name: &str, description: &str) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("UPDATE projects SET name=?1, description=?2 WHERE name=?3", params![name.trim(), description.trim(), old_name])?;
        tx.execute("UPDATE tasks SET project=?1 WHERE project=?2", params![name.trim(), old_name])?;
        tx.commit()?;
        Ok(())
    }
    pub fn delete_project(&self, name: &str) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM projects WHERE name=?1", [name])?;
        tx.execute("UPDATE tasks SET project='' WHERE project=?1", [name])?;
        tx.commit()?;
        Ok(())
    }
    pub fn add_transaction(&self, kind: &str, amount: f64, category: &str, note: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO transactions (id,kind,amount,category,note,happened_at) VALUES (?1,?2,?3,?4,?5,?6)",
            params![uuid::Uuid::new_v4().to_string(), kind, amount, category.trim(), note.trim(), chrono::Local::now().to_rfc3339()]
        )?;
        Ok(())
    }
    pub fn list_transactions(&self) -> Result<Vec<(String, String, f64, String, String, String)>> {
        let mut stmt = self.conn.prepare("SELECT id,kind,amount,category,note,happened_at FROM transactions ORDER BY happened_at DESC LIMIT 500")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
    pub fn update_transaction(&self, id: &str, kind: &str, amount: f64, category: &str, note: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE transactions SET kind=?1, amount=?2, category=?3, note=?4 WHERE id=?5",
            params![kind, amount, category.trim(), note.trim(), id]
        )?;
        Ok(())
    }
    pub fn delete_transaction(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM transactions WHERE id=?1", [id])?;
        Ok(())
    }

    pub fn list_recurring_payments(&self) -> Result<Vec<(String, String, f64, String, String, String, String, bool, Option<String>)>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,title,amount,category,note,next_due,cadence,active,last_notified_at FROM recurring_payments ORDER BY active DESC,next_due ASC"
        )?;
        let rows = stmt.query_map([], |r| Ok((
            r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get::<_, i64>(7)? != 0, r.get(8)?
        )))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn add_recurring_payment(&self, title: &str, amount: f64, category: &str, note: &str, next_due: &str, cadence: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO recurring_payments (id,title,amount,category,note,next_due,cadence,active) VALUES (?1,?2,?3,?4,?5,?6,?7,1)",
            params![uuid::Uuid::new_v4().to_string(), title.trim(), amount, category.trim(), note.trim(), next_due, cadence]
        )?;
        Ok(())
    }

    pub fn set_recurring_active(&self, id: &str, active: bool) -> Result<()> {
        self.conn.execute("UPDATE recurring_payments SET active=?1 WHERE id=?2", params![active as i64, id])?;
        Ok(())
    }

    pub fn mark_recurring_notified(&self, id: &str, at: &str) -> Result<()> {
        self.conn.execute("UPDATE recurring_payments SET last_notified_at=?1 WHERE id=?2", params![at, id])?;
        Ok(())
    }

    pub fn delete_recurring_payment(&self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM recurring_payments WHERE id=?1", [id])?;
        Ok(())
    }

    pub fn complete_recurring_payment(&self, id: &str, next_due: &str, title: &str, amount: f64, category: &str, note: &str) -> Result<()> {
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO transactions (id,kind,amount,category,note,happened_at) VALUES (?1,'expense',?2,?3,?4,?5)",
            params![uuid::Uuid::new_v4().to_string(), amount, category, if note.is_empty() { title } else { note }, chrono::Local::now().to_rfc3339()]
        )?;
        tx.execute("UPDATE recurring_payments SET next_due=?1,last_notified_at=NULL WHERE id=?2", params![next_due, id])?;
        tx.commit()?;
        Ok(())
    }

}
fn data_file() -> Result<PathBuf> {
    let dirs = ProjectDirs::from("com","TEOKY","ControlCenter").ok_or_else(||anyhow::anyhow!("Не удалось определить папку данных Windows"))?;
    Ok(dirs.data_dir().join("teoky.sqlite3"))
}
