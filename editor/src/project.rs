//! A filmmaker project points to editable shots, their DMX templates, and a shared asset library.
use super::{Editor, Shot, dmx, shot};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    name: String,
    shot: PathBuf,
    template: PathBuf,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    name: String,
    assets: PathBuf,
    shots: Vec<Entry>,
    #[serde(skip)]
    path: PathBuf,
}

impl Project {
    fn resolve(&self, p: &Path) -> PathBuf {
        self.path.parent().unwrap_or(Path::new(".")).join(p)
    }

    fn write(&self) -> Result<(), String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&self.path, json).map_err(|e| e.to_string())
    }
}

impl Editor {
    pub(super) fn project_shot_name(&self) -> Option<&str> {
        self.project
            .as_ref()?
            .shots
            .get(self.project_index)
            .map(|e| e.name.as_str())
    }

    pub(super) fn project_title(&self) -> Option<&str> {
        self.project.as_ref().map(|p| p.name.as_str())
    }

    pub(super) fn can_switch(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        use rfd::{MessageButtons, MessageDialog, MessageDialogResult};
        match MessageDialog::new()
            .set_title("Unsaved shot")
            .set_description("Save your shot before switching?")
            .set_buttons(MessageButtons::YesNoCancel)
            .show()
        {
            MessageDialogResult::Yes => {
                if let Some(path) = self.path.clone().or_else(|| {
                    rfd::FileDialog::new()
                        .add_filter("Shot", &["json"])
                        .save_file()
                }) {
                    self.save(path);
                    !self.dirty
                } else {
                    false
                }
            }
            MessageDialogResult::No => true,
            _ => false,
        }
    }

    fn activate(&mut self, project: Project, n: usize) -> Result<(), String> {
        let entry = project.shots.get(n).ok_or("Project contains no shots")?;
        let file = project.resolve(&entry.shot);
        let template = project.resolve(&entry.template);
        let assets = project.resolve(&project.assets);
        if !assets.is_dir() {
            return Err(format!("Missing asset library: {}", assets.display()));
        }
        let data =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let desc = Shot::parse(&data)?;
        let bytes = std::fs::read(&template).map_err(|e| format!("{}: {e}", template.display()))?;
        let sets = shot::animsets(&dmx::read(&bytes)?);
        if !self.can_switch() {
            return Ok(());
        }
        if self.assets.as_ref() != Some(&assets) {
            self.set_assets(assets);
        }
        self.template = Some(template);
        self.sets = sets;
        self.load_shot(file, desc);
        self.recent_project = Some(project.path.clone());
        self.project = Some(project);
        self.remember();
        self.project_index = n;
        Ok(())
    }

    pub(super) fn open_project(&mut self, path: PathBuf) -> Result<(), String> {
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut project: Project = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        project.path = path;
        self.activate(project, 0)
    }

    pub(super) fn pick_project(&mut self) {
        if let Some(file) = rfd::FileDialog::new()
            .add_filter("Filmmaker project", &["s2fm"])
            .pick_file()
            && let Err(e) = self.open_project(file)
        {
            self.status = e;
        }
    }

    pub(super) fn project_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Project", |ui| {
            if ui.button("Open project...").clicked() {
                self.pick_project();
                ui.close();
            }
            let ready = self.path.is_some() && self.template.is_some() && self.assets.is_some();
            if ui
                .add_enabled(ready, egui::Button::new("Create project from shot..."))
                .on_disabled_hover_text("Open a shot and set its template and assets folder first.")
                .clicked()
            {
                if let (Some(shot), Some(template), Some(assets), Some(path)) = (
                    &self.path,
                    &self.template,
                    &self.assets,
                    rfd::FileDialog::new()
                        .add_filter("Filmmaker project", &["s2fm"])
                        .save_file(),
                ) {
                    let relative = |p: &Path| {
                        p.strip_prefix(path.parent().unwrap_or(Path::new(".")))
                            .unwrap_or(p)
                            .to_owned()
                    };
                    let name = shot
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let entry = Entry {
                        name,
                        shot: relative(shot),
                        template: relative(template),
                    };
                    let p = Project {
                        name: path
                            .file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        assets: relative(assets),
                        shots: vec![entry],
                        path,
                    };
                    match p.write() {
                        Ok(()) => {
                            self.recent_project = Some(p.path.clone());
                            self.project = Some(p);
                            self.remember();
                            self.project_index = 0;
                        }
                        Err(e) => self.status = e,
                    }
                }
                ui.close();
            }
            if ui
                .add_enabled(
                    self.project.is_some(),
                    egui::Button::new("Add existing shot..."),
                )
                .clicked()
            {
                let select = || {
                    let file = rfd::FileDialog::new()
                        .add_filter("Shot", &["json"])
                        .pick_file()?;
                    let sibling = file.with_file_name("template.dmx");
                    let template = if sibling.is_file() {
                        sibling
                    } else {
                        rfd::FileDialog::new()
                            .set_title("Select shot template")
                            .add_filter("DMX", &["dmx"])
                            .pick_file()?
                    };
                    Some((file, template))
                };
                if let Some((file, template)) = select()
                    && let Some(mut p) = self.project.clone()
                {
                    let dir = p.path.parent().unwrap_or(Path::new("."));
                    let name = file
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    p.shots.push(Entry {
                        name,
                        shot: file.strip_prefix(dir).unwrap_or(&file).to_owned(),
                        template: template.strip_prefix(dir).unwrap_or(&template).to_owned(),
                    });
                    match p.write() {
                        Ok(()) => self.project = Some(p),
                        Err(e) => self.status = e,
                    }
                }
                ui.close();
            }
        });
        if let Some(p) = &self.project {
            let mut n = self.project_index;
            ui.label(&p.name);
            egui::ComboBox::from_id_salt("project_shots")
                .selected_text(&p.shots[n].name)
                .show_ui(ui, |ui| {
                    for (i, entry) in p.shots.iter().enumerate() {
                        ui.selectable_value(&mut n, i, &entry.name);
                    }
                });
            if n != self.project_index
                && let Err(e) = self.activate(p.clone(), n)
            {
                self.status = e;
            }
        }
    }
}
