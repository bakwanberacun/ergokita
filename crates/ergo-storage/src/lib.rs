pub mod error;
pub mod models;

use std::path::Path;

use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension};

pub use error::StorageError;
pub use models::{
    Assessment, BodySide, Landmark, Media, MethodKind, NewAssessment, NewMedia, NewProject,
    NewTask, Project, Task,
};

const MIGRATION_V1: &str = r#"
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS projects (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    company TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    workstation TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS assessments (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER NOT NULL,
    method TEXT NOT NULL,
    side TEXT NOT NULL,
    assessor TEXT NOT NULL,
    assessed_at TEXT NOT NULL,
    inputs_json TEXT NOT NULL,
    result_json TEXT NOT NULL,
    method_version TEXT NOT NULL,
    FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS media (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    assessment_id INTEGER NOT NULL,
    path TEXT NOT NULL,
    kind TEXT NOT NULL,
    frame_ms INTEGER,
    FOREIGN KEY (assessment_id) REFERENCES assessments(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS landmarks (
    media_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    x REAL NOT NULL,
    y REAL NOT NULL,
    confidence REAL NOT NULL,
    edited_by_user INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (media_id, name),
    FOREIGN KEY (media_id) REFERENCES media(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_tasks_project ON tasks(project_id);
CREATE INDEX IF NOT EXISTS idx_assessments_task ON assessments(task_id);
CREATE INDEX IF NOT EXISTS idx_media_assessment ON media(assessment_id);
"#;

pub struct Storage {
    conn: Connection,
}

fn now_timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

impl Storage {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        let storage = Self { conn };
        storage.migrate()?;
        Ok(storage)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        let storage = Self { conn };
        storage.migrate()?;
        Ok(storage)
    }

    fn migrate(&self) -> Result<(), StorageError> {
        self.conn.execute_batch(MIGRATION_V1)?;
        let already_v1: Option<i64> = self
            .conn
            .query_row(
                "SELECT version FROM schema_migrations WHERE version = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        if already_v1.is_none() {
            self.conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
                params![now_timestamp()],
            )?;
        }
        Ok(())
    }

    pub fn create_project(&self, input: &NewProject) -> Result<Project, StorageError> {
        let name = input.name.trim();
        let company = input.company.trim();
        if name.is_empty() {
            return Err(StorageError::Validation(
                "Nama proyek tidak boleh kosong".to_string(),
            ));
        }
        let created_at = now_timestamp();
        self.conn.execute(
            "INSERT INTO projects (name, company, created_at) VALUES (?1, ?2, ?3)",
            params![name, company, created_at],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Project {
            id,
            name: name.to_string(),
            company: company.to_string(),
            created_at,
        })
    }

    pub fn list_projects(&self) -> Result<Vec<Project>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, company, created_at FROM projects ORDER BY id DESC")?;
        let rows = stmt.query_map([], |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                company: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn delete_project(&self, project_id: i64) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM projects WHERE id = ?1", params![project_id])?;
        Ok(())
    }

    pub fn create_task(&self, input: &NewTask) -> Result<Task, StorageError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(StorageError::Validation(
                "Nama tugas tidak boleh kosong".to_string(),
            ));
        }
        let workstation = input.workstation.trim();
        let notes = input.notes.trim();
        self.conn.execute(
            "INSERT INTO tasks (project_id, name, workstation, notes) VALUES (?1, ?2, ?3, ?4)",
            params![input.project_id, name, workstation, notes],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Task {
            id,
            project_id: input.project_id,
            name: name.to_string(),
            workstation: workstation.to_string(),
            notes: notes.to_string(),
        })
    }

    pub fn list_tasks(&self, project_id: i64) -> Result<Vec<Task>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, project_id, name, workstation, notes FROM tasks WHERE project_id = ?1 ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![project_id], |row| {
            Ok(Task {
                id: row.get(0)?,
                project_id: row.get(1)?,
                name: row.get(2)?,
                workstation: row.get(3)?,
                notes: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn delete_task(&self, task_id: i64) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM tasks WHERE id = ?1", params![task_id])?;
        Ok(())
    }

    pub fn save_assessment(&self, input: &NewAssessment) -> Result<Assessment, StorageError> {
        let assessor = input.assessor.trim();
        let assessor_final = if assessor.is_empty() {
            "Anonim"
        } else {
            assessor
        };
        let assessed_at = now_timestamp();
        let method_str = input.method.as_str();
        let side_str = input.side.as_str();
        let version = input.method.version();

        self.conn.execute(
            "INSERT INTO assessments (task_id, method, side, assessor, assessed_at, inputs_json, result_json, method_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                input.task_id,
                method_str,
                side_str,
                assessor_final,
                assessed_at,
                input.inputs_json,
                input.result_json,
                version
            ],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Assessment {
            id,
            task_id: input.task_id,
            method: method_str.to_string(),
            side: side_str.to_string(),
            assessor: assessor_final.to_string(),
            assessed_at,
            inputs_json: input.inputs_json.clone(),
            result_json: input.result_json.clone(),
            method_version: version.to_string(),
        })
    }

    pub fn list_assessments_for_task(&self, task_id: i64) -> Result<Vec<Assessment>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, task_id, method, side, assessor, assessed_at, inputs_json, result_json, method_version
             FROM assessments WHERE task_id = ?1 ORDER BY id DESC",
        )?;
        let rows = stmt.query_map(params![task_id], |row| {
            Ok(Assessment {
                id: row.get(0)?,
                task_id: row.get(1)?,
                method: row.get(2)?,
                side: row.get(3)?,
                assessor: row.get(4)?,
                assessed_at: row.get(5)?,
                inputs_json: row.get(6)?,
                result_json: row.get(7)?,
                method_version: row.get(8)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn get_assessment(&self, assessment_id: i64) -> Result<Assessment, StorageError> {
        self.conn
            .query_row(
                "SELECT id, task_id, method, side, assessor, assessed_at, inputs_json, result_json, method_version
                 FROM assessments WHERE id = ?1",
                params![assessment_id],
                |row| {
                    Ok(Assessment {
                        id: row.get(0)?,
                        task_id: row.get(1)?,
                        method: row.get(2)?,
                        side: row.get(3)?,
                        assessor: row.get(4)?,
                        assessed_at: row.get(5)?,
                        inputs_json: row.get(6)?,
                        result_json: row.get(7)?,
                        method_version: row.get(8)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| StorageError::NotFound(format!("Asesmen #{assessment_id}")))
    }

    pub fn delete_assessment(&self, assessment_id: i64) -> Result<(), StorageError> {
        self.conn.execute(
            "DELETE FROM assessments WHERE id = ?1",
            params![assessment_id],
        )?;
        Ok(())
    }

    pub fn add_media(&self, input: &NewMedia) -> Result<Media, StorageError> {
        self.conn.execute(
            "INSERT INTO media (assessment_id, path, kind, frame_ms) VALUES (?1, ?2, ?3, ?4)",
            params![input.assessment_id, input.path, input.kind, input.frame_ms],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(Media {
            id,
            assessment_id: input.assessment_id,
            path: input.path.clone(),
            kind: input.kind.clone(),
            frame_ms: input.frame_ms,
        })
    }

    pub fn list_media_for_assessment(
        &self,
        assessment_id: i64,
    ) -> Result<Vec<Media>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, assessment_id, path, kind, frame_ms FROM media WHERE assessment_id = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![assessment_id], |row| {
            Ok(Media {
                id: row.get(0)?,
                assessment_id: row.get(1)?,
                path: row.get(2)?,
                kind: row.get(3)?,
                frame_ms: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }

    pub fn upsert_landmark(&self, lm: &Landmark) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO landmarks (media_id, name, x, y, confidence, edited_by_user)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(media_id, name) DO UPDATE SET
                x = excluded.x,
                y = excluded.y,
                confidence = excluded.confidence,
                edited_by_user = excluded.edited_by_user",
            params![
                lm.media_id,
                lm.name,
                lm.x,
                lm.y,
                lm.confidence,
                i64::from(lm.edited_by_user)
            ],
        )?;
        Ok(())
    }

    pub fn list_landmarks_for_media(&self, media_id: i64) -> Result<Vec<Landmark>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT media_id, name, x, y, confidence, edited_by_user FROM landmarks WHERE media_id = ?1 ORDER BY name ASC",
        )?;
        let rows = stmt.query_map(params![media_id], |row| {
            let edited: i64 = row.get(5)?;
            Ok(Landmark {
                media_id: row.get(0)?,
                name: row.get(1)?,
                x: row.get(2)?,
                y: row.get(3)?,
                confidence: row.get(4)?,
                edited_by_user: edited != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(StorageError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_crud_and_cascade_work() {
        let db = Storage::open_in_memory().expect("in-memory db");

        let proj = db
            .create_project(&NewProject {
                name: "Audit Lini Perakitan".to_string(),
                company: "PT Contoh Mandiri".to_string(),
            })
            .expect("create project");
        assert_eq!(db.list_projects().expect("list").len(), 1);

        let task = db
            .create_task(&NewTask {
                project_id: proj.id,
                name: "Pemasangan Baut Panel".to_string(),
                workstation: "Stasiun B2".to_string(),
                notes: "Shift pagi".to_string(),
            })
            .expect("create task");
        assert_eq!(db.list_tasks(proj.id).expect("list tasks").len(), 1);

        let assess = db
            .save_assessment(&NewAssessment {
                task_id: task.id,
                method: MethodKind::Rula,
                side: BodySide::Right,
                assessor: "Andi".to_string(),
                inputs_json: "{\"sample\":1}".to_string(),
                result_json: "{\"final_score\":6}".to_string(),
            })
            .expect("save assessment");

        let fetched = db.get_assessment(assess.id).expect("fetch");
        assert_eq!(fetched.method, "RULA");
        assert_eq!(fetched.side, "kanan");

        let media = db
            .add_media(&NewMedia {
                assessment_id: assess.id,
                path: "foto_samping.jpg".to_string(),
                kind: "image".to_string(),
                frame_ms: None,
            })
            .expect("add media");

        db.upsert_landmark(&Landmark {
            media_id: media.id,
            name: "shoulder".to_string(),
            x: 320.5,
            y: 180.0,
            confidence: 0.92,
            edited_by_user: true,
        })
        .expect("upsert landmark");

        let lms = db.list_landmarks_for_media(media.id).expect("list lms");
        assert_eq!(lms.len(), 1);
        assert!(lms[0].edited_by_user);

        db.delete_project(proj.id).expect("cascade delete");
        assert!(db.list_tasks(proj.id).expect("empty").is_empty());
        assert!(db
            .list_assessments_for_task(task.id)
            .expect("empty")
            .is_empty());
    }

    #[test]
    fn empty_project_name_is_rejected() {
        let db = Storage::open_in_memory().expect("in-memory db");
        let err = db.create_project(&NewProject {
            name: "   ".to_string(),
            company: "PT X".to_string(),
        });
        assert!(matches!(err, Err(StorageError::Validation(_))));
    }
}
