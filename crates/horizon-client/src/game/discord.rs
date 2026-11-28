//! What the player is doing, for Discord Rich Presence (`horizon_client::discord_presence`).
use super::*;
use horizon_client::discord_presence::{
    self as presence, Dimension, Play, PresenceDetails, ReplayView, Status,
};

impl Game<'_> {
    /// Each frame: only a change reaches the presence thread.
    pub(super) fn update_discord_presence(&self) {
        // One Discord status per computer: P1's, not a splitscreen player's.
        if self.options.split_guest {
            return;
        }
        let (status, details) = self.discord_status_and_details();
        presence::set_detailed(status, details);
    }

    fn discord_status_and_details(&self) -> (Status, PresenceDetails) {
        if !self.settings.extras.discord_presence {
            return (Status::Off, PresenceDetails::default());
        }
        let shaders_active = !self.settings.horizon.shader_pack.is_empty();
        let shader_name = shaders_active.then(|| {
            let raw = self.settings.horizon.shader_pack.as_str();
            let base = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
            base.strip_suffix(".zip")
                .or_else(|| base.strip_suffix(".ZIP"))
                .unwrap_or(base)
                .trim()
                .to_owned()
        }).filter(|s| !s.is_empty());
        let screen_recording = horizon_client::recorder::status().phase.active();
        let music_now_playing = horizon_client::internet_music::now_playing_for_discord();
        if let Some(replay) = &self.replay {
            let view = match replay.camera_mode {
                horizon_client::replay::CameraMode::FreeCam => ReplayView::FreeCam,
                horizon_client::replay::CameraMode::Spectate(_) => ReplayView::Spectating,
                horizon_client::replay::CameraMode::PathPreview => ReplayView::PathPreview,
                horizon_client::replay::CameraMode::RenderPath => ReplayView::Rendering,
            };
            return (
                Status::Replay {
                    view,
                    paused: !replay.playing,
                },
                PresenceDetails {
                    replay_name: Some(replay.meta.server_name.clone()),
                    shaders_active,
                    shader_name,
                    screen_recording,
                    music_now_playing,
                    ..Default::default()
                },
            );
        }
        if self.title.is_some() {
            return (
                Status::Menus,
                PresenceDetails {
                    music_now_playing,
                    ..Default::default()
                },
            );
        }
        let play = if let Some(host) = &self.lan {
            Play::Hosting {
                players: 1 + host.hub.guests.len(),
            }
        } else if let Some(server) = &self.integrated {
            match (server.published(), &self.remote) {
                (Some(_), Some(remote)) => Play::Hosting {
                    players: remote.player_count(),
                },
                _ => Play::Singleplayer,
            }
        } else if let Some(remote) = &self.remote {
            Play::Multiplayer {
                players: remote.player_count(),
            }
        } else {
            Play::Singleplayer
        };
        let is_multiplayer = matches!(play, Play::Multiplayer { .. });
        let (server_name, server_address, server_brand, ping_ms) = if is_multiplayer {
            let remote = self.remote.as_ref();
            let addr = remote
                .map(|r| horizon_client::net::shown_address(&r.session.address))
                .or_else(|| self.server_address().map(horizon_client::net::shown_address))
                .filter(|s| !s.is_empty() && s != "local" && s != "replay");
            let name = remote.and_then(|r| r.server_display_name.clone());
            let brand = remote
                .map(|r| r.brand.trim())
                .filter(|b| !b.is_empty() && *b != "unknown" && *b != "replay")
                .map(|b| {
                    let short = b.split(['/', ' ']).next().unwrap_or(b);
                    let mut chars = short.chars();
                    match chars.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                        None => String::new(),
                    }
                })
                .filter(|b| !b.is_empty());
            // Bucket ping to 10ms steps so Discord rate limits aren't hit by 1ms jitter.
            let ping = self
                .debug_charts
                .ping
                .latest()
                .filter(|&ms| ms > 0.0)
                .map(|ms| (((ms + 5.0) / 10.0).floor() as u64).max(1) * 10);
            (name, addr, brand, ping)
        } else {
            (None, None, None, None)
        };
        let world_name = (!is_multiplayer && !self.level.name.is_empty())
            .then(|| self.level.name.clone());
        let biome = self
            .player
            .as_ref()
            .and_then(|p| self.biome_name_at(p.pos))
            .map(|raw| {
                let name = raw.strip_prefix("minecraft:").unwrap_or(&raw);
                name.split('_')
                    .filter(|part| !part.is_empty())
                    .map(|part| {
                        let mut chars = part.chars();
                        match chars.next() {
                            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                            None => String::new(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|b| !b.is_empty());
        let day = Some((self.world.day_time.max(0) / 24_000) as u64 + 1);
        let hearts = self
            .player
            .as_ref()
            .filter(|p| !p.health.dead_or_dying())
            .map(|p| ((p.health.health() / 2.0).ceil().clamp(0.0, 20.0)) as u8);
        let recording_replay = horizon_client::replay::global_recorder().status().active;
        (
            Status::World {
                play,
                dimension: match self.dim {
                    Dim::Overworld => Dimension::Overworld,
                    Dim::Nether => Dimension::Nether,
                    Dim::End => Dimension::End,
                },
                mode: self.mode,
            },
            PresenceDetails {
                world_name,
                server_name,
                server_address,
                server_brand,
                biome,
                ping_ms,
                day,
                hearts,
                shaders_active,
                shader_name,
                recording_replay,
                screen_recording,
                music_now_playing,
                ..Default::default()
            },
        )
    }
}
