//! Permission points. Roles are sets of these, and every API checks one of them,
//! never a role name.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub struct PermInfo {
    pub perm: Perm,
    pub id: &'static str,
    pub label: &'static str,
}

/// Types that name a permission, so a handler can ask for it in its signature:
/// `Can<need::QueueManage>`.
pub trait PermMarker {
    const PERM: Perm;
}

// Define each permission once so its serialized id, metadata and handler marker stay in sync.
macro_rules! permissions {
    ($($(#[$doc:meta])* $name:ident, $id:literal, $label:literal;)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, ToSchema)]
        pub enum Perm {
            $(
                $(#[$doc])*
                #[serde(rename = $id)]
                $name,
            )*
        }

        impl Perm {
            pub const fn info(self) -> &'static PermInfo {
                match self {
                    $(Self::$name => &PermInfo { perm: Self::$name, id: $id, label: $label },)*
                }
            }
        }

        pub const ALL: &[PermInfo] = &[$(PermInfo { perm: Perm::$name, id: $id, label: $label },)*];

        pub mod need {
            use super::{Perm, PermMarker};
            $(
                pub struct $name;
                impl PermMarker for $name {
                    const PERM: Perm = Perm::$name;
                }
            )*
        }
    };
}

permissions! {
    /// Play, pause, skip, seek, volume; send player reports.
    PlayerControl, "player.control", "控制播放（播放、暫停、跳過、調整進度、音量）";
    /// See the queue, the player state and the live updates.
    QueueView, "queue.view", "看佇列和播放狀態";
    /// Request songs from the web page (queue rules apply).
    QueueRequest, "queue.request", "從網頁點歌";
    /// Reorder, play next, interrupt, remove, clear; add songs without the limits.
    QueueManage, "queue.manage", "管理佇列（排序、插播、刪除）";
    /// The song library and the default playlist, import and export.
    LibraryManage, "library.manage", "管理歌曲庫和預設播放清單";
    /// Block and unblock chatters and songs.
    BlocklistManage, "blocklist.manage", "管理黑名單";
    /// Request history, statistics and the activity log.
    HistoryView, "history.view", "看點歌歷史和動態";
    /// Chat commands and chat connections (Twitch, YouTube, bot key).
    CommandsManage, "commands.manage", "管理聊天指令和聊天室連線";
    /// Read the settings, OBS links and system information.
    SettingsView, "settings.view", "看設定";
    /// Change queue rules, playback, viewer page, OBS key, yt-dlp.
    SettingsManage, "settings.manage", "改設定";
    /// Users, roles, registration and the audit log.
    UsersManage, "users.manage", "管理使用者、角色和註冊";
}

impl Perm {
    pub fn id(self) -> &'static str {
        self.info().id
    }

    pub fn parse(id: &str) -> Option<Perm> {
        ALL.iter().find(|i| i.id == id).map(|i| i.perm)
    }

    pub fn all() -> Vec<Perm> {
        ALL.iter().map(|i| i.perm).collect()
    }
}

/// Permission ids from a stored JSON array; unknown ids are dropped.
pub fn parse_list(json: &str) -> Vec<Perm> {
    let ids: Vec<String> = serde_json::from_str(json).unwrap_or_default();
    let mut perms: Vec<Perm> = ids.iter().filter_map(|i| Perm::parse(i)).collect();
    perms.sort();
    perms.dedup();
    perms
}

pub fn to_json(perms: &[Perm]) -> String {
    serde_json::to_string(&perms.iter().map(|p| p.id()).collect::<Vec<_>>())
        .unwrap_or_else(|_| "[]".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_match_serde_names() {
        for info in ALL {
            assert_eq!(serde_json::to_value(info.perm).unwrap(), info.id);
            assert_eq!(Perm::parse(info.id), Some(info.perm));
            assert_eq!(info.perm.id(), info.id);
        }
        assert_eq!(ALL.len(), Perm::all().len());
    }

    #[test]
    fn stored_lists_ignore_unknown_ids() {
        assert_eq!(
            parse_list(r#"["queue.view","nope","player.control","queue.view"]"#),
            vec![Perm::PlayerControl, Perm::QueueView]
        );
        assert_eq!(parse_list("garbage"), Vec::<Perm>::new());
        assert_eq!(to_json(&[Perm::QueueView]), r#"["queue.view"]"#);
    }

    #[test]
    fn builtin_role_permissions_in_the_migration_are_known() {
        let sql = include_str!("../migrations/0002_roles_tokens.sql");
        for line in sql
            .lines()
            .filter(|l| l.contains("('moderator'") || l.contains("('viewer'"))
        {
            let start = line.find("'[").unwrap() + 1;
            let end = line.find("]'").unwrap() + 1;
            let json = &line[start..end];
            let ids: Vec<String> = serde_json::from_str(json).unwrap();
            assert_eq!(parse_list(json).len(), ids.len(), "unknown id in {json}");
        }
    }
}
