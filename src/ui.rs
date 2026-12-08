use crate::types::{TextComponent, Vector3};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TitleSpec {
    pub title: TextComponent,
    pub subtitle: Option<TextComponent>,
    pub fade_in_ticks: u32,
    pub stay_ticks: u32,
    pub fade_out_ticks: u32,
}

impl TitleSpec {
    pub fn new(title: impl Into<TextComponent>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            fade_in_ticks: 10,
            stay_ticks: 70,
            fade_out_ticks: 20,
        }
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<TextComponent>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn with_timings(mut self, fade_in: u32, stay: u32, fade_out: u32) -> Self {
        self.fade_in_ticks = fade_in;
        self.stay_ticks = stay;
        self.fade_out_ticks = fade_out;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BossBarColor {
    Pink,
    Blue,
    Red,
    Green,
    Yellow,
    Purple,
    White,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BossBarStyle {
    Solid,
    Segmented6,
    Segmented10,
    Segmented12,
    Segmented20,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct BossBarSpec {
    pub id: String,
    pub title: TextComponent,
    pub progress: f32,
    pub color: BossBarColor,
    pub style: BossBarStyle,
}

impl BossBarSpec {
    pub fn new(id: impl Into<String>, title: impl Into<TextComponent>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            progress: 1.0,
            color: BossBarColor::White,
            style: BossBarStyle::Solid,
        }
    }

    pub fn with_progress(mut self, progress: f32) -> Self {
        self.progress = progress.clamp(0.0, 1.0);
        self
    }

    pub fn with_color(mut self, color: BossBarColor) -> Self {
        self.color = color;
        self
    }

    pub fn with_style(mut self, style: BossBarStyle) -> Self {
        self.style = style;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScoreboardLine {
    pub score: i32,
    pub text: TextComponent,
}

impl ScoreboardLine {
    pub fn new(score: i32, text: impl Into<TextComponent>) -> Self {
        Self {
            score,
            text: text.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScoreboardSpec {
    pub objective: String,
    pub title: TextComponent,
    pub lines: Vec<ScoreboardLine>,
}

impl ScoreboardSpec {
    pub fn new(objective: impl Into<String>, title: impl Into<TextComponent>) -> Self {
        Self {
            objective: objective.into(),
            title: title.into(),
            lines: Vec::new(),
        }
    }

    pub fn with_lines(mut self, lines: Vec<ScoreboardLine>) -> Self {
        self.lines = lines;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TabListSpec {
    pub header: TextComponent,
    pub footer: TextComponent,
}

impl TabListSpec {
    pub fn new(header: impl Into<TextComponent>, footer: impl Into<TextComponent>) -> Self {
        Self {
            header: header.into(),
            footer: footer.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SoundSpec {
    pub sound: String,
    pub volume: f32,
    pub pitch: f32,
}

impl SoundSpec {
    pub fn new(sound: impl Into<String>) -> Self {
        Self {
            sound: sound.into(),
            volume: 1.0,
            pitch: 1.0,
        }
    }

    pub fn with_volume_pitch(mut self, volume: f32, pitch: f32) -> Self {
        self.volume = volume;
        self.pitch = pitch;
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ParticleSpec {
    pub particle: String,
    pub count: u32,
    pub offset: Vector3,
    pub speed: f32,
}

impl ParticleSpec {
    pub fn new(particle: impl Into<String>, count: u32) -> Self {
        Self {
            particle: particle.into(),
            count,
            offset: Vector3::ZERO,
            speed: 0.0,
        }
    }

    pub fn with_offset(mut self, offset: Vector3, speed: f32) -> Self {
        self.offset = offset;
        self.speed = speed;
        self
    }
}
