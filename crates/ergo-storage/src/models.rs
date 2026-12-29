use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodySide {
    Right,
    Left,
    Bilateral,
}

impl BodySide {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Right => "kanan",
            Self::Left => "kiri",
            Self::Bilateral => "bilateral",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "kiri" | "left" => Self::Left,
            "bilateral" => Self::Bilateral,
            _ => Self::Right,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MethodKind {
    Rula,
    Reba,
    Owas,
    Niosh,
}

impl MethodKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rula => "RULA",
            Self::Reba => "REBA",
            Self::Owas => "OWAS",
            Self::Niosh => "NIOSH",
        }
    }

    pub fn version(self) -> &'static str {
        match self {
            Self::Rula => "rula-1993-v1",
            Self::Reba => "reba-2000-v1",
            Self::Owas => "owas-v1",
            Self::Niosh => "niosh-94-110-2021-v1",
        }
    }

    pub fn from_db(s: &str) -> Option<Self> {
        match s {
            "RULA" => Some(Self::Rula),
            "REBA" => Some(Self::Reba),
            "OWAS" => Some(Self::Owas),
            "NIOSH" => Some(Self::Niosh),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub company: String,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProject {
    pub name: String,
    pub company: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub workstation: String,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewTask {
    pub project_id: i64,
    pub name: String,
    pub workstation: String,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assessment {
    pub id: i64,
    pub task_id: i64,
    pub method: String,
    pub side: String,
    pub assessor: String,
    pub assessed_at: String,
    pub inputs_json: String,
    pub result_json: String,
    pub method_version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAssessment {
    pub task_id: i64,
    pub method: MethodKind,
    pub side: BodySide,
    pub assessor: String,
    pub inputs_json: String,
    pub result_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Media {
    pub id: i64,
    pub assessment_id: i64,
    pub path: String,
    pub kind: String,
    pub frame_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMedia {
    pub assessment_id: i64,
    pub path: String,
    pub kind: String,
    pub frame_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Landmark {
    pub media_id: i64,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub confidence: f64,
    pub edited_by_user: bool,
}
