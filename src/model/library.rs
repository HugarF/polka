use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Entry, MediaKind, RatingField};

const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    pub schema_version: u32,
    pub entries: Vec<Entry>,
    /// Extra field templates per media kind (name only → applied on add)
    #[serde(default)]
    pub field_templates: FieldTemplates,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FieldTemplates {
    #[serde(default)]
    pub movie: Vec<String>,
    #[serde(default)]
    pub game: Vec<String>,
}

impl FieldTemplates {
    pub fn for_kind(&self, kind: MediaKind) -> &[String] {
        match kind {
            MediaKind::Movie => &self.movie,
            MediaKind::Game => &self.game,
        }
    }

    pub fn for_kind_mut(&mut self, kind: MediaKind) -> &mut Vec<String> {
        match kind {
            MediaKind::Movie => &mut self.movie,
            MediaKind::Game => &mut self.game,
        }
    }

    pub fn remember(&mut self, kind: MediaKind, name: &str) {
        let list = self.for_kind_mut(kind);
        if !list.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            list.push(name.to_string());
        }
    }
}

impl Default for Library {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            entries: Vec::new(),
            field_templates: FieldTemplates::default(),
        }
    }
}

impl Library {
    pub fn entries_of(&self, kind: MediaKind) -> impl Iterator<Item = &Entry> {
        self.entries.iter().filter(move |e| e.kind == kind)
    }

    pub fn get(&self, id: Uuid) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn get_mut(&mut self, id: Uuid) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.id == id)
    }

    pub fn add(&mut self, mut entry: Entry) -> Uuid {
        // Apply remembered custom templates (if not already present)
        let templates = self.field_templates.for_kind(entry.kind).to_vec();
        for name in templates {
            if !entry.fields.iter().any(|f| f.name == name) {
                entry.fields.push(RatingField::custom(&name, 0.0));
            }
        }
        let id = entry.id;
        self.entries.push(entry);
        id
    }

    pub fn remove(&mut self, id: Uuid) -> Option<Entry> {
        let idx = self.entries.iter().position(|e| e.id == id)?;
        Some(self.entries.remove(idx))
    }

    pub fn count_of(&self, kind: MediaKind) -> usize {
        self.entries.iter().filter(|e| e.kind == kind).count()
    }

    pub fn migrate_if_needed(&mut self) {
        if self.schema_version < SCHEMA_VERSION {
            self.schema_version = SCHEMA_VERSION;
        }
    }
}
