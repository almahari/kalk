use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub const EXAMPLES: &str = "Project budget\nhours = 24\nrate = 85\nsubtotal = hours * rate\n20% of subtotal\n\nConversions\n10 km in mi\n100 USD to EUR\n\nSchedule\ntoday + 3 days\ntime in Tokyo\n\n#table1\nwidth,height\n12,34\n56,25\n#endtable\narea = table1[1].width * table1[1].height";

#[derive(Serialize, Deserialize, Clone)]
pub struct Note {
    pub id: u64,
    pub title: String,
    pub path: Option<PathBuf>,
    pub text: String,
    pub dirty: bool,
    pub original: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub notes: Vec<Note>,
    pub active: usize,
    next: u64,
    pub dark: bool,
    pub mono: bool,
    pub size: f32,
    pub accent: [u8; 3],
    pub night_accent: [u8; 3],
    pub definitions: String,
    pub online: bool,
}

impl Default for Session {
    fn default() -> Self {
        let mut session = Self {
            notes: vec![],
            active: 0,
            next: 1,
            dark: false,
            mono: true,
            size: 17.,
            accent: [89, 69, 205],
            night_accent: [177, 162, 255],
            definitions: String::new(),
            online: false,
        };
        session.examples();
        session
    }
}

impl Session {
    pub fn current(&self) -> &Note {
        &self.notes[self.active]
    }
    pub fn add(&mut self, title: String, text: String, path: Option<PathBuf>) {
        let original = path.as_ref().map(|_| text.clone());
        self.active = self.notes.len();
        self.notes.push(Note {
            id: self.next,
            title,
            text,
            path,
            dirty: false,
            original,
        });
        self.next += 1;
    }
    pub fn blank(&mut self) {
        self.add(format!("Note {}", self.next), String::new(), None);
    }
    pub fn examples(&mut self) {
        self.add("Examples".into(), EXAMPLES.into(), None);
    }
    pub fn remove(&mut self, index: usize) {
        self.notes.remove(index);
        if self.notes.is_empty() {
            self.blank();
        }
        if index < self.active || self.active == self.notes.len() {
            self.active -= 1;
        }
    }
    pub fn open(&mut self, path: PathBuf) -> io::Result<()> {
        if let Some(index) = self
            .notes
            .iter()
            .position(|n| n.path.as_ref() == Some(&path))
        {
            self.active = index;
        } else {
            self.add(filename(&path), fs::read_to_string(&path)?, Some(path));
        }
        Ok(())
    }
    pub fn save(&mut self, path: PathBuf, explicit: bool) -> io::Result<()> {
        if self
            .notes
            .iter()
            .enumerate()
            .any(|(i, n)| i != self.active && n.path.as_ref() == Some(&path))
        {
            return Err(io::Error::other("File is open in another tab"));
        }
        let note = &mut self.notes[self.active];
        if !explicit && fs::read_to_string(&path).ok() != note.original {
            return Err(io::Error::other(
                "File changed or moved. Use Save as to keep your edits.",
            ));
        }
        replace(&path, note.text.as_bytes())?;
        note.title = filename(&path);
        note.path = Some(path);
        note.original = Some(note.text.clone());
        note.dirty = false;
        Ok(())
    }
    pub fn restore(path: &Path) -> io::Result<Self> {
        let mut state: Self = serde_json::from_slice(&fs::read(path)?)?;
        if state.notes.is_empty() || state.active >= state.notes.len() {
            return Err(io::Error::other("Invalid session"));
        }
        for note in &mut state.notes {
            if !note.dirty
                && let Some(file) = &note.path
            {
                if let Ok(text) = fs::read_to_string(file) {
                    note.original = Some(text.clone());
                    note.text = text;
                } else {
                    note.dirty = true;
                }
            }
        }
        Ok(state)
    }
    pub fn persist(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        replace(path, &serde_json::to_vec(self)?)
    }
}

pub fn paths() -> (Option<PathBuf>, PathBuf) {
    ProjectDirs::from("app", "Kalk", "Kalk")
        .map(|dirs| {
            (
                Some(dirs.data_local_dir().join("session.json")),
                dirs.cache_dir().to_owned(),
            )
        })
        .unwrap_or_else(|| (None, std::env::temp_dir().join("kalk")))
}

fn filename(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut temp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    temp.write_all(bytes)?;
    if let Ok(meta) = path.metadata() {
        temp.as_file().set_permissions(meta.permissions())?;
    }
    temp.as_file().sync_all()?;
    temp.persist(path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restore_unsaved_and_protect_external_edits() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("example.txt");
        let snapshot = dir.path().join("session.json");
        let mut state = Session::default();
        state.blank();
        state.save(file.clone(), true).unwrap();
        state.notes[1].text = "42".into();
        state.notes[1].dirty = true;
        state.persist(&snapshot).unwrap();
        fs::write(&file, "external").unwrap();
        let mut loaded = Session::restore(&snapshot).unwrap();
        assert_eq!(loaded.current().text, "42");
        assert!(loaded.save(file.clone(), false).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "external");
        loaded.remove(0);
        loaded.remove(0);
        assert_eq!(loaded.current().text, "");
    }
}
