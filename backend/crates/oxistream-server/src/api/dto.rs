//! API representations of YouTube data. Every image URL passes through the `img` mapper.

use std::collections::HashSet;

use rustypipe::model::paginator::Paginator;
use rustypipe::model::richtext::ToPlaintext;
use rustypipe::model::{self as rp, UrlTarget};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;

use crate::proxy::subtitle_ids;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Thumbnail {
    pub url: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ChannelRef {
    pub id: String,
    pub name: String,
    pub avatar: Vec<Thumbnail>,
    pub subscriber_count: Option<u64>,
    pub verified: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct VideoDetails {
    pub id: String,
    pub title: String,
    /// Plain text; links are written out as URLs.
    pub description: String,
    pub channel: ChannelRef,
    /// Absent for livestreams, see `viewers`.
    pub view_count: Option<u64>,
    /// Current viewers of a livestream.
    pub viewers: Option<u64>,
    pub like_count: Option<u32>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub published_at: Option<OffsetDateTime>,
    /// Localized, human-readable publish date as shown by YouTube.
    pub published_text: Option<String>,
    /// Missing when the player data could not be fetched.
    pub duration_seconds: Option<u32>,
    pub thumbnails: Vec<Thumbnail>,
    pub is_live: bool,
    pub keywords: Vec<String>,
    /// Empty when the player data could not be fetched.
    pub subtitles: Vec<Subtitle>,
    /// `WebVTT` thumbnails track for seek previews; absent without storyboard.
    pub storyboard_url: Option<String>,
    /// Empty when the player data could not be fetched or the video has a single track.
    pub audio_tracks: Vec<AudioTrack>,
    /// YouTube's "How this was made" labels, e.g. altered or synthetic content.
    pub content_disclosures: Vec<ContentDisclosure>,
    /// Sorted by start; empty when the video has none.
    pub chapters: Vec<Chapter>,
    pub related: Vec<VideoSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Chapter {
    pub title: String,
    pub start_seconds: u32,
    pub thumbnails: Vec<Thumbnail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct AudioTrack {
    /// YouTube's track ID, e.g. `en.4`.
    pub id: String,
    /// Language code, e.g. `en-US`.
    pub lang: Option<String>,
    /// Human-readable language name.
    pub label: String,
    pub kind: AudioTrackKind,
    /// The track YouTube plays by default.
    pub is_default: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum AudioTrackKind {
    Original,
    Dubbed,
    /// Dubbed with YouTube's AI auto-dubbing.
    AutoDubbed,
    Descriptive,
    Unknown,
}

impl From<Option<rp::AudioTrackType>> for AudioTrackKind {
    fn from(kind: Option<rp::AudioTrackType>) -> Self {
        match kind {
            Some(rp::AudioTrackType::Original) => Self::Original,
            Some(rp::AudioTrackType::Dubbed) => Self::Dubbed,
            Some(rp::AudioTrackType::DubbedAuto) => Self::AutoDubbed,
            Some(rp::AudioTrackType::Descriptive) => Self::Descriptive,
            _ => Self::Unknown,
        }
    }
}

impl AudioTrack {
    /// One entry per track, in the order of the player's streams.
    pub fn from_player(player: &rp::VideoPlayer) -> Vec<Self> {
        let mut seen = HashSet::new();
        player
            .audio_streams
            .iter()
            .filter_map(|s| s.track.as_ref())
            .filter(|t| seen.insert(t.id.as_str()))
            .map(|t| Self {
                id: t.id.clone(),
                lang: t.lang.clone(),
                label: t.lang_name.clone(),
                kind: t.track_type.into(),
                is_default: t.is_default,
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ContentDisclosure {
    pub kind: ContentDisclosureKind,
    /// Localized short label, e.g. "Made with AI".
    pub title: Option<String>,
    /// Localized explanation, e.g. "Sounds or visuals were altered or fully generated."
    pub text: String,
    /// Source of the label, e.g. "Info from Google LLC".
    pub attribution: Option<String>,
    /// YouTube help page about the label.
    pub help_url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContentDisclosureKind {
    AlteredOrSynthetic,
    AutoDubbed,
    Other,
}

impl ContentDisclosure {
    pub fn from_rp(disclosures: Vec<rp::ContentDisclosure>) -> Vec<Self> {
        disclosures
            .into_iter()
            .map(|d| Self {
                kind: match d.kind {
                    rp::ContentDisclosureKind::AlteredOrSynthetic => {
                        ContentDisclosureKind::AlteredOrSynthetic
                    }
                    rp::ContentDisclosureKind::AutoDubbed => ContentDisclosureKind::AutoDubbed,
                    _ => ContentDisclosureKind::Other,
                },
                title: d.title,
                text: d.text,
                attribution: d.attribution,
                help_url: d.url,
            })
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Subtitle {
    /// Unique per video: the language code, prefixed with `a.` if auto-generated, suffixed with
    /// `.2`, `.3`… for further tracks of the same language and kind.
    pub id: String,
    /// Language code, e.g. `en` or `pt-BR`.
    pub lang: String,
    /// Human-readable language name.
    pub label: String,
    pub auto_generated: bool,
    /// `WebVTT` file via the proxy.
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct VideoSummary {
    pub id: String,
    pub title: String,
    pub duration_seconds: Option<u32>,
    pub thumbnails: Vec<Thumbnail>,
    pub channel: Option<ChannelRef>,
    #[serde(with = "time::serde::rfc3339::option")]
    pub published_at: Option<OffsetDateTime>,
    pub published_text: Option<String>,
    /// Absent for livestreams, see `viewers`.
    pub view_count: Option<u64>,
    /// Current viewers of a livestream.
    pub viewers: Option<u64>,
    pub is_live: bool,
    pub is_short: bool,
    pub is_upcoming: bool,
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ChannelSummary {
    pub id: String,
    pub name: String,
    pub handle: Option<String>,
    pub avatar: Vec<Thumbnail>,
    pub subscriber_count: Option<u64>,
    pub verified: bool,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct PlaylistSummary {
    pub id: String,
    pub title: String,
    pub thumbnails: Vec<Thumbnail>,
    pub channel: Option<ChannelRef>,
    pub video_count: Option<u64>,
    /// YouTube presents the playlist as a course.
    pub is_course: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SearchItem {
    Video(VideoSummary),
    Channel(ChannelSummary),
    Playlist(PlaylistSummary),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct SearchPage {
    pub items: Vec<SearchItem>,
    /// Pass to `continuation` to fetch the next page; absent on the last page.
    pub continuation: Option<String>,
    /// Set when YouTube searched for a corrected query instead.
    pub corrected_query: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct VideoPage {
    pub items: Vec<VideoSummary>,
    pub continuation: Option<String>,
}

/// YouTube has no general trending list anymore, only these destination pages.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum TrendingCategory {
    /// Trending podcast episodes, the broadest mix of topics.
    #[default]
    Podcasts,
    Gaming,
    /// Top news stories.
    News,
    Music,
    Sports,
    Learning,
    /// Fashion and beauty.
    Fashion,
    /// Current, recent and upcoming livestreams.
    Live,
}

impl From<TrendingCategory> for rustypipe::param::TrendingCategory {
    fn from(category: TrendingCategory) -> Self {
        match category {
            TrendingCategory::Podcasts => Self::Podcasts,
            TrendingCategory::Gaming => Self::Gaming,
            TrendingCategory::News => Self::News,
            TrendingCategory::Music => Self::Music,
            TrendingCategory::Sports => Self::Sports,
            TrendingCategory::Learning => Self::Learning,
            TrendingCategory::Fashion => Self::Fashion,
            TrendingCategory::Live => Self::Live,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct TrendingVideos {
    /// ISO 3166-1 alpha-2 country code, from `OXISTREAM_TRENDING_REGION`.
    pub region: String,
    pub category: TrendingCategory,
    pub items: Vec<VideoSummary>,
}

impl TrendingVideos {
    pub fn from_rp(
        region: rustypipe::param::Country,
        category: TrendingCategory,
        videos: &[rp::VideoItem],
        img: &impl Fn(&str) -> String,
    ) -> Self {
        Self {
            region: serde_json::to_value(region)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default(),
            category,
            items: videos
                .iter()
                .cloned()
                .map(|v| VideoSummary::from_rp(v, img))
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, ToSchema)]
pub struct PlaylistPage {
    pub items: Vec<PlaylistSummary>,
    pub continuation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct ChannelDetails {
    pub id: String,
    pub name: String,
    pub handle: Option<String>,
    pub description: String,
    pub subscriber_count: Option<u64>,
    pub video_count: Option<u64>,
    pub avatar: Vec<Thumbnail>,
    pub banner: Vec<Thumbnail>,
    pub verified: bool,
    pub tags: Vec<String>,
    /// The channel has a Shorts tab.
    pub has_shorts: bool,
    /// The channel has a Live tab.
    pub has_live: bool,
    pub videos: VideoPage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct YouTubePlaylist {
    pub id: String,
    pub title: String,
    /// Plain text; empty without description.
    pub description: String,
    /// Absent for auto-generated lists like albums.
    pub channel: Option<ChannelRef>,
    /// As reported by YouTube; hidden unavailable videos make the list shorter.
    pub video_count: u64,
    pub thumbnails: Vec<Thumbnail>,
    /// Date of the last change, `YYYY-MM-DD`.
    #[schema(format = Date)]
    pub last_update: Option<String>,
    /// Localized text as shown by YouTube, e.g. `Last updated on Feb 16, 2026`.
    pub last_update_text: Option<String>,
    /// YouTube presents the playlist as a course.
    pub is_course: bool,
    /// First page; more via `/youtube/playlists/{id}/videos`.
    pub videos: VideoPage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ResolvedKind {
    Video,
    Channel,
    Playlist,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
pub struct Resolved {
    pub kind: ResolvedKind,
    pub id: String,
    /// Start offset in seconds for video links with a timestamp.
    pub start_seconds: Option<u32>,
}

impl Resolved {
    /// `None` for targets Oxistream does not serve, like YouTube Music albums.
    pub fn from_target(target: UrlTarget) -> Option<Self> {
        let (kind, id, start_seconds) = match target {
            UrlTarget::Video { id, start_time } => {
                (ResolvedKind::Video, id, Some(start_time).filter(|t| *t > 0))
            }
            UrlTarget::Channel { id } => (ResolvedKind::Channel, id, None),
            UrlTarget::Playlist { id } => (ResolvedKind::Playlist, id, None),
            UrlTarget::Album { .. } => return None,
        };
        Some(Self {
            kind,
            id,
            start_seconds,
        })
    }
}

pub fn thumbnails(src: &[rp::Thumbnail], img: &impl Fn(&str) -> String) -> Vec<Thumbnail> {
    src.iter()
        .map(|t| Thumbnail {
            url: img(&t.url),
            width: t.width,
            height: t.height,
        })
        .collect()
}

/// Thumbnails derivable from the video ID alone, for when no player data is available.
pub fn default_thumbnails(video_id: &str, img: &impl Fn(&str) -> String) -> Vec<Thumbnail> {
    [("mqdefault", 320, 180), ("hqdefault", 480, 360)]
        .into_iter()
        .map(|(name, width, height)| Thumbnail {
            url: img(&format!("https://i.ytimg.com/vi/{video_id}/{name}.jpg")),
            width,
            height,
        })
        .collect()
}

impl ChannelRef {
    pub fn from_rp(tag: rp::ChannelTag, img: &impl Fn(&str) -> String) -> Self {
        Self {
            avatar: thumbnails(&tag.avatar, img),
            verified: tag.verification.verified(),
            subscriber_count: tag.subscriber_count,
            id: tag.id,
            name: tag.name,
        }
    }
}

impl VideoDetails {
    /// `subtitle_url` maps a [`Subtitle::id`] to its URL.
    pub fn from_rp(
        details: rp::VideoDetails,
        player: Option<&rp::VideoPlayer>,
        img: &impl Fn(&str) -> String,
        subtitle_url: &impl Fn(&str) -> String,
    ) -> Self {
        let thumbnails = match player {
            Some(player) if !player.details.thumbnail.is_empty() => {
                thumbnails(&player.details.thumbnail, img)
            }
            _ => default_thumbnails(&details.id, img),
        };
        Self {
            description: details.description.to_plaintext(),
            channel: ChannelRef::from_rp(details.channel, img),
            view_count: (!details.is_live).then_some(details.view_count),
            viewers: details.is_live.then_some(details.view_count),
            like_count: details.like_count,
            published_at: details.publish_date,
            published_text: details.publish_date_txt,
            duration_seconds: player.map(|p| p.details.duration),
            thumbnails,
            is_live: details.is_live,
            keywords: player
                .map(|p| p.details.keywords.clone())
                .unwrap_or_default(),
            subtitles: player
                .map(|p| {
                    p.subtitles
                        .iter()
                        .zip(subtitle_ids(&p.subtitles))
                        .map(|(s, id)| Subtitle::from_rp(s, id, subtitle_url))
                        .collect()
                })
                .unwrap_or_default(),
            storyboard_url: None,
            audio_tracks: player.map(AudioTrack::from_player).unwrap_or_default(),
            content_disclosures: ContentDisclosure::from_rp(details.content_disclosures),
            chapters: chapters(details.chapters, img),
            related: details
                .recommended
                .items
                .into_iter()
                .map(|v| VideoSummary::from_rp(v, img))
                .collect(),
            id: details.id,
            title: details.name,
        }
    }

    /// For videos whose watch page YouTube serves without metadata (e.g. ad uploads):
    /// no related videos, chapters, likes or publish date.
    pub fn from_player(
        player: &rp::VideoPlayer,
        img: &impl Fn(&str) -> String,
        subtitle_url: &impl Fn(&str) -> String,
    ) -> Self {
        let p = &player.details;
        let thumbnails = if p.thumbnail.is_empty() {
            default_thumbnails(&p.id, img)
        } else {
            thumbnails(&p.thumbnail, img)
        };
        Self {
            id: p.id.clone(),
            title: p.name.clone().unwrap_or_default(),
            description: p.description.clone().unwrap_or_default(),
            channel: ChannelRef {
                id: p.channel_id.clone(),
                name: p.channel_name.clone().unwrap_or_default(),
                avatar: Vec::new(),
                subscriber_count: None,
                verified: false,
            },
            view_count: p.view_count.filter(|_| !p.is_live),
            viewers: p.view_count.filter(|_| p.is_live),
            like_count: None,
            published_at: None,
            published_text: None,
            duration_seconds: Some(p.duration),
            thumbnails,
            is_live: p.is_live,
            keywords: p.keywords.clone(),
            subtitles: player
                .subtitles
                .iter()
                .zip(subtitle_ids(&player.subtitles))
                .map(|(s, id)| Subtitle::from_rp(s, id, subtitle_url))
                .collect(),
            storyboard_url: None,
            audio_tracks: AudioTrack::from_player(player),
            content_disclosures: Vec::new(),
            chapters: Vec::new(),
            related: Vec::new(),
        }
    }
}

fn chapters(src: Vec<rp::Chapter>, img: &impl Fn(&str) -> String) -> Vec<Chapter> {
    let mut chapters: Vec<Chapter> = src
        .into_iter()
        .map(|c| Chapter {
            thumbnails: thumbnails(&c.thumbnail, img),
            title: c.name,
            start_seconds: c.position,
        })
        .collect();
    chapters.sort_by_key(|c| c.start_seconds);
    chapters.dedup_by_key(|c| c.start_seconds);
    chapters
}

impl Subtitle {
    pub fn from_rp(subtitle: &rp::Subtitle, id: String, url: &impl Fn(&str) -> String) -> Self {
        Self {
            url: url(&id),
            id,
            lang: subtitle.lang.clone(),
            label: subtitle.lang_name.clone(),
            auto_generated: subtitle.auto_generated,
        }
    }
}

impl VideoSummary {
    pub fn from_rp(video: rp::VideoItem, img: &impl Fn(&str) -> String) -> Self {
        Self {
            thumbnails: thumbnails(&video.thumbnail, img),
            channel: video.channel.map(|c| ChannelRef::from_rp(c, img)),
            duration_seconds: video.duration,
            published_at: video.publish_date,
            published_text: video.publish_date_txt,
            view_count: video.view_count.filter(|_| !video.is_live),
            viewers: video.view_count.filter(|_| video.is_live),
            is_live: video.is_live,
            is_short: video.is_short,
            is_upcoming: video.is_upcoming,
            description: video.short_description,
            id: video.id,
            title: video.name,
        }
    }
}

impl SearchItem {
    pub fn from_rp(item: rp::YouTubeItem, img: &impl Fn(&str) -> String) -> Self {
        match item {
            rp::YouTubeItem::Video(video) => Self::Video(VideoSummary::from_rp(video, img)),
            rp::YouTubeItem::Channel(channel) => Self::Channel(ChannelSummary {
                avatar: thumbnails(&channel.avatar, img),
                verified: channel.verification.verified(),
                subscriber_count: channel.subscriber_count,
                description: channel.short_description,
                handle: channel.handle,
                id: channel.id,
                name: channel.name,
            }),
            rp::YouTubeItem::Playlist(playlist) => {
                Self::Playlist(PlaylistSummary::from_rp(playlist, img))
            }
        }
    }
}

impl PlaylistSummary {
    pub fn from_rp(playlist: rp::PlaylistItem, img: &impl Fn(&str) -> String) -> Self {
        Self {
            thumbnails: thumbnails(&playlist.thumbnail, img),
            channel: playlist.channel.map(|c| ChannelRef::from_rp(c, img)),
            video_count: playlist.video_count,
            is_course: playlist.is_course,
            id: playlist.id,
            title: playlist.name,
        }
    }
}

impl PlaylistPage {
    pub fn from_rp(page: Paginator<rp::PlaylistItem>, img: &impl Fn(&str) -> String) -> Self {
        Self {
            items: page
                .items
                .into_iter()
                .map(|p| PlaylistSummary::from_rp(p, img))
                .collect(),
            continuation: page.ctoken,
        }
    }
}

impl SearchPage {
    pub fn from_rp(
        page: Paginator<rp::YouTubeItem>,
        corrected_query: Option<String>,
        img: &impl Fn(&str) -> String,
    ) -> Self {
        Self {
            items: page
                .items
                .into_iter()
                .map(|item| SearchItem::from_rp(item, img))
                .collect(),
            continuation: page.ctoken,
            corrected_query,
        }
    }
}

impl VideoPage {
    pub fn from_rp(page: Paginator<rp::VideoItem>, img: &impl Fn(&str) -> String) -> Self {
        Self {
            items: page
                .items
                .into_iter()
                .map(|v| VideoSummary::from_rp(v, img))
                .collect(),
            continuation: page.ctoken,
        }
    }
}

impl ChannelDetails {
    pub fn from_rp(
        channel: rp::Channel<Paginator<rp::VideoItem>>,
        img: &impl Fn(&str) -> String,
    ) -> Self {
        Self {
            avatar: thumbnails(&channel.avatar, img),
            banner: thumbnails(&channel.banner, img),
            verified: channel.verification.verified(),
            subscriber_count: channel.subscriber_count,
            video_count: channel.video_count,
            videos: VideoPage::from_rp(channel.content, img),
            description: channel.description,
            handle: channel.handle,
            tags: channel.tags,
            has_shorts: channel.has_shorts,
            has_live: channel.has_live,
            id: channel.id,
            name: channel.name,
        }
    }
}

impl YouTubePlaylist {
    pub fn from_rp(playlist: rp::Playlist, img: &impl Fn(&str) -> String) -> Self {
        Self {
            description: playlist
                .description
                .map(|d| d.to_plaintext())
                .unwrap_or_default(),
            channel: playlist.channel.map(|c| ChannelRef {
                id: c.id,
                name: c.name,
                avatar: Vec::new(),
                subscriber_count: None,
                verified: false,
            }),
            video_count: playlist.video_count,
            thumbnails: thumbnails(&playlist.thumbnail, img),
            last_update: playlist.last_update.map(|d| d.to_string()),
            last_update_text: playlist.last_update_txt,
            is_course: playlist.is_course,
            videos: VideoPage::from_rp(playlist.videos, img),
            id: playlist.id,
            title: playlist.name,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::de::DeserializeOwned;
    use serde_json::{Value, json};
    use time::macros::datetime;

    use super::*;

    fn img(url: &str) -> String {
        format!("proxy:{url}")
    }

    fn sub(id: &str) -> String {
        format!("proxy:subtitle/{id}")
    }

    fn from_json<T: DeserializeOwned>(value: Value) -> T {
        serde_json::from_value(value).unwrap()
    }

    fn paginator(items: &Value, ctoken: Option<&str>, endpoint: &str) -> Value {
        json!({ "count": null, "items": items, "ctoken": ctoken, "endpoint": endpoint })
    }

    fn thumb(url: &str) -> Value {
        json!({ "url": url, "width": 120, "height": 90 })
    }

    fn channel_tag() -> Value {
        json!({
            "id": "UCuAXFkgsw1L7xaCfnd5JJOw",
            "name": "Rick Astley",
            "avatar": [thumb("https://yt3.ggpht.com/a")],
            "verification": "verified",
            "subscriber_count": 4_000_000,
        })
    }

    fn video_item(id: &str) -> Value {
        json!({
            "id": id,
            "name": "Related",
            "duration": 212,
            "thumbnail": [thumb(&format!("https://i.ytimg.com/vi/{id}/default.jpg"))],
            "channel": channel_tag(),
            "publish_date": null,
            "publish_date_txt": "1 year ago",
            "view_count": 10,
            "is_live": false,
            "is_short": false,
            "is_upcoming": false,
            "short_description": null,
        })
    }

    fn video_details() -> rp::VideoDetails {
        from_json(json!({
            "id": "dQw4w9WgXcQ",
            "name": "Never Gonna Give You Up",
            "description": [
                { "Text": { "text": "Listen: " } },
                { "Web": { "text": "link", "url": "https://example.com" } },
            ],
            "channel": channel_tag(),
            "view_count": 1_000,
            "like_count": 50,
            "publish_date": "2009-10-25T06:57:33Z",
            "publish_date_txt": "Oct 25, 2009",
            "is_live": false,
            "is_ccommons": false,
            "chapters": [
                { "name": "Chorus", "position": 43,
                  "thumbnail": [thumb("https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault_43.jpg")] },
                { "name": "Intro", "position": 0, "thumbnail": [] },
            ],
            "content_disclosures": [{
                "kind": "altered_or_synthetic",
                "title": "Made with AI",
                "text": "Sounds or visuals were altered or fully generated.",
                "url": "https://support.google.com/youtube/answer/15447836?hl=en",
                "attribution": null,
            }],
            "recommended": paginator(&json!([video_item("aaaaaaaaaaa")]), Some("next"), "next"),
            "top_comments": paginator(&json!([]), None, "next"),
            "latest_comments": paginator(&json!([]), None, "next"),
            "visitor_data": null,
        }))
    }

    fn audio_stream(itag: u32, track: &str, is_default: bool, kind: &str) -> Value {
        json!({
            "url": format!("https://rr1.googlevideo.com/videoplayback?itag={itag}"),
            "itag": itag, "bitrate": 1000, "average_bitrate": 900, "size": 10_000,
            "index_range": null, "init_range": null, "duration_ms": 212_091,
            "mime": "audio/webm; codecs=\"opus\"", "format": "webm", "codec": "opus",
            "channels": 2, "loudness_db": null, "drm_track_type": null, "drm_systems": [],
            "track": {
                "id": track, "lang": track.split('.').next(), "lang_name": track,
                "is_default": is_default, "track_type": kind,
            },
        })
    }

    fn player() -> rp::VideoPlayer {
        from_json(json!({
            "details": {
                "id": "dQw4w9WgXcQ",
                "name": "Never Gonna Give You Up",
                "description": null,
                "duration": 213,
                "thumbnail": [thumb("https://i.ytimg.com/vi/dQw4w9WgXcQ/hq720.jpg")],
                "channel_id": "UCuAXFkgsw1L7xaCfnd5JJOw",
                "channel_name": "Rick Astley",
                "view_count": 1_000,
                "keywords": ["rick", "astley"],
                "is_live": false,
                "is_live_content": false,
            },
            "video_streams": [],
            "video_only_streams": [],
            "audio_streams": [
                audio_stream(251, "en.4", true, "original"),
                audio_stream(140, "en.4", true, "original"),
                audio_stream(251, "de-DE.10", false, "dubbed-auto"),
            ],
            "subtitles": [
                { "url": "https://www.youtube.com/api/timedtext?lang=de", "lang": "de",
                  "lang_name": "German", "auto_generated": false },
                { "url": "https://www.youtube.com/api/timedtext?lang=en&kind=asr", "lang": "en",
                  "lang_name": "English (auto-generated)", "auto_generated": true },
                { "url": "https://www.youtube.com/api/timedtext?lang=de&name=Lyrics", "lang": "de",
                  "lang_name": "German - Lyrics", "auto_generated": false },
            ],
            "expires_in_seconds": 21_540,
            "valid_until": "2026-01-01T18:00:00Z",
            "hls_manifest_url": null,
            "dash_manifest_url": null,
            "preview_frames": [],
            "drm": null,
            "client_type": "desktop",
            "visitor_data": null,
        }))
    }

    fn collect_urls(value: &Value, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                if let Some(Value::String(url)) = map.get("url") {
                    out.push(url.clone());
                }
                map.values().for_each(|v| collect_urls(v, out));
            }
            Value::Array(items) => items.iter().for_each(|v| collect_urls(v, out)),
            _ => {}
        }
    }

    fn assert_images_mapped(value: &impl Serialize) {
        let mut urls = Vec::new();
        collect_urls(&serde_json::to_value(value).unwrap(), &mut urls);
        assert_ne!(urls.len(), 0);
        for url in urls {
            assert!(url.starts_with("proxy:"), "unmapped image URL {url}");
        }
    }

    #[test]
    fn maps_video_details_with_player() {
        let player = player();
        let dto = VideoDetails::from_rp(video_details(), Some(&player), &img, &sub);

        assert_eq!(dto.title, "Never Gonna Give You Up");
        assert_eq!(dto.description, "Listen: https://example.com");
        assert_eq!(dto.channel.name, "Rick Astley");
        assert!(dto.channel.verified);
        assert_eq!(dto.channel.subscriber_count, Some(4_000_000));
        assert_eq!(dto.like_count, Some(50));
        assert_eq!(dto.published_at, Some(datetime!(2009-10-25 06:57:33 UTC)));
        assert_eq!(dto.duration_seconds, Some(213));
        assert_eq!(dto.keywords, ["rick", "astley"]);
        assert_eq!(
            dto.thumbnails[0].url,
            "proxy:https://i.ytimg.com/vi/dQw4w9WgXcQ/hq720.jpg"
        );
        assert_eq!(dto.related.len(), 1);
        assert_eq!(dto.related[0].duration_seconds, Some(212));
        assert_eq!(
            dto.audio_tracks
                .iter()
                .map(|t| (t.id.as_str(), t.lang.as_deref(), t.kind, t.is_default))
                .collect::<Vec<_>>(),
            [
                ("en.4", Some("en"), AudioTrackKind::Original, true),
                ("de-DE.10", Some("de-DE"), AudioTrackKind::AutoDubbed, false),
            ]
        );
        assert_eq!(
            dto.content_disclosures,
            [ContentDisclosure {
                kind: ContentDisclosureKind::AlteredOrSynthetic,
                title: Some("Made with AI".into()),
                text: "Sounds or visuals were altered or fully generated.".into(),
                attribution: None,
                help_url: Some("https://support.google.com/youtube/answer/15447836?hl=en".into()),
            }]
        );
        assert_eq!(
            dto.subtitles,
            [
                Subtitle {
                    id: "de".into(),
                    lang: "de".into(),
                    label: "German".into(),
                    auto_generated: false,
                    url: "proxy:subtitle/de".into(),
                },
                Subtitle {
                    id: "a.en".into(),
                    lang: "en".into(),
                    label: "English (auto-generated)".into(),
                    auto_generated: true,
                    url: "proxy:subtitle/a.en".into(),
                },
                Subtitle {
                    id: "de.2".into(),
                    lang: "de".into(),
                    label: "German - Lyrics".into(),
                    auto_generated: false,
                    url: "proxy:subtitle/de.2".into(),
                },
            ]
        );
        assert_eq!(
            dto.chapters
                .iter()
                .map(|c| (c.title.as_str(), c.start_seconds, c.thumbnails.len()))
                .collect::<Vec<_>>(),
            [("Intro", 0, 0), ("Chorus", 43, 1)]
        );
        assert_images_mapped(&dto);
    }

    #[test]
    fn maps_video_details_without_player() {
        let dto = VideoDetails::from_rp(video_details(), None, &img, &sub);
        assert_eq!(dto.duration_seconds, None);
        assert_eq!(dto.subtitles.len(), 0);
        assert_eq!(dto.keywords.len(), 0);
        assert_eq!(
            dto.thumbnails[1].url,
            "proxy:https://i.ytimg.com/vi/dQw4w9WgXcQ/hqdefault.jpg"
        );
        assert_images_mapped(&dto);
    }

    #[test]
    fn maps_video_details_from_player_only() {
        let dto = VideoDetails::from_player(&player(), &img, &sub);
        assert_eq!(dto.id, "dQw4w9WgXcQ");
        assert_eq!(dto.title, "Never Gonna Give You Up");
        assert_eq!(dto.description, "");
        assert_eq!(dto.channel.id, "UCuAXFkgsw1L7xaCfnd5JJOw");
        assert_eq!(dto.channel.name, "Rick Astley");
        assert_eq!(dto.view_count, Some(1_000));
        assert_eq!(dto.duration_seconds, Some(213));
        assert_eq!(dto.keywords, ["rick", "astley"]);
        assert_eq!(dto.subtitles.len(), 3);
        assert_ne!(dto.audio_tracks.len(), 0);
        assert_eq!(dto.related.len(), 0);
        assert_images_mapped(&dto);
    }

    #[test]
    fn maps_search_items_as_tagged_union() {
        let items = json!([
            { "Video": video_item("aaaaaaaaaaa") },
            { "Channel": {
                "id": "UCuAXFkgsw1L7xaCfnd5JJOw",
                "name": "Rick Astley",
                "handle": "@RickAstleyYT",
                "avatar": [thumb("https://yt3.ggpht.com/a")],
                "verification": "none",
                "subscriber_count": 1,
                "short_description": "",
            } },
            { "Playlist": {
                "id": "PL4lEESSgxM_5O81EvKCmBIm_JT5Q7JeaI",
                "name": "Mix",
                "thumbnail": [thumb("https://i.ytimg.com/vi/x/default.jpg")],
                "channel": null,
                "video_count": 12,
                "is_course": true,
            } },
        ]);
        let page = SearchPage::from_rp(
            from_json(paginator(&items, Some("token"), "search")),
            Some("corrected".into()),
            &img,
        );

        assert_eq!(page.continuation.as_deref(), Some("token"));
        assert_eq!(page.corrected_query.as_deref(), Some("corrected"));
        let json = serde_json::to_value(&page).unwrap();
        let types: Vec<_> = json["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["type"].as_str().unwrap())
            .collect();
        assert_eq!(types, ["video", "channel", "playlist"]);
        assert_eq!(json["items"][1]["handle"], "@RickAstleyYT");
        assert_eq!(json["items"][2]["video_count"], 12);
        assert_eq!(json["items"][2]["is_course"], true);
        assert_images_mapped(&page);
    }

    #[test]
    fn maps_channel() {
        let channel: rp::Channel<Paginator<rp::VideoItem>> = from_json(json!({
            "id": "UCuAXFkgsw1L7xaCfnd5JJOw",
            "name": "Rick Astley",
            "handle": "@RickAstleyYT",
            "subscriber_count": 4_000_000,
            "video_count": 300,
            "avatar": [thumb("https://yt3.ggpht.com/a")],
            "verification": "verified",
            "description": "Official channel",
            "tags": ["music"],
            "banner": [thumb("https://yt3.ggpht.com/b")],
            "has_shorts": true,
            "has_live": false,
            "visitor_data": null,
            "content": paginator(&json!([video_item("aaaaaaaaaaa")]), Some("more"), "browse"),
        }));
        let dto = ChannelDetails::from_rp(channel, &img);

        assert_eq!(dto.handle.as_deref(), Some("@RickAstleyYT"));
        assert_eq!(dto.subscriber_count, Some(4_000_000));
        assert_eq!(dto.video_count, Some(300));
        assert_eq!(dto.videos.items[0].duration_seconds, Some(212));
        assert_eq!(dto.videos.items[0].view_count, Some(10));
        assert_eq!(
            dto.videos.items[0].published_text.as_deref(),
            Some("1 year ago")
        );
        assert!(dto.verified);
        assert!(dto.has_shorts);
        assert!(!dto.has_live);
        assert_eq!(dto.videos.items.len(), 1);
        assert_eq!(dto.videos.continuation.as_deref(), Some("more"));
        assert_images_mapped(&dto);
    }

    #[test]
    fn maps_channel_playlists() {
        let items = json!([
            {
                "id": "PL4lEESSgxM_5O81EvKCmBIm_JT5Q7JeaI",
                "name": "Music videos",
                "thumbnail": [thumb("https://i.ytimg.com/vi/x/hqdefault.jpg")],
                "channel": null,
                "video_count": 42,
                "is_course": false,
            },
            {
                "id": "PLempty",
                "name": "No count",
                "thumbnail": [],
                "channel": channel_tag(),
                "video_count": null,
                "is_course": true,
            },
        ]);
        let page =
            PlaylistPage::from_rp(from_json(paginator(&items, Some("more"), "browse")), &img);

        assert_eq!(page.continuation.as_deref(), Some("more"));
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].id, "PL4lEESSgxM_5O81EvKCmBIm_JT5Q7JeaI");
        assert_eq!(page.items[0].title, "Music videos");
        assert_eq!(page.items[0].video_count, Some(42));
        assert_eq!(page.items[0].channel, None);
        assert_eq!(page.items[1].video_count, None);
        assert!(!page.items[0].is_course);
        assert!(page.items[1].is_course);
        assert_eq!(
            page.items[1].channel.as_ref().map(|c| c.name.as_str()),
            Some("Rick Astley")
        );
        assert_images_mapped(&page);
    }

    #[test]
    fn maps_live_viewers_separately() {
        let mut live = video_item("bbbbbbbbbbb");
        live["is_live"] = json!(true);
        live["duration"] = Value::Null;
        live["view_count"] = json!(4_189);
        let dto = VideoSummary::from_rp(from_json(live), &img);
        assert_eq!(dto.view_count, None);
        assert_eq!(dto.viewers, Some(4_189));

        let dto = VideoSummary::from_rp(from_json(video_item("aaaaaaaaaaa")), &img);
        assert_eq!(dto.view_count, Some(10));
        assert_eq!(dto.viewers, None);

        let mut details = video_details();
        details.is_live = true;
        let dto = VideoDetails::from_rp(details, None, &img, &sub);
        assert_eq!(dto.view_count, None);
        assert_eq!(dto.viewers, Some(1_000));
    }

    #[test]
    fn maps_youtube_playlist() {
        let playlist: rp::Playlist = from_json(json!({
            "id": "PL4lEESSgxM_5O81EvKCmBIm_JT5Q7JeaI",
            "name": "The longest mixtape",
            "videos": paginator(
                &json!([video_item("aaaaaaaaaaa"), video_item("bbbbbbbbbbb")]),
                Some("more"),
                "browse",
            ),
            "video_count": 940,
            "thumbnail": [thumb("https://i.ytimg.com/vi/aaaaaaaaaaa/hqdefault.jpg")],
            "description": [{ "Text": { "text": "1000 songs" } }],
            "channel": { "id": "UCBvCrmhpqZpDdyy4f4uwVXA", "name": "Caribou" },
            "last_update": "2026-05-05",
            "last_update_txt": "Last updated on May 5, 2026",
            "is_course": true,
            "visitor_data": null,
        }));
        let dto = YouTubePlaylist::from_rp(playlist, &img);

        assert_eq!(dto.title, "The longest mixtape");
        assert_eq!(dto.description, "1000 songs");
        assert_eq!(dto.video_count, 940);
        assert!(dto.is_course);
        assert_eq!(dto.last_update.as_deref(), Some("2026-05-05"));
        assert_eq!(
            dto.last_update_text.as_deref(),
            Some("Last updated on May 5, 2026")
        );
        let channel = dto.channel.as_ref().unwrap();
        assert_eq!(
            (channel.id.as_str(), channel.name.as_str()),
            ("UCBvCrmhpqZpDdyy4f4uwVXA", "Caribou")
        );
        assert_eq!(dto.videos.items.len(), 2);
        assert_eq!(dto.videos.items[1].id, "bbbbbbbbbbb");
        assert_eq!(dto.videos.continuation.as_deref(), Some("more"));
        assert_images_mapped(&dto);
    }

    #[test]
    fn maps_youtube_playlist_without_channel_or_description() {
        let playlist: rp::Playlist = from_json(json!({
            "id": "OLAK5uy_k0yFrZlFRgCf3rLPza-lkRmCrtLPbK9pE",
            "name": "Album - Best Of",
            "videos": paginator(&json!([]), None, "browse"),
            "video_count": 0,
            "thumbnail": [thumb("https://i.ytimg.com/vi/x/hqdefault.jpg")],
            "description": null,
            "channel": null,
            "last_update": null,
            "last_update_txt": null,
            "is_course": false,
            "visitor_data": null,
        }));
        let dto = YouTubePlaylist::from_rp(playlist, &img);
        assert_eq!(dto.description, "");
        assert_eq!(dto.channel, None);
        assert_eq!(dto.last_update, None);
        assert!(!dto.is_course);
        assert_eq!(dto.videos.continuation, None);
    }

    #[test]
    fn maps_resolved_targets() {
        let video = |start_time| UrlTarget::Video {
            id: "dQw4w9WgXcQ".into(),
            start_time,
        };
        assert_eq!(
            Resolved::from_target(video(42)),
            Some(Resolved {
                kind: ResolvedKind::Video,
                id: "dQw4w9WgXcQ".into(),
                start_seconds: Some(42),
            })
        );
        assert_eq!(Resolved::from_target(video(0)).unwrap().start_seconds, None);
        assert_eq!(
            Resolved::from_target(UrlTarget::Channel { id: "UC1".into() }).map(|r| r.kind),
            Some(ResolvedKind::Channel)
        );
        assert_eq!(
            Resolved::from_target(UrlTarget::Album {
                id: "MPREb_x".into()
            }),
            None
        );
    }
}
