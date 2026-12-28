use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiLaneChannelSelection {
    Omni,
    Channel(u8),
}

impl MidiLaneChannelSelection {
    pub const ALL: [Self; 17] = [
        Self::Omni,
        Self::Channel(0),
        Self::Channel(1),
        Self::Channel(2),
        Self::Channel(3),
        Self::Channel(4),
        Self::Channel(5),
        Self::Channel(6),
        Self::Channel(7),
        Self::Channel(8),
        Self::Channel(9),
        Self::Channel(10),
        Self::Channel(11),
        Self::Channel(12),
        Self::Channel(13),
        Self::Channel(14),
        Self::Channel(15),
    ];

    pub fn from_engine(channel: Option<u8>) -> Self {
        match channel {
            Some(channel) => Self::Channel(channel.min(15)),
            None => Self::Omni,
        }
    }

    pub fn to_engine(self) -> Option<u8> {
        match self {
            Self::Omni => None,
            Self::Channel(channel) => Some(channel.min(15)),
        }
    }
}

impl fmt::Display for MidiLaneChannelSelection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Omni => write!(f, "Omni"),
            Self::Channel(channel) => write!(f, "Ch {}", channel + 1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PianoVelocityKind {
    NoteVelocity,
    ReleaseVelocity,
}

impl fmt::Display for PianoVelocityKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoteVelocity => write!(f, "Note Velocity"),
            Self::ReleaseVelocity => write!(f, "Release Velocity"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PianoScale {
    Major,
    NaturalMinor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    Locrian,
    HarmonicMinor,
    MelodicMinor,
    HarmonicMajor,
    MajorPentatonic,
    MinorPentatonic,
    Blues,
    Chromatic,
    WholeTone,
    Augmented,
    LydianDominant,
    Altered,
    BebopDominant,
    MajorBebop,
    DoubleHarmonic,
    Enigmatic,
    Gypsy,
    HalfDiminished,
    Hirajoshi,
    HungarianMinor,
    HungarianMajor,
    In,
    Insen,
    Istrian,
    Iwato,
    LocrianNatural6,
    LydianAugmented,
    LydianDiminished,
    MajorLocrian,
    NeapolitanMajor,
    NeapolitanMinor,
    OctatonicWholeHalf,
    OctatonicHalfWhole,
    Persian,
    PhrygianDominant,
    Prometheus,
    ScaleOfHarmonics,
    Tritone,
    TwoSemitoneTritone,
    UkrainianDorian,
    Yo,
}

impl PianoScale {
    pub const ALL: [Self; 47] = [
        Self::Major,
        Self::NaturalMinor,
        Self::Dorian,
        Self::Phrygian,
        Self::Lydian,
        Self::Mixolydian,
        Self::Locrian,
        Self::HarmonicMinor,
        Self::MelodicMinor,
        Self::HarmonicMajor,
        Self::MajorPentatonic,
        Self::MinorPentatonic,
        Self::Blues,
        Self::Chromatic,
        Self::WholeTone,
        Self::Augmented,
        Self::LydianDominant,
        Self::Altered,
        Self::BebopDominant,
        Self::MajorBebop,
        Self::DoubleHarmonic,
        Self::Enigmatic,
        Self::Gypsy,
        Self::HalfDiminished,
        Self::Hirajoshi,
        Self::HungarianMinor,
        Self::HungarianMajor,
        Self::In,
        Self::Insen,
        Self::Istrian,
        Self::Iwato,
        Self::LocrianNatural6,
        Self::LydianAugmented,
        Self::LydianDiminished,
        Self::MajorLocrian,
        Self::NeapolitanMajor,
        Self::NeapolitanMinor,
        Self::OctatonicWholeHalf,
        Self::OctatonicHalfWhole,
        Self::Persian,
        Self::PhrygianDominant,
        Self::Prometheus,
        Self::ScaleOfHarmonics,
        Self::Tritone,
        Self::TwoSemitoneTritone,
        Self::UkrainianDorian,
        Self::Yo,
    ];

    pub const fn intervals(self) -> &'static [u8] {
        match self {
            Self::Major => &[0, 2, 4, 5, 7, 9, 11],
            Self::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            Self::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Self::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            Self::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Self::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            Self::Locrian => &[0, 1, 3, 5, 6, 8, 10],
            Self::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            Self::MelodicMinor => &[0, 2, 3, 5, 7, 9, 11],
            Self::HarmonicMajor => &[0, 2, 4, 5, 7, 8, 11],
            Self::MajorPentatonic => &[0, 2, 4, 7, 9],
            Self::MinorPentatonic => &[0, 3, 5, 7, 10],
            Self::Blues => &[0, 3, 5, 6, 7, 10],
            Self::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            Self::WholeTone => &[0, 2, 4, 6, 8, 10],
            Self::Augmented => &[0, 3, 4, 7, 8, 11],
            Self::LydianDominant => &[0, 2, 4, 6, 7, 9, 10],
            Self::Altered => &[0, 1, 3, 4, 6, 8, 10],
            Self::BebopDominant => &[0, 2, 4, 5, 7, 9, 10, 11],
            Self::MajorBebop => &[0, 2, 4, 5, 7, 8, 9, 11],
            Self::DoubleHarmonic => &[0, 1, 4, 5, 7, 8, 11],
            Self::Enigmatic => &[0, 1, 4, 6, 8, 10, 11],
            Self::Gypsy => &[0, 2, 3, 6, 7, 8, 10],
            Self::HalfDiminished => &[0, 2, 3, 5, 6, 8, 10],
            Self::Hirajoshi => &[0, 4, 6, 7, 11],
            Self::HungarianMinor => &[0, 2, 3, 6, 7, 8, 11],
            Self::HungarianMajor => &[0, 3, 4, 6, 7, 9, 10],
            Self::In => &[0, 1, 5, 7, 8],
            Self::Insen => &[0, 1, 5, 7, 10],
            Self::Istrian => &[0, 1, 3, 4, 6, 7],
            Self::Iwato => &[0, 1, 5, 6, 10],
            Self::LocrianNatural6 => &[0, 1, 3, 5, 6, 9, 10],
            Self::LydianAugmented => &[0, 2, 4, 6, 8, 9, 11],
            Self::LydianDiminished => &[0, 2, 3, 6, 7, 9, 11],
            Self::MajorLocrian => &[0, 2, 4, 5, 6, 8, 10],
            Self::NeapolitanMajor => &[0, 1, 3, 5, 7, 9, 11],
            Self::NeapolitanMinor => &[0, 1, 3, 5, 7, 8, 11],
            Self::OctatonicWholeHalf => &[0, 2, 3, 5, 6, 8, 9, 11],
            Self::OctatonicHalfWhole => &[0, 1, 3, 4, 6, 7, 9, 10],
            Self::Persian => &[0, 1, 4, 5, 6, 8, 11],
            Self::PhrygianDominant => &[0, 1, 4, 5, 7, 8, 10],
            Self::Prometheus => &[0, 2, 4, 6, 9, 10],
            Self::ScaleOfHarmonics => &[0, 3, 4, 5, 7, 9],
            Self::Tritone => &[0, 1, 4, 6, 7, 10],
            Self::TwoSemitoneTritone => &[0, 1, 2, 6, 7, 8],
            Self::UkrainianDorian => &[0, 2, 3, 6, 7, 9, 10],
            Self::Yo => &[0, 2, 5, 7, 9],
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Major => "Major",
            Self::NaturalMinor => "Natural Minor",
            Self::Dorian => "Dorian",
            Self::Phrygian => "Phrygian",
            Self::Lydian => "Lydian",
            Self::Mixolydian => "Mixolydian",
            Self::Locrian => "Locrian",
            Self::HarmonicMinor => "Harmonic Minor",
            Self::MelodicMinor => "Melodic Minor",
            Self::HarmonicMajor => "Harmonic Major",
            Self::MajorPentatonic => "Major Pentatonic",
            Self::MinorPentatonic => "Minor Pentatonic",
            Self::Blues => "Blues",
            Self::Chromatic => "Chromatic",
            Self::WholeTone => "Whole Tone",
            Self::Augmented => "Augmented",
            Self::LydianDominant => "Lydian Dominant",
            Self::Altered => "Altered",
            Self::BebopDominant => "Bebop Dominant",
            Self::MajorBebop => "Major Bebop",
            Self::DoubleHarmonic => "Double Harmonic",
            Self::Enigmatic => "Enigmatic",
            Self::Gypsy => "Gypsy",
            Self::HalfDiminished => "Half Diminished",
            Self::Hirajoshi => "Hirajoshi",
            Self::HungarianMinor => "Hungarian Minor",
            Self::HungarianMajor => "Hungarian Major",
            Self::In => "In",
            Self::Insen => "Insen",
            Self::Istrian => "Istrian",
            Self::Iwato => "Iwato",
            Self::LocrianNatural6 => "Locrian Natural 6",
            Self::LydianAugmented => "Lydian Augmented",
            Self::LydianDiminished => "Lydian Diminished",
            Self::MajorLocrian => "Major Locrian",
            Self::NeapolitanMajor => "Neapolitan Major",
            Self::NeapolitanMinor => "Neapolitan Minor",
            Self::OctatonicWholeHalf => "Octatonic Whole-Half",
            Self::OctatonicHalfWhole => "Octatonic Half-Whole",
            Self::Persian => "Persian",
            Self::PhrygianDominant => "Phrygian Dominant",
            Self::Prometheus => "Prometheus",
            Self::ScaleOfHarmonics => "Scale of Harmonics",
            Self::Tritone => "Tritone",
            Self::TwoSemitoneTritone => "Two-Semitone Tritone",
            Self::UkrainianDorian => "Ukrainian Dorian",
            Self::Yo => "Yo",
        }
    }

    pub fn from_label(label: &str) -> Option<Self> {
        let normalized = label
            .trim()
            .to_ascii_lowercase()
            .replace(['_', '-'], " ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        match normalized.as_str() {
            "ionian" => return Some(Self::Major),
            "minor" | "aeolian" => return Some(Self::NaturalMinor),
            "melodic minor ascending" => return Some(Self::MelodicMinor),
            "acoustic" => return Some(Self::LydianDominant),
            "super locrian" => return Some(Self::Altered),
            "hungarian gypsy" => return Some(Self::HungarianMinor),
            _ => {}
        }
        Self::ALL
            .into_iter()
            .find(|scale| scale.label().to_ascii_lowercase().replace(['_', '-'], " ") == normalized)
    }
}

impl fmt::Display for PianoScale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PianoScaleRoot {
    C,
    CSharp,
    D,
    DSharp,
    E,
    F,
    FSharp,
    G,
    GSharp,
    A,
    ASharp,
    B,
}

impl PianoScaleRoot {
    pub fn semitone(self) -> u8 {
        match self {
            PianoScaleRoot::C => 0,
            PianoScaleRoot::CSharp => 1,
            PianoScaleRoot::D => 2,
            PianoScaleRoot::DSharp => 3,
            PianoScaleRoot::E => 4,
            PianoScaleRoot::F => 5,
            PianoScaleRoot::FSharp => 6,
            PianoScaleRoot::G => 7,
            PianoScaleRoot::GSharp => 8,
            PianoScaleRoot::A => 9,
            PianoScaleRoot::ASharp => 10,
            PianoScaleRoot::B => 11,
        }
    }

    pub fn contains_pitch(self, pitch: u8, scale: PianoScale) -> bool {
        let relative = (pitch as i16 - self.semitone() as i16).rem_euclid(12) as u8;
        scale.intervals().contains(&relative)
    }

    pub fn from_label(label: &str) -> Option<Self> {
        match label.trim() {
            "C" => Some(PianoScaleRoot::C),
            "C#" => Some(PianoScaleRoot::CSharp),
            "D" => Some(PianoScaleRoot::D),
            "D#" => Some(PianoScaleRoot::DSharp),
            "E" => Some(PianoScaleRoot::E),
            "F" => Some(PianoScaleRoot::F),
            "F#" => Some(PianoScaleRoot::FSharp),
            "G" => Some(PianoScaleRoot::G),
            "G#" => Some(PianoScaleRoot::GSharp),
            "A" => Some(PianoScaleRoot::A),
            "A#" => Some(PianoScaleRoot::ASharp),
            "B" => Some(PianoScaleRoot::B),
            _ => None,
        }
    }
}

impl fmt::Display for PianoScaleRoot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PianoScaleRoot::C => write!(f, "C"),
            PianoScaleRoot::CSharp => write!(f, "C#"),
            PianoScaleRoot::D => write!(f, "D"),
            PianoScaleRoot::DSharp => write!(f, "D#"),
            PianoScaleRoot::E => write!(f, "E"),
            PianoScaleRoot::F => write!(f, "F"),
            PianoScaleRoot::FSharp => write!(f, "F#"),
            PianoScaleRoot::G => write!(f, "G"),
            PianoScaleRoot::GSharp => write!(f, "G#"),
            PianoScaleRoot::A => write!(f, "A"),
            PianoScaleRoot::ASharp => write!(f, "A#"),
            PianoScaleRoot::B => write!(f, "B"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PianoChordKind {
    MajorTriad,
    MinorTriad,
    Dominant7,
    Major7,
    Minor7,
}

impl PianoChordKind {
    pub fn intervals(self) -> &'static [u8] {
        match self {
            PianoChordKind::MajorTriad => &[4, 7],
            PianoChordKind::MinorTriad => &[3, 7],
            PianoChordKind::Dominant7 => &[4, 7, 10],
            PianoChordKind::Major7 => &[4, 7, 11],
            PianoChordKind::Minor7 => &[3, 7, 10],
        }
    }
}

impl fmt::Display for PianoChordKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PianoChordKind::MajorTriad => write!(f, "Maj"),
            PianoChordKind::MinorTriad => write!(f, "Min"),
            PianoChordKind::Dominant7 => write!(f, "7"),
            PianoChordKind::Major7 => write!(f, "Maj7"),
            PianoChordKind::Minor7 => write!(f, "Min7"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PianoScaleChordSelection {
    Scale(PianoScale),
    Chord(PianoChordKind),
}

impl PianoScaleChordSelection {
    pub fn all() -> Vec<Self> {
        PianoScale::ALL
            .into_iter()
            .map(Self::Scale)
            .chain(
                [
                    PianoChordKind::MajorTriad,
                    PianoChordKind::MinorTriad,
                    PianoChordKind::Dominant7,
                    PianoChordKind::Major7,
                    PianoChordKind::Minor7,
                ]
                .into_iter()
                .map(Self::Chord),
            )
            .collect()
    }
}

impl fmt::Display for PianoScaleChordSelection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Scale(scale) => scale.fmt(f),
            Self::Chord(chord) => chord.fmt(f),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MidiEditorViewMode {
    #[default]
    PianoRoll,
    DrumGrid,
}

impl fmt::Display for MidiEditorViewMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PianoRoll => write!(f, "Piano"),
            Self::DrumGrid => write!(f, "Drum"),
        }
    }
}

pub const PIANO_VELOCITY_KIND_ALL: [PianoVelocityKind; 2] = [
    PianoVelocityKind::NoteVelocity,
    PianoVelocityKind::ReleaseVelocity,
];
pub const PIANO_SCALE_ROOT_ALL: [PianoScaleRoot; 12] = [
    PianoScaleRoot::C,
    PianoScaleRoot::CSharp,
    PianoScaleRoot::D,
    PianoScaleRoot::DSharp,
    PianoScaleRoot::E,
    PianoScaleRoot::F,
    PianoScaleRoot::FSharp,
    PianoScaleRoot::G,
    PianoScaleRoot::GSharp,
    PianoScaleRoot::A,
    PianoScaleRoot::ASharp,
    PianoScaleRoot::B,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitchContentKind {
    Instrument,
    Vocal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitchCorrectionDetector {
    Neural,
    Classic,
    Vespa,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitchCorrectionMode {
    Resynth,
    Shift,
}
