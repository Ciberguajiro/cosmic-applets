// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

use cosmic_config::{
    self, Config, ConfigGet, ConfigSet, CosmicConfigEntry, cosmic_config_derive::CosmicConfigEntry,
};
use serde::{Deserialize, Serialize};
use std::fmt::Debug;
pub const APP_ID: &str = "com.system76.CosmicAppList";

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq, Eq)]
pub enum ToplevelFilter {
    #[default]
    ActiveWorkspace,
    ConfiguredOutput,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq, Eq)]
pub struct AppGroup {
    #[serde(default)]
    pub id: u32,
    #[serde(default)]
    pub apps: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq, CosmicConfigEntry)]
#[version = 1]
pub struct AppListConfig {
    pub filter_top_levels: Option<ToplevelFilter>,
    pub favorites: Vec<String>,
    #[serde(default)]
    pub enable_drag_source: bool,
    #[serde(default)]
    pub groups: Vec<AppGroup>,
}

impl Default for AppListConfig {
    fn default() -> Self {
        Self {
            filter_top_levels: None,
            favorites: Vec::new(),
            enable_drag_source: true,
            groups: Vec::new(),
        }
    }
}

impl AppListConfig {
    pub fn add_pinned(&mut self, id: String, config: &Config) {
        let mut favorites = self.saved_favorites(config);
        if !favorites.contains(&id) {
            favorites.push(id);
            let _ = config.set("favorites", &favorites);
        }
        self.favorites = favorites;
    }

    pub fn remove_pinned(&mut self, id: &str, config: &Config) {
        let mut favorites = self.saved_favorites(config);
        if let Some(pos) = favorites.iter().position(|e| e == id) {
            favorites.remove(pos);
            let _ = config.set("favorites", &favorites);
        }
        self.favorites = favorites;
    }

    pub fn update_pinned(&mut self, favorites: Vec<String>, config: &Config) {
        let _ = config.set("favorites", &favorites);
        self.favorites = favorites;
    }

    fn saved_favorites(&self, config: &Config) -> Vec<String> {
        config
            .get("favorites")
            .unwrap_or_else(|_| self.favorites.clone())
    }

    pub fn group_for_app(&self, app: &str) -> Option<&AppGroup> {
        self.groups
            .iter()
            .find(|group| group.apps.iter().any(|candidate| candidate == app))
    }

    pub fn group_by_id(&self, id: u32) -> Option<&AppGroup> {
        self.groups.iter().find(|group| group.id == id)
    }

    /// Adds `source` to the group containing `target`, or creates a new group.
    pub fn add_to_group(&mut self, source: &str, target: &str, config: &Config) -> Option<u32> {
        let result = self.merge_group_entries(source, target);
        if result.is_some() {
            let _ = self.write_entry(config);
        }
        result
    }

    pub fn merge_group_entries(&mut self, source: &str, target: &str) -> Option<u32> {
        if source.is_empty() || target.is_empty() || source == target {
            return self.group_for_app(target).map(|group| group.id);
        }

        let source_group = self
            .groups
            .iter()
            .position(|group| group.apps.iter().any(|app| app == source));
        let target_group = self
            .groups
            .iter()
            .position(|group| group.apps.iter().any(|app| app == target));

        match (source_group, target_group) {
            (Some(source), Some(target)) if source == target => Some(self.groups[source].id),
            (Some(source), Some(target)) => {
                let id = self.groups[target].id;
                let source_apps = self.groups[source].apps.clone();
                for app in source_apps {
                    if !self.groups[target].apps.contains(&app) {
                        self.groups[target].apps.push(app);
                    }
                }
                self.groups.remove(source);
                Some(id)
            }
            (Some(source), None) => {
                self.groups[source].apps.push(target.to_owned());
                Some(self.groups[source].id)
            }
            (None, Some(target)) => {
                self.groups[target].apps.push(source.to_owned());
                Some(self.groups[target].id)
            }
            (None, None) => {
                let id = self.groups.iter().map(|group| group.id).max().unwrap_or(0) + 1;
                self.groups.push(AppGroup {
                    id,
                    apps: vec![target.to_owned(), source.to_owned()],
                });
                Some(id)
            }
        }
    }

    /// Removes an app from a group. Returns whether the group still exists.
    pub fn remove_from_group(&mut self, group_id: u32, app: &str, config: &Config) -> bool {
        let remains = self.remove_group_member(group_id, app);
        let _ = self.write_entry(config);
        remains
    }

    pub fn remove_group_member(&mut self, group_id: u32, app: &str) -> bool {
        let Some(index) = self.groups.iter().position(|group| group.id == group_id) else {
            return false;
        };
        self.groups[index].apps.retain(|candidate| candidate != app);
        if self.groups[index].apps.len() < 2 {
            self.groups.remove(index);
            false
        } else {
            true
        }
    }

    pub fn ungroup(&mut self, group_id: u32, config: &Config) -> bool {
        let removed = self.remove_group(group_id);
        if removed {
            let _ = self.write_entry(config);
        }
        removed
    }

    pub fn remove_group(&mut self, group_id: u32) -> bool {
        let len = self.groups.len();
        self.groups.retain(|group| group.id != group_id);
        len != self.groups.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merging_two_apps_creates_group() {
        let mut config = AppListConfig::default();
        let id = config.merge_group_entries("a", "b").unwrap();
        assert_eq!(config.group_by_id(id).unwrap().apps, ["b", "a"]);
    }

    #[test]
    fn merging_groups_keeps_target_id() {
        let mut config = AppListConfig::default();
        config.merge_group_entries("a", "b");
        let second = config.merge_group_entries("c", "d").unwrap();
        let first = config.group_by_id(1).unwrap().id;
        assert_eq!(config.merge_group_entries("c", "b"), Some(first));
        assert!(config.group_by_id(second).is_none());
        assert_eq!(config.group_by_id(first).unwrap().apps.len(), 4);
    }

    #[test]
    fn removing_member_dissolves_small_group() {
        let mut config = AppListConfig::default();
        let id = config.merge_group_entries("a", "b").unwrap();
        config.merge_group_entries("c", "b");
        assert!(config.remove_group_member(id, "a"));
        assert!(!config.remove_group_member(id, "b"));
        assert!(config.group_by_id(id).is_none());
    }
}
