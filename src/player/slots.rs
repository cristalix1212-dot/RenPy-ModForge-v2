use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::SaveSlot;

use super::{AudioEngine, Player, SceneState};

impl Player {
    pub fn save_slot(&mut self, slot: usize) -> Result<(), String> {
        if !(1..=6).contains(&slot) {
            return Err("Номер слота должен быть от 1 до 6".to_owned());
        }
        let directory = saves_dir().ok_or_else(|| "Не найдена папка приложения".to_owned())?;
        fs::create_dir_all(&directory)
            .map_err(|err| format!("Не удалось создать папку сохранений: {err}"))?;
        let path = slot_path(slot).ok_or_else(|| "Не найдена папка приложения".to_owned())?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        let data = SaveSlot {
            step_index: self.pc,
            variables: self.variables.clone(),
            timestamp,
        };
        let json = serde_json::to_string_pretty(&data)
            .map_err(|err| format!("Не удалось сериализовать сохранение: {err}"))?;
        fs::write(&path, json)
            .map_err(|err| format!("Не удалось записать слот {slot}: {err}"))?;
        self.status = Some(format!("Слот {slot} сохранён"));
        Ok(())
    }

    pub fn load_slot(&mut self, slot: usize, audio: &mut AudioEngine) -> Result<(), String> {
        if !(1..=6).contains(&slot) {
            return Err("Номер слота должен быть от 1 до 6".to_owned());
        }
        let path = slot_path(slot).ok_or_else(|| "Не найдена папка приложения".to_owned())?;
        let raw = fs::read_to_string(&path)
            .map_err(|err| format!("Не удалось прочитать слот {slot}: {err}"))?;
        let data: SaveSlot = serde_json::from_str(&raw)
            .map_err(|err| format!("Слот {slot} повреждён: {err}"))?;

        self.variables = data.variables;
        self.pc = data.step_index;
        self.scene = SceneState::default();
        self.history.clear();
        self.choices = None;
        self.finished = false;
        self.effect = None;
        self.replay_scene(self.pc);
        self.execute_until_visible(audio);
        self.sync_music(audio);
        self.status = Some(format!("Слот {slot} загружен"));
        Ok(())
    }
}

pub(super) fn saves_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|parent| parent.join("saves")))
}

pub(super) fn slot_path(slot: usize) -> Option<PathBuf> {
    saves_dir().map(|directory| directory.join(format!("slot_{slot}.json")))
}