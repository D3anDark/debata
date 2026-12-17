//! Debate model. Every mutation goes through [`Debate::apply`], which either
//! applies an action completely or returns an error and leaves state untouched.

use serde::{Deserialize, Serialize};

use crate::jury::{
    Card, Judge, Jury, JuryMode, JuryResult, MAX_JUDGES, SPEAKER_CATEGORIES, SPEAKER_MAX,
    TEAM_CATEGORIES, TEAM_MAX,
};

pub const PROP: u8 = 0;
pub const OPP: u8 = 1;

const MAX_MOTION: usize = 300;
const MAX_NAME: usize = 60;
const MAX_SPEAKERS: usize = 6;
const MAX_TEAMS: usize = 32;
const MAX_TURNS: usize = 120;
const MAX_TURN_SECS: u32 = 30 * 60;
const MAX_VOTES: u32 = 100_000;
const MAX_PREP_SECS: u32 = 24 * 60 * 60;

/// A user-facing error in both interface languages.
#[derive(Debug, Clone, PartialEq)]
pub struct Msg {
    pub pl: String,
    pub en: String,
}

impl Msg {
    pub fn new(pl: impl Into<String>, en: impl Into<String>) -> Self {
        Self {
            pl: pl.into(),
            en: en.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Pl,
    En,
}

impl Lang {
    fn team_prefix(self) -> &'static str {
        match self {
            Lang::Pl => "Drużyna ",
            Lang::En => "Team ",
        }
    }
}

fn is_clock_time(t: &str) -> bool {
    let b = t.as_bytes();
    b.len() == 5
        && b[2] == b':'
        && t[..2].parse::<u8>().is_ok_and(|h| h < 24)
        && t[3..].parse::<u8>().is_ok_and(|m| m < 60)
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 2 || c.is_ascii_digit())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: u64,
    pub name: String,
    /// Speaking order: index 0 is the first speaker of the team.
    pub speakers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub speech_secs: u32,
    pub protected_secs: u32,
    pub poi_secs: u32,
    pub ad_vocem_secs: u32,
    pub reply_secs: u32,
    pub floor_secs: u32,
    pub grace_secs: u32,
    /// Ad vocem requests allowed per side, 0 means no limit.
    pub ad_vocem_limit: u32,
    /// Language of the audience screen and of default team names.
    #[serde(default)]
    pub language: Lang,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            speech_secs: 240,
            protected_secs: 30,
            poi_secs: 15,
            ad_vocem_secs: 60,
            reply_secs: 30,
            floor_secs: 60,
            grace_secs: 15,
            ad_vocem_limit: 0,
            language: Lang::Pl,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TurnKind {
    Speech,
    AdVocem,
    Reply,
    Floor,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Turn {
    pub id: u64,
    pub kind: TurnKind,
    /// `None` only for a voice from the floor that belongs to no side.
    pub side: Option<u8>,
    /// Speech turns point at a speaker slot so renaming a speaker updates the order.
    pub slot: Option<usize>,
    /// Name for turns that are not speeches.
    pub speaker: String,
    pub duration_secs: u32,
    pub elapsed_ms: u64,
    pub pois: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Poi {
    pub by: String,
    pub started_at: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum Screen {
    #[default]
    Lobby,
    Speech,
    Results,
    Toss,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Toss {
    pub id: u64,
    pub at: u64,
    /// Team names in proposition, opposition order, as drawn.
    pub names: [String; 2],
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Tally {
    pub yes: u32,
    pub no: u32,
    pub abstain: u32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Votes {
    pub before: Option<Tally>,
    pub after: Option<Tally>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Proposition,
    Opposition,
    Draw,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum VotePhase {
    Before,
    After,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Debate {
    pub motion: String,
    /// Every team known to the server, assigned to a side or not.
    pub teams: Vec<Team>,
    /// Team ids on the proposition and opposition side, always two distinct teams.
    pub sides: [u64; 2],
    pub settings: Settings,
    pub turns: Vec<Turn>,
    pub current: usize,
    /// Wall clock ms when the current turn's timer was started, `None` when paused.
    pub running_since: Option<u64>,
    pub poi: Option<Poi>,
    pub screen: Screen,
    pub votes: Votes,
    pub verdict: Option<Verdict>,
    pub toss: Option<Toss>,
    /// Set by a coin toss or the operator; until then the screens name no side.
    #[serde(default)]
    pub sides_decided: bool,
    /// Wall clock ms when preparation time ends; cleared when the first speech starts.
    #[serde(default)]
    pub prep_until: Option<u64>,
    /// Start time as the operator typed it ("16:00"), shown beside the countdown.
    #[serde(default)]
    pub prep_start_at: Option<String>,
    #[serde(default)]
    pub jury: Jury,
    pub next_id: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Action {
    Configure {
        motion: String,
        settings: Settings,
    },
    /// Creates a team when `id` is `None`, otherwise replaces its name and speakers.
    SaveTeam {
        id: Option<u64>,
        name: String,
        speakers: Vec<String>,
    },
    DeleteTeam {
        id: u64,
    },
    /// Puts a team on a side; a team already on the other side swaps places.
    AssignTeam {
        side: u8,
        team: u64,
    },
    SwapSides,
    /// Settles the sides as they stand, without a coin toss.
    DecideSides,
    /// Counts down the preparation time before the debate on the motion screen.
    StartPrep {
        secs: u32,
        #[serde(default)]
        start_at: Option<String>,
    },
    StopPrep,
    /// Draws which of the two teams takes the proposition.
    CoinToss {
        teams: [u64; 2],
        /// Set by the server from its RNG, never read from the client.
        #[serde(skip)]
        first_is_proposition: bool,
    },
    /// Shuffles `names` and deals them in turn into `count` teams: the two on
    /// the sides first, then the rest in order, creating any that are missing.
    DrawSquads {
        count: usize,
        per_team: usize,
        names: Vec<String>,
        /// Set by the server from its RNG, never read from the client.
        #[serde(skip)]
        seed: u64,
    },
    /// Moves a speaker to another position within their team.
    MoveSpeaker {
        side: u8,
        from: usize,
        to: usize,
    },
    /// Moves a speaker into another team, or within a team not on a side.
    /// Teams on a side take part only before the debate starts.
    TransferSpeaker {
        from_team: u64,
        from: usize,
        to_team: u64,
        to: usize,
    },
    Start,
    Pause,
    /// Positive values give the speaker more time.
    AddTime {
        secs: i32,
    },
    ResetTimer,
    Goto {
        index: usize,
    },
    Insert {
        kind: TurnKind,
        side: Option<u8>,
        speaker: String,
    },
    RemoveTurn {
        id: u64,
    },
    SetDuration {
        id: u64,
        secs: u32,
    },
    PoiStart {
        by: String,
    },
    PoiEnd,
    SetScreen {
        screen: Screen,
    },
    SetVotes {
        phase: VotePhase,
        tally: Option<Tally>,
    },
    SetVerdict {
        verdict: Option<Verdict>,
    },
    ResetDebate,
    SetJuryMode {
        mode: JuryMode,
    },
    /// Creates a judge when `id` is `None`, otherwise renames it.
    SaveJudge {
        id: Option<u64>,
        name: String,
    },
    DeleteJudge {
        id: u64,
    },
    /// `None` clears the field.
    ScoreSpeaker {
        judge: u64,
        side: u8,
        slot: usize,
        category: usize,
        value: Option<u8>,
    },
    ScoreTeam {
        judge: u64,
        side: u8,
        category: usize,
        value: Option<u8>,
    },
    /// The judge's own pick; in the advanced mode it only settles a tie.
    SetJudgeWinner {
        judge: u64,
        side: Option<u8>,
    },
}

/// Live part of a snapshot, computed at send time so clients need no clock sync.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Live {
    pub elapsed_ms: u64,
    pub running: bool,
    pub poi_elapsed_ms: Option<u64>,
    pub toss_age_ms: Option<u64>,
    pub prep_left_ms: Option<u64>,
}

impl Default for Debate {
    fn default() -> Self {
        Self::new(Lang::Pl)
    }
}

impl Debate {
    pub fn new(language: Lang) -> Self {
        let team = |id, n| Team {
            id,
            name: team_name(language, n),
            speakers: vec![String::new(); 4],
        };
        let mut d = Self {
            motion: String::new(),
            teams: vec![team(1, 1), team(2, 2)],
            sides: [1, 2],
            settings: Settings {
                language,
                ..Settings::default()
            },
            turns: Vec::new(),
            current: 0,
            running_since: None,
            poi: None,
            screen: Screen::default(),
            votes: Votes::default(),
            verdict: None,
            toss: None,
            sides_decided: false,
            prep_until: None,
            prep_start_at: None,
            jury: Jury::default(),
            next_id: 3,
        };
        d.build_speeches();
        d
    }
}

/// `what` is the field name in Polish and English.
fn clean(s: &str, max: usize, what: (&str, &str)) -> Result<String, Msg> {
    let (pl, en) = what;
    let s = s.trim();
    if s.chars().count() > max {
        return Err(Msg::new(
            format!("{pl}: maksymalnie {max} znaków"),
            format!("{en}: at most {max} characters"),
        ));
    }
    if s.chars().any(char::is_control) {
        return Err(Msg::new(
            format!("{pl}: niedozwolone znaki"),
            format!("{en}: invalid characters"),
        ));
    }
    Ok(s.to_owned())
}

/// "Drużyna A" to "Drużyna Z", then numbers ("Team A" in English).
fn team_name(lang: Lang, n: u32) -> String {
    let prefix = lang.team_prefix();
    match char::from_u32('A' as u32 + n - 1).filter(char::is_ascii_uppercase) {
        Some(c) => format!("{prefix}{c}"),
        None => format!("{prefix}{n}"),
    }
}

/// Moves a default team name of one language to the other, `None` for custom names.
fn translate_team_name(name: &str, from: Lang, to: Lang) -> Option<String> {
    let suffix = name.strip_prefix(from.team_prefix())?;
    let letter = suffix.len() == 1 && suffix.bytes().all(|b| b.is_ascii_uppercase());
    let number = !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit());
    (letter || number).then(|| format!("{}{suffix}", to.team_prefix()))
}

/// Fisher-Yates driven by splitmix64.
// ponytail: one 64-bit seed reaches 2^64 of the n! orders; plenty for 192 names.
fn shuffle<T>(items: &mut [T], mut seed: u64) {
    for i in (1..items.len()).rev() {
        seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        items.swap(i, (z % (i as u64 + 1)) as usize);
    }
}

fn check_secs(v: u32, min: u32, what: (&str, &str)) -> Result<(), Msg> {
    let (pl, en) = what;
    if v < min || v > MAX_TURN_SECS {
        return Err(Msg::new(
            format!("{pl}: dozwolone od {min} do {MAX_TURN_SECS} s"),
            format!("{en}: {min} to {MAX_TURN_SECS} s"),
        ));
    }
    Ok(())
}

fn check_side(side: u8) -> Result<(), Msg> {
    if side > OPP {
        return Err(Msg::new("Nieznana strona", "Unknown side"));
    }
    Ok(())
}

fn check_score(value: Option<u8>, max: u8) -> Result<(), Msg> {
    if value.is_some_and(|v| v > max) {
        return Err(Msg::new(
            format!("Ocena: od 0 do {max} pkt"),
            format!("Score: 0 to {max} points"),
        ));
    }
    Ok(())
}

impl Settings {
    fn validate(&self) -> Result<(), Msg> {
        check_secs(self.speech_secs, 10, ("Czas mowy", "Speech time"))?;
        check_secs(
            self.poi_secs,
            5,
            ("Czas informacji", "Point of information time"),
        )?;
        check_secs(self.ad_vocem_secs, 5, ("Czas ad vocem", "Ad vocem time"))?;
        check_secs(self.reply_secs, 5, ("Czas odpowiedzi", "Reply time"))?;
        check_secs(
            self.floor_secs,
            5,
            ("Czas głosu z sali", "Floor speech time"),
        )?;
        if self.grace_secs > 120 {
            return Err(Msg::new(
                "Tolerancja: maksymalnie 120 s",
                "Grace period: at most 120 s",
            ));
        }
        if self.protected_secs * 2 >= self.speech_secs {
            return Err(Msg::new(
                "Czas chroniony musi być krótszy niż połowa mowy",
                "Protected time must be shorter than half the speech",
            ));
        }
        if self.ad_vocem_limit > 20 {
            return Err(Msg::new(
                "Limit ad vocem: maksymalnie 20",
                "Ad vocem limit: at most 20",
            ));
        }
        Ok(())
    }
}

impl Debate {
    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn team_index(&self, id: u64) -> Result<usize, Msg> {
        self.teams
            .iter()
            .position(|t| t.id == id)
            .ok_or_else(|| Msg::new("Nie ma takiej drużyny", "No such team"))
    }

    fn judge_mut(&mut self, id: u64) -> Result<&mut Judge, Msg> {
        self.jury
            .judge_mut(id)
            .map_err(|pl| Msg::new(pl, "No such judge"))
    }

    /// The team on `side`. Every action and the loader keep `sides` valid.
    pub fn side_team(&self, side: u8) -> &Team {
        let id = self.sides[side as usize];
        self.teams
            .iter()
            .find(|t| t.id == id)
            .expect("side points at a known team")
    }

    pub fn jury_result(&self) -> JuryResult {
        self.jury.result(self.shape())
    }

    fn shape(&self) -> [usize; 2] {
        [PROP, OPP].map(|s| self.side_team(s).speakers.len())
    }

    /// Checks invariants that a hand-edited or old save file could break.
    pub fn is_consistent(&self) -> bool {
        let known = |id| self.teams.iter().any(|t: &Team| t.id == id);
        if self.sides[0] == self.sides[1] || !self.sides.iter().all(|&id| known(id)) {
            return false;
        }
        let shape = self.shape();
        self.jury.is_valid(MAX_NAME, MAX_SPEAKERS)
            && !self.turns.is_empty()
            && self.current < self.turns.len()
            && self.turns.iter().all(|t| match (t.kind, t.side, t.slot) {
                (TurnKind::Speech, Some(side), Some(slot)) => {
                    side <= OPP && slot < shape[side as usize]
                }
                (TurnKind::Speech, ..) => false,
                (_, side, _) => side.is_none_or(|s| s <= OPP),
            })
    }

    fn require_not_started(&self) -> Result<(), Msg> {
        if self.started() {
            return Err(Msg::new(
                "W trakcie debaty nie można zmieniać drużyn. Najpierw zresetuj przebieg.",
                "Teams cannot be changed during the debate. Reset the run first.",
            ));
        }
        Ok(())
    }

    /// Applies a new side assignment, rebuilding speeches only when the shape changed
    /// so custom durations survive a plain swap of equally sized teams.
    fn set_sides(&mut self, sides: [u64; 2]) {
        let before = self.shape();
        self.jury.follow_sides(self.sides, sides);
        self.sides = sides;
        if self.shape() != before {
            self.build_speeches();
        }
    }

    /// A speech slot is locked once its speech has begun or lies behind the current turn.
    fn slot_locked(&self, side: u8, slot: usize) -> bool {
        self.turns.iter().enumerate().any(|(i, t)| {
            t.kind == TurnKind::Speech
                && t.side == Some(side)
                && t.slot == Some(slot)
                && (i < self.current
                    || t.elapsed_ms > 0
                    || (i == self.current && self.running_since.is_some()))
        })
    }

    /// Rebuilds the speech order P1, O1, P2, O2, ... and drops inserted turns.
    fn build_speeches(&mut self) {
        let shape = self.shape();
        let n = shape[0].max(shape[1]);
        self.turns.clear();
        for slot in 0..n {
            for side in [PROP, OPP] {
                if slot < shape[side as usize] {
                    let id = self.take_id();
                    self.turns.push(Turn {
                        id,
                        kind: TurnKind::Speech,
                        side: Some(side),
                        slot: Some(slot),
                        speaker: String::new(),
                        duration_secs: self.settings.speech_secs,
                        elapsed_ms: 0,
                        pois: 0,
                    });
                }
            }
        }
        self.current = 0;
        self.running_since = None;
        self.poi = None;
    }

    pub fn started(&self) -> bool {
        self.running_since.is_some()
            || self.current > 0
            || self.turns.iter().any(|t| t.elapsed_ms > 0)
    }

    pub fn elapsed_ms(&self, now: u64) -> u64 {
        let base = self.turns.get(self.current).map_or(0, |t| t.elapsed_ms);
        base + self.running_since.map_or(0, |s| now.saturating_sub(s))
    }

    pub fn live(&self, now: u64) -> Live {
        Live {
            elapsed_ms: self.elapsed_ms(now),
            running: self.running_since.is_some(),
            poi_elapsed_ms: self.poi.as_ref().map(|p| now.saturating_sub(p.started_at)),
            toss_age_ms: self.toss.as_ref().map(|t| now.saturating_sub(t.at)),
            prep_left_ms: self.prep_until.map(|t| t.saturating_sub(now)),
        }
    }

    /// Folds the running segment into the current turn and stops the clock.
    fn stop(&mut self, now: u64) {
        let elapsed = self.elapsed_ms(now);
        if let Some(t) = self.turns.get_mut(self.current) {
            t.elapsed_ms = elapsed;
        }
        self.running_since = None;
        self.poi = None;
    }

    fn clear_toss(&mut self) {
        self.toss = None;
        if self.screen == Screen::Toss {
            self.screen = Screen::Lobby;
        }
    }

    fn goto(&mut self, index: usize, now: u64) {
        self.stop(now);
        self.current = index;
    }

    fn ad_vocem_count(&self, side: u8) -> u32 {
        self.turns
            .iter()
            .filter(|t| t.kind == TurnKind::AdVocem && t.side == Some(side))
            .count() as u32
    }

    pub fn apply(&mut self, action: Action, now: u64) -> Result<(), Msg> {
        let mut next = self.clone();
        next.apply_in_place(action, now)?;
        *self = next;
        Ok(())
    }

    fn apply_in_place(&mut self, action: Action, now: u64) -> Result<(), Msg> {
        match action {
            Action::Configure { motion, settings } => {
                settings.validate()?;
                self.motion = clean(&motion, MAX_MOTION, ("Teza", "Motion"))?;
                let (from, to) = (self.settings.language, settings.language);
                if from != to {
                    let rename = |name: &mut String| {
                        if let Some(n) = translate_team_name(name, from, to) {
                            *name = n;
                        }
                    };
                    self.teams.iter_mut().for_each(|t| rename(&mut t.name));
                    if let Some(toss) = &mut self.toss {
                        toss.names.iter_mut().for_each(rename);
                    }
                }
                let speech_changed = settings.speech_secs != self.settings.speech_secs;
                self.settings = settings;
                if speech_changed {
                    let first_pending = if self.elapsed_ms(now) == 0 {
                        self.current
                    } else {
                        self.current + 1
                    };
                    let secs = self.settings.speech_secs;
                    for t in self.turns.iter_mut().skip(first_pending) {
                        if t.kind == TurnKind::Speech && t.elapsed_ms == 0 {
                            t.duration_secs = secs;
                        }
                    }
                }
            }
            Action::SaveTeam { id, name, speakers } => {
                let name = clean(&name, MAX_NAME, ("Nazwa drużyny", "Team name"))?;
                if name.is_empty() {
                    return Err(Msg::new(
                        "Nazwa drużyny nie może być pusta",
                        "Team name cannot be empty",
                    ));
                }
                if speakers.is_empty() || speakers.len() > MAX_SPEAKERS {
                    return Err(Msg::new(
                        format!("Drużyna: od 1 do {MAX_SPEAKERS} mówców"),
                        format!("Team: 1 to {MAX_SPEAKERS} speakers"),
                    ));
                }
                let speakers = speakers
                    .iter()
                    .map(|s| clean(s, MAX_NAME, ("Imię mówcy", "Speaker name")))
                    .collect::<Result<Vec<_>, _>>()?;
                let Some(id) = id else {
                    if self.teams.len() >= MAX_TEAMS {
                        return Err(Msg::new(
                            format!("Maksymalnie {MAX_TEAMS} drużyn"),
                            format!("At most {MAX_TEAMS} teams"),
                        ));
                    }
                    let id = self.take_id();
                    self.teams.push(Team { id, name, speakers });
                    return Ok(());
                };
                let i = self.team_index(id)?;
                let before = self.shape();
                let resized = self.teams[i].speakers.len() != speakers.len();
                if resized && self.sides.contains(&id) && self.started() {
                    return Err(Msg::new(
                        "Liczby mówców nie można zmienić w trakcie debaty. Najpierw zresetuj przebieg.",
                        "The number of speakers cannot be changed during the debate. Reset the run first.",
                    ));
                }
                self.teams[i] = Team { id, name, speakers };
                if self.shape() != before {
                    self.build_speeches();
                }
            }
            Action::DeleteTeam { id } => {
                let i = self.team_index(id)?;
                if self.sides.contains(&id) {
                    return Err(Msg::new(
                        "Drużyna jest przypisana do stanowiska. Najpierw przypisz inną.",
                        "The team is assigned to a side. Assign another team first.",
                    ));
                }
                self.teams.remove(i);
            }
            Action::AssignTeam { side, team } => {
                check_side(side)?;
                self.team_index(team)?;
                self.require_not_started()?;
                let mut sides = self.sides;
                let other = 1 - side as usize;
                if sides[other] == team {
                    sides.swap(0, 1);
                } else {
                    sides[side as usize] = team;
                }
                self.set_sides(sides);
                self.clear_toss();
                self.sides_decided = false;
            }
            Action::SwapSides => {
                self.require_not_started()?;
                self.set_sides([self.sides[1], self.sides[0]]);
                self.clear_toss();
                self.sides_decided = true;
            }
            Action::DecideSides => {
                self.require_not_started()?;
                self.sides_decided = true;
            }
            Action::StartPrep { secs, start_at } => {
                self.require_not_started()?;
                if !(1..=MAX_PREP_SECS).contains(&secs) {
                    return Err(Msg::new(
                        "Start debaty: od 1 sekundy do doby od teraz",
                        "Debate start: from 1 second to 24 hours from now",
                    ));
                }
                if start_at.as_deref().is_some_and(|t| !is_clock_time(t)) {
                    return Err(Msg::new(
                        "Godzina startu w formacie GG:MM",
                        "Start time in HH:MM format",
                    ));
                }
                self.prep_until = Some(now + u64::from(secs) * 1000);
                self.prep_start_at = start_at;
            }
            Action::StopPrep => {
                self.prep_until = None;
                self.prep_start_at = None;
            }
            Action::CoinToss {
                teams: [a, b],
                first_is_proposition,
            } => {
                self.require_not_started()?;
                if a == b {
                    return Err(Msg::new(
                        "Wybierz dwie różne drużyny",
                        "Choose two different teams",
                    ));
                }
                self.team_index(a)?;
                self.team_index(b)?;
                self.set_sides(if first_is_proposition { [a, b] } else { [b, a] });
                let names = [PROP, OPP].map(|s| self.side_team(s).name.clone());
                let id = self.take_id();
                self.toss = Some(Toss { id, at: now, names });
                self.screen = Screen::Toss;
                self.sides_decided = true;
            }
            Action::DrawSquads {
                count,
                per_team,
                names,
                seed,
            } => {
                self.require_not_started()?;
                if !(1..=MAX_TEAMS).contains(&count) {
                    return Err(Msg::new(
                        format!("Liczba drużyn: od 1 do {MAX_TEAMS}"),
                        format!("Number of teams: 1 to {MAX_TEAMS}"),
                    ));
                }
                if !(1..=MAX_SPEAKERS).contains(&per_team) {
                    return Err(Msg::new(
                        format!("Osób w drużynie: od 1 do {MAX_SPEAKERS}"),
                        format!("People per team: 1 to {MAX_SPEAKERS}"),
                    ));
                }
                let mut names = names
                    .iter()
                    .map(|n| clean(n, MAX_NAME, ("Imię mówcy", "Speaker name")))
                    .filter(|n| n.as_ref().map_or(true, |n| !n.is_empty()))
                    .collect::<Result<Vec<_>, _>>()?;
                let k = count;
                if names.len() < k || names.len() > k * per_team {
                    let max = k * per_team;
                    return Err(Msg::new(
                        format!(
                            "Na {k} drużyn po najwyżej {per_team} osób potrzeba od {k} do {max} osób"
                        ),
                        format!("{k} teams of at most {per_team} people need {k} to {max} people"),
                    ));
                }
                let mut teams: Vec<u64> = self.sides.to_vec();
                teams.extend(
                    self.teams
                        .iter()
                        .map(|t| t.id)
                        .filter(|id| !self.sides.contains(id)),
                );
                teams.truncate(k);
                while teams.len() < k {
                    let lang = self.settings.language;
                    let name = (1..)
                        .map(|n| team_name(lang, n))
                        .find(|n| self.teams.iter().all(|t| &t.name != n))
                        .expect("an unused name exists");
                    let id = self.take_id();
                    self.teams.push(Team {
                        id,
                        name,
                        speakers: Vec::new(),
                    });
                    teams.push(id);
                }
                let picked = teams
                    .iter()
                    .map(|&id| self.team_index(id))
                    .collect::<Result<Vec<_>, _>>()?;
                shuffle(&mut names, seed);
                let before = self.shape();
                for &i in &picked {
                    self.teams[i].speakers.clear();
                }
                for (n, name) in names.into_iter().enumerate() {
                    self.teams[picked[n % k]].speakers.push(name);
                }
                // Scores given before the draw belong to the old squads.
                for side in [PROP, OPP] {
                    if teams.contains(&self.sides[side as usize]) {
                        for j in &mut self.jury.judges {
                            j.card.speakers[side as usize].clear();
                        }
                    }
                }
                if self.shape() != before {
                    self.build_speeches();
                }
            }
            Action::MoveSpeaker { side, from, to } => {
                check_side(side)?;
                let i = self.team_index(self.sides[side as usize])?;
                let len = self.teams[i].speakers.len();
                if from >= len || to >= len {
                    return Err(Msg::new("Nie ma takiego miejsca", "No such position"));
                }
                if let Some(slot) =
                    (from.min(to)..=from.max(to)).find(|&s| self.slot_locked(side, s))
                {
                    let n = slot + 1;
                    return Err(Msg::new(
                        format!("Mówca na miejscu {n} już przemawiał"),
                        format!("The speaker in position {n} has already spoken"),
                    ));
                }
                let speaker = self.teams[i].speakers.remove(from);
                self.teams[i].speakers.insert(to, speaker);
                self.jury.move_slot(side, from, to);
            }
            Action::TransferSpeaker {
                from_team,
                from,
                to_team,
                to,
            } => {
                let src = self.team_index(from_team)?;
                let dst = self.team_index(to_team)?;
                let side_of = |id| self.sides.iter().position(|&s| s == id).map(|s| s as u8);
                let (src_side, dst_side) = (side_of(from_team), side_of(to_team));
                if src == dst && src_side.is_some() {
                    return Err(Msg::new("Nie ma takiego miejsca", "No such position"));
                }
                if src_side.is_some() || dst_side.is_some() {
                    self.require_not_started()?;
                }
                let dst_len = self.teams[dst].speakers.len() - usize::from(src == dst);
                if from >= self.teams[src].speakers.len() || to > dst_len {
                    return Err(Msg::new("Nie ma takiego miejsca", "No such position"));
                }
                if src != dst && self.teams[src].speakers.len() == 1 {
                    return Err(Msg::new(
                        "Drużyna musi mieć co najmniej jednego mówcę",
                        "A team needs at least one speaker",
                    ));
                }
                if src != dst && self.teams[dst].speakers.len() >= MAX_SPEAKERS {
                    return Err(Msg::new(
                        format!("Drużyna może mieć najwyżej {MAX_SPEAKERS} mówców"),
                        format!("A team can have at most {MAX_SPEAKERS} speakers"),
                    ));
                }
                let before = self.shape();
                let speaker = self.teams[src].speakers.remove(from);
                self.teams[dst].speakers.insert(to, speaker);
                self.jury
                    .transfer_slot(src_side.map(|s| (s, from)), dst_side.map(|s| (s, to)));
                if self.shape() != before {
                    self.build_speeches();
                }
            }
            Action::Start => {
                if self.running_since.is_none() {
                    self.running_since = Some(now);
                    self.prep_until = None;
                    self.prep_start_at = None;
                    if self.screen == Screen::Lobby {
                        self.screen = Screen::Speech;
                    }
                }
            }
            Action::Pause => {
                if self.running_since.is_some() {
                    self.stop(now);
                }
            }
            Action::AddTime { secs } => {
                if !(-600..=600).contains(&secs) {
                    return Err(Msg::new(
                        "Korekta czasu: maksymalnie 10 minut",
                        "Time adjustment: at most 10 minutes",
                    ));
                }
                let elapsed = self.elapsed_ms(now) as i64 - i64::from(secs) * 1000;
                self.turns[self.current].elapsed_ms = elapsed.max(0) as u64;
                if self.running_since.is_some() {
                    self.running_since = Some(now);
                }
            }
            Action::ResetTimer => {
                self.turns[self.current].elapsed_ms = 0;
                self.turns[self.current].pois = 0;
                if self.running_since.is_some() {
                    self.running_since = Some(now);
                }
                self.poi = None;
            }
            Action::Goto { index } => {
                if index >= self.turns.len() {
                    return Err(no_turn());
                }
                if index != self.current {
                    self.goto(index, now);
                }
            }
            Action::Insert {
                kind,
                side,
                speaker,
            } => {
                if self.turns.len() >= MAX_TURNS {
                    return Err(Msg::new(
                        format!("Maksymalnie {MAX_TURNS} wystąpień"),
                        format!("At most {MAX_TURNS} turns"),
                    ));
                }
                let speaker = clean(&speaker, MAX_NAME, ("Imię", "Name"))?;
                let duration_secs = match kind {
                    TurnKind::Speech => {
                        return Err(Msg::new(
                            "Mowy wynikają ze składów drużyn",
                            "Speeches follow from the team lineups",
                        ));
                    }
                    TurnKind::AdVocem => self.settings.ad_vocem_secs,
                    TurnKind::Reply => self.settings.reply_secs,
                    TurnKind::Floor => self.settings.floor_secs,
                };
                match (kind, side) {
                    (TurnKind::Floor, None) => {}
                    (_, Some(s)) => check_side(s)?,
                    (_, None) => return Err(Msg::new("Wybierz stronę", "Choose a side")),
                }
                if kind == TurnKind::AdVocem {
                    let limit = self.settings.ad_vocem_limit;
                    let s = side.unwrap_or(PROP);
                    if limit > 0 && self.ad_vocem_count(s) >= limit {
                        let team = &self.side_team(s).name;
                        return Err(Msg::new(
                            format!("{team} wykorzystała już limit ad vocem ({limit})"),
                            format!("{team} has already used its ad vocem limit ({limit})"),
                        ));
                    }
                }
                // Moving to the next speaker before the request came in is common:
                // an untouched current turn means the request belongs before it.
                let untouched = self.current > 0
                    && self.running_since.is_none()
                    && self.turns[self.current].elapsed_ms == 0;
                let at = if untouched {
                    self.current
                } else {
                    self.current + 1
                };
                let id = self.take_id();
                self.turns.insert(
                    at,
                    Turn {
                        id,
                        kind,
                        side,
                        slot: None,
                        speaker,
                        duration_secs,
                        elapsed_ms: 0,
                        pois: 0,
                    },
                );
                self.stop(now);
                self.current = at;
            }
            Action::RemoveTurn { id } => {
                let index = self
                    .turns
                    .iter()
                    .position(|t| t.id == id)
                    .ok_or_else(no_turn)?;
                if self.turns[index].kind == TurnKind::Speech {
                    return Err(Msg::new(
                        "Mów nie można usuwać, zmień skład drużyny",
                        "Speeches cannot be removed; change the team lineup",
                    ));
                }
                if index == self.current && self.running_since.is_some() {
                    return Err(Msg::new("Najpierw zatrzymaj czas", "Stop the timer first"));
                }
                if index == self.current {
                    self.poi = None;
                }
                self.turns.remove(index);
                if index < self.current || self.current >= self.turns.len() {
                    self.current = self.current.saturating_sub(1);
                }
            }
            Action::SetDuration { id, secs } => {
                check_secs(secs, 10, ("Czas wystąpienia", "Turn time"))?;
                let turn = self
                    .turns
                    .iter_mut()
                    .find(|t| t.id == id)
                    .ok_or_else(no_turn)?;
                if turn.kind == TurnKind::Speech && self.settings.protected_secs * 2 >= secs {
                    return Err(Msg::new(
                        "Mowa musi być dłuższa niż dwa okresy czasu chronionego",
                        "A speech must be longer than two periods of protected time",
                    ));
                }
                turn.duration_secs = secs;
            }
            Action::PoiStart { by } => {
                let by = clean(&by, MAX_NAME, ("Imię", "Name"))?;
                let turn = &self.turns[self.current];
                if turn.kind != TurnKind::Speech {
                    return Err(Msg::new(
                        "Informacje zgłasza się tylko w trakcie mowy",
                        "Points of information can only be offered during a speech",
                    ));
                }
                if self.running_since.is_none() {
                    return Err(Msg::new(
                        "Czas mowy nie biegnie",
                        "The speech timer is not running",
                    ));
                }
                let elapsed = self.elapsed_ms(now);
                let p = u64::from(self.settings.protected_secs) * 1000;
                let d = u64::from(turn.duration_secs) * 1000;
                if elapsed < p || elapsed + p > d {
                    return Err(Msg::new(
                        "Trwa czas chroniony",
                        "Protected time is in effect",
                    ));
                }
                self.turns[self.current].pois += 1;
                self.poi = Some(Poi {
                    by,
                    started_at: now,
                });
            }
            Action::PoiEnd => self.poi = None,
            Action::SetScreen { screen } => self.screen = screen,
            Action::SetVotes { phase, tally } => {
                if let Some(t) = tally
                    && t.yes.max(t.no).max(t.abstain) > MAX_VOTES
                {
                    return Err(Msg::new("Za dużo głosów", "Too many votes"));
                }
                match phase {
                    VotePhase::Before => self.votes.before = tally,
                    VotePhase::After => self.votes.after = tally,
                }
            }
            Action::SetVerdict { verdict } => self.verdict = verdict,
            Action::ResetDebate => {
                self.votes = Votes::default();
                self.verdict = None;
                self.screen = Screen::Lobby;
                self.toss = None;
                self.jury.clear_scores();
                self.build_speeches();
            }
            Action::SetJuryMode { mode } => self.jury.mode = mode,
            Action::SaveJudge { id, name } => {
                let name = clean(&name, MAX_NAME, ("Imię sędziego", "Judge name"))?;
                if name.is_empty() {
                    return Err(Msg::new(
                        "Imię sędziego nie może być puste",
                        "Judge name cannot be empty",
                    ));
                }
                match id {
                    Some(id) => self.judge_mut(id)?.name = name,
                    None => {
                        if self.jury.judges.len() >= MAX_JUDGES {
                            return Err(Msg::new(
                                format!("Maksymalnie {MAX_JUDGES} sędziów"),
                                format!("At most {MAX_JUDGES} judges"),
                            ));
                        }
                        let id = self.take_id();
                        self.jury.judges.push(Judge {
                            id,
                            name,
                            card: Card::default(),
                        });
                    }
                }
            }
            Action::DeleteJudge { id } => {
                self.judge_mut(id)?;
                self.jury.judges.retain(|j| j.id != id);
            }
            Action::ScoreSpeaker {
                judge,
                side,
                slot,
                category,
                value,
            } => {
                check_side(side)?;
                if slot >= self.shape()[side as usize] || category >= SPEAKER_CATEGORIES {
                    return Err(no_field());
                }
                check_score(value, SPEAKER_MAX)?;
                let slots = &mut self.judge_mut(judge)?.card.speakers[side as usize];
                if slots.len() <= slot {
                    slots.resize(slot + 1, [None; SPEAKER_CATEGORIES]);
                }
                slots[slot][category] = value;
            }
            Action::ScoreTeam {
                judge,
                side,
                category,
                value,
            } => {
                check_side(side)?;
                if category >= TEAM_CATEGORIES {
                    return Err(no_field());
                }
                check_score(value, TEAM_MAX)?;
                self.judge_mut(judge)?.card.team[side as usize][category] = value;
            }
            Action::SetJudgeWinner { judge, side } => {
                if let Some(s) = side {
                    check_side(s)?;
                }
                self.judge_mut(judge)?.card.winner = side;
            }
        }
        Ok(())
    }
}

fn no_turn() -> Msg {
    Msg::new("Nie ma takiego wystąpienia", "No such turn")
}

fn no_field() -> Msg {
    Msg::new("Nie ma takiej rubryki", "No such score field")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn act(d: &mut Debate, a: Action, now: u64) {
        d.apply(a, now).unwrap();
    }

    #[test]
    fn default_order_alternates_sides() {
        let d = Debate::default();
        let order: Vec<_> = d.turns.iter().map(|t| (t.side, t.slot)).collect();
        assert_eq!(order.len(), 8);
        assert_eq!(order[0], (Some(PROP), Some(0)));
        assert_eq!(order[1], (Some(OPP), Some(0)));
        assert_eq!(order[7], (Some(OPP), Some(3)));
    }

    #[test]
    fn timer_folds_on_pause_and_navigation() {
        let mut d = Debate::default();
        act(&mut d, Action::Start, 1_000);
        assert_eq!(d.screen, Screen::Speech);
        assert_eq!(d.elapsed_ms(4_000), 3_000);
        act(&mut d, Action::Pause, 5_000);
        assert_eq!(d.elapsed_ms(99_000), 4_000);
        act(&mut d, Action::Start, 10_000);
        act(&mut d, Action::Goto { index: 1 }, 11_000);
        assert_eq!(d.turns[0].elapsed_ms, 5_000);
        assert!(d.running_since.is_none());
        act(&mut d, Action::Goto { index: 0 }, 12_000);
        assert_eq!(d.elapsed_ms(12_000), 5_000);
    }

    #[test]
    fn add_time_clamps_and_rebases_running_clock() {
        let mut d = Debate::default();
        act(&mut d, Action::Start, 0);
        act(&mut d, Action::AddTime { secs: 10 }, 4_000);
        assert_eq!(d.elapsed_ms(4_000), 0);
        act(&mut d, Action::AddTime { secs: -20 }, 5_000);
        assert_eq!(d.elapsed_ms(6_000), 22_000);
    }

    #[test]
    fn failed_action_leaves_state_untouched() {
        let mut d = Debate::default();
        let before = d.clone();
        assert!(d.apply(Action::Goto { index: 99 }, 0).is_err());
        assert!(d.apply(Action::PoiStart { by: "X".into() }, 0).is_err());
        assert_eq!(d, before);
    }

    #[test]
    fn poi_respects_protected_time() {
        let mut d = Debate::default();
        act(&mut d, Action::Start, 0);
        assert!(
            d.apply(Action::PoiStart { by: "A".into() }, 29_999)
                .is_err()
        );
        act(&mut d, Action::PoiStart { by: "A".into() }, 30_000);
        assert_eq!(d.turns[0].pois, 1);
        assert!(
            d.apply(Action::PoiStart { by: "A".into() }, 210_001)
                .is_err()
        );
        act(&mut d, Action::Pause, 60_000);
        assert!(d.poi.is_none());
    }

    #[test]
    fn ad_vocem_goes_before_untouched_next_speaker() {
        let mut d = Debate::default();
        act(&mut d, Action::Start, 0);
        act(&mut d, Action::Goto { index: 1 }, 240_000);
        let ins = Action::Insert {
            kind: TurnKind::AdVocem,
            side: Some(OPP),
            speaker: "Ola".into(),
        };
        act(&mut d, ins, 241_000);
        assert_eq!(d.current, 1);
        assert_eq!(d.turns[1].kind, TurnKind::AdVocem);
        assert_eq!(d.turns[2].slot, Some(0));
        assert_eq!(d.turns[2].side, Some(OPP));

        // While a turn is in progress the insertion lands after it.
        act(&mut d, Action::Start, 242_000);
        let reply = Action::Insert {
            kind: TurnKind::Reply,
            side: Some(PROP),
            speaker: "Jan".into(),
        };
        act(&mut d, reply, 250_000);
        assert_eq!(d.current, 2);
        assert_eq!(d.turns[1].elapsed_ms, 8_000);
    }

    #[test]
    fn ad_vocem_limit_is_enforced_per_side() {
        let mut d = Debate::default();
        d.settings.ad_vocem_limit = 1;
        let av = |side| Action::Insert {
            kind: TurnKind::AdVocem,
            side: Some(side),
            speaker: String::new(),
        };
        act(&mut d, av(OPP), 0);
        assert!(d.apply(av(OPP), 0).is_err());
        act(&mut d, av(PROP), 0);
    }

    #[test]
    fn remove_inserted_turn_keeps_current_pointing_at_same_turn() {
        let mut d = Debate::default();
        let floor = Action::Insert {
            kind: TurnKind::Floor,
            side: None,
            speaker: String::new(),
        };
        act(&mut d, floor, 0);
        let id = d.turns[1].id;
        act(&mut d, Action::Goto { index: 3 }, 0);
        let current_id = d.turns[3].id;
        act(&mut d, Action::RemoveTurn { id }, 0);
        assert_eq!(d.turns[d.current].id, current_id);
        assert!(
            d.apply(Action::RemoveTurn { id: d.turns[0].id }, 0)
                .is_err()
        );
    }

    #[test]
    fn removing_last_turn_while_current_clamps_index() {
        let mut d = Debate::default();
        act(&mut d, Action::Goto { index: 7 }, 0);
        act(&mut d, Action::Start, 0);
        let floor = Action::Insert {
            kind: TurnKind::Floor,
            side: None,
            speaker: String::new(),
        };
        act(&mut d, floor, 1_000);
        assert_eq!(d.current, 8);
        let id = d.turns[8].id;
        act(&mut d, Action::RemoveTurn { id }, 2_000);
        assert_eq!(d.current, 7);
    }

    fn save(id: u64, speakers: &[&str]) -> Action {
        Action::SaveTeam {
            id: Some(id),
            name: format!("Drużyna {id}"),
            speakers: speakers.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn team_edit_blocks_shape_change_after_start_but_allows_renames() {
        let mut d = Debate::default();
        act(&mut d, Action::Start, 0);
        act(&mut d, save(1, &["  Anna  ", "", "", ""]), 1_000);
        assert_eq!(d.side_team(PROP).speakers[0], "Anna");
        assert!(d.running_since.is_some());
        assert!(d.apply(save(1, &["A", "B", "C", "D", "E"]), 2_000).is_err());
    }

    #[test]
    fn resizing_assigned_team_rebuilds_order() {
        let mut d = Debate::default();
        act(&mut d, save(2, &["X", "Y"]), 0);
        assert_eq!(d.turns.len(), 6);
        assert_eq!(d.turns[5].side, Some(PROP));
        assert!(d.is_consistent());
    }

    #[test]
    fn speech_time_change_only_touches_pending_speeches() {
        let mut d = Debate::default();
        act(&mut d, Action::Start, 0);
        let settings = Settings {
            speech_secs: 300,
            ..d.settings.clone()
        };
        let cfg = Action::Configure {
            motion: String::new(),
            settings,
        };
        act(&mut d, cfg, 5_000);
        assert_eq!(d.turns[0].duration_secs, 240);
        assert_eq!(d.turns[1].duration_secs, 300);
    }

    #[test]
    fn configure_and_save_team_validate_input() {
        let mut d = Debate::default();
        let bad = Settings {
            protected_secs: 120,
            ..Settings::default()
        };
        let cfg = Action::Configure {
            motion: String::new(),
            settings: bad,
        };
        assert!(d.apply(cfg, 0).is_err());
        assert!(d.apply(save(2, &[]), 0).is_err());
        let blank = Action::SaveTeam {
            id: None,
            name: "  ".into(),
            speakers: vec![String::new()],
        };
        assert!(d.apply(blank, 0).is_err());
    }

    fn add_team(d: &mut Debate, name: &str) -> u64 {
        let a = Action::SaveTeam {
            id: None,
            name: name.into(),
            speakers: vec![String::new(); 3],
        };
        act(d, a, 0);
        d.teams.last().unwrap().id
    }

    #[test]
    fn draw_squads_deals_everyone_once_and_evenly() {
        let mut d = Debate::default();
        let names: Vec<String> = (1..=9).map(|i| format!("Osoba {i}")).collect();
        let draw = |seed, names: Vec<String>| Action::DrawSquads {
            count: 2,
            per_team: MAX_SPEAKERS,
            names,
            seed,
        };
        act(&mut d, draw(1, names.clone()), 0);
        let squads = [PROP, OPP].map(|s| d.side_team(s).speakers.clone());
        assert_eq!(d.shape(), [5, 4]);
        let mut dealt = squads.concat();
        dealt.sort();
        let mut want = names.clone();
        want.sort();
        assert_eq!(dealt, want);
        assert_eq!(d.turns.len(), 9);
        act(&mut d, draw(2, names.clone()), 0);
        assert_ne!(
            d.side_team(PROP).speakers,
            squads[0],
            "another seed, another draw"
        );
        assert!(d.apply(draw(3, vec!["Sam".into()]), 0).is_err());
        let blank = vec!["  ".into(), "A".into(), "B".into()];
        act(&mut d, draw(3, blank), 0);
        assert_eq!(d.shape(), [1, 1]);
        act(&mut d, Action::Start, 1_000);
        assert!(d.apply(draw(4, names), 2_000).is_err());
    }

    #[test]
    fn draw_squads_creates_missing_teams_and_caps_their_size() {
        let mut d = Debate::default();
        let c = add_team(&mut d, "C");
        let names: Vec<String> = (1..=11).map(|i| format!("Osoba {i}")).collect();
        let draw = |count, per_team| Action::DrawSquads {
            count,
            per_team,
            names: names.clone(),
            seed: 5,
        };
        assert!(
            d.apply(draw(3, 3), 0).is_err(),
            "11 people do not fit in 3 teams of 3"
        );
        assert!(d.apply(draw(12, 3), 0).is_err(), "fewer people than teams");
        assert!(d.apply(draw(4, 7), 0).is_err(), "above the speaker limit");
        act(&mut d, draw(4, 3), 0);
        assert_eq!(d.teams.len(), 4);
        assert_eq!(d.teams[2].id, c, "existing teams are used before new ones");
        assert_eq!(d.teams[3].name, "Drużyna C");
        let sizes: Vec<usize> = d.teams.iter().map(|t| t.speakers.len()).collect();
        assert_eq!(sizes, [3, 3, 3, 2]);
        act(&mut d, draw(2, 6), 0);
        assert_eq!(d.teams.len(), 4, "a smaller draw leaves other teams alone");
        assert_eq!(d.shape(), [6, 5]);
    }

    #[test]
    fn prep_counts_down_and_ends_with_the_first_speech() {
        let mut d = Debate::default();
        assert!(
            d.apply(
                Action::StartPrep {
                    secs: 0,
                    start_at: None
                },
                0
            )
            .is_err()
        );
        assert!(
            d.apply(
                Action::StartPrep {
                    secs: 60,
                    start_at: Some("25:00".into())
                },
                0
            )
            .is_err()
        );
        act(
            &mut d,
            Action::StartPrep {
                secs: 600,
                start_at: Some("16:00".into()),
            },
            1_000,
        );
        assert_eq!(d.prep_start_at.as_deref(), Some("16:00"));
        assert_eq!(d.live(61_000).prep_left_ms, Some(540_000));
        assert_eq!(d.live(700_000).prep_left_ms, Some(0));
        act(&mut d, Action::Start, 2_000);
        assert_eq!((d.prep_until, d.prep_start_at.clone()), (None, None));
        assert!(
            d.apply(
                Action::StartPrep {
                    secs: 60,
                    start_at: None
                },
                3_000
            )
            .is_err()
        );
    }

    #[test]
    fn sides_are_undecided_until_toss_or_operator() {
        let mut d = Debate::default();
        assert!(!d.sides_decided);
        act(&mut d, Action::DecideSides, 0);
        assert!(d.sides_decided);
        let c = add_team(&mut d, "C");
        act(&mut d, Action::AssignTeam { side: OPP, team: c }, 0);
        assert!(!d.sides_decided, "a new pairing needs a new decision");
        act(&mut d, Action::SwapSides, 0);
        assert!(d.sides_decided);
        act(&mut d, Action::AssignTeam { side: OPP, team: 2 }, 0);
        act(
            &mut d,
            Action::CoinToss {
                teams: [1, c],
                first_is_proposition: true,
            },
            0,
        );
        assert!(d.sides_decided);
    }

    #[test]
    fn coin_toss_assigns_sides_and_shows_screen() {
        let mut d = Debate::default();
        let c = add_team(&mut d, "C");
        let toss = |first| Action::CoinToss {
            teams: [1, c],
            first_is_proposition: first,
        };
        act(&mut d, toss(false), 7_000);
        assert_eq!(d.sides, [c, 1]);
        assert_eq!(d.screen, Screen::Toss);
        let t = d.toss.clone().unwrap();
        assert_eq!(t.names, ["C".to_string(), "Drużyna A".into()]);
        assert_eq!(d.live(9_000).toss_age_ms, Some(2_000));
        assert_eq!(d.turns.len(), 7);
        assert!(d.is_consistent());

        act(&mut d, toss(true), 8_000);
        assert_eq!(d.sides, [1, c]);
        assert!(
            d.apply(
                Action::CoinToss {
                    teams: [c, c],
                    first_is_proposition: true
                },
                0
            )
            .is_err()
        );

        act(&mut d, Action::SwapSides, 9_000);
        assert!(d.toss.is_none());
        assert_eq!(d.screen, Screen::Lobby);

        act(&mut d, Action::Start, 10_000);
        assert!(d.apply(toss(true), 11_000).is_err());
        assert!(d.apply(Action::SwapSides, 11_000).is_err());
    }

    #[test]
    fn assign_team_from_other_side_swaps() {
        let mut d = Debate::default();
        act(
            &mut d,
            Action::AssignTeam {
                side: PROP,
                team: 2,
            },
            0,
        );
        assert_eq!(d.sides, [2, 1]);
        let c = add_team(&mut d, "C");
        act(&mut d, Action::AssignTeam { side: OPP, team: c }, 0);
        assert_eq!(d.sides, [2, c]);
        assert!(d.apply(Action::AssignTeam { side: 2, team: 1 }, 0).is_err());
        assert!(
            d.apply(
                Action::AssignTeam {
                    side: OPP,
                    team: 99
                },
                0
            )
            .is_err()
        );
    }

    #[test]
    fn assigned_team_cannot_be_deleted() {
        let mut d = Debate::default();
        assert!(d.apply(Action::DeleteTeam { id: 1 }, 0).is_err());
        let c = add_team(&mut d, "C");
        act(&mut d, Action::DeleteTeam { id: c }, 0);
        assert_eq!(d.teams.len(), 2);
    }

    #[test]
    fn move_speaker_reorders_only_unspoken_slots() {
        let mut d = Debate::default();
        act(&mut d, save(1, &["A", "B", "C", "D"]), 0);
        act(
            &mut d,
            Action::MoveSpeaker {
                side: PROP,
                from: 3,
                to: 0,
            },
            0,
        );
        assert_eq!(d.side_team(PROP).speakers, ["D", "A", "B", "C"]);

        act(&mut d, Action::Start, 0);
        let mv = |from, to| Action::MoveSpeaker {
            side: PROP,
            from,
            to,
        };
        assert!(d.apply(mv(0, 1), 1_000).is_err());
        act(&mut d, Action::Goto { index: 2 }, 5_000);
        // Slot 0 has spoken, slot 1 (current, paused, untouched) is still free.
        assert!(d.apply(mv(2, 0), 6_000).is_err());
        act(&mut d, mv(3, 1), 6_000);
        assert_eq!(d.side_team(PROP).speakers, ["D", "C", "A", "B"]);
        assert!(d.apply(mv(1, 9), 6_000).is_err());
    }

    #[test]
    fn transfer_speaker_moves_between_any_teams() {
        let mut d = Debate::default();
        act(&mut d, save(1, &["A", "B"]), 0);
        let [prop, opp] = d.sides;
        let t = |from_team, from, to_team, to| Action::TransferSpeaker {
            from_team,
            from,
            to_team,
            to,
        };
        act(&mut d, t(prop, 0, opp, 1), 0);
        assert_eq!(d.side_team(PROP).speakers, ["B"]);
        assert_eq!(d.side_team(OPP).speakers.len(), 5);
        assert_eq!(d.side_team(OPP).speakers[1], "A");
        assert_eq!(d.turns.len(), 6);
        assert!(d.is_consistent());
        assert!(
            d.apply(t(prop, 0, opp, 0), 0).is_err(),
            "last speaker stays"
        );
        assert!(
            d.apply(t(opp, 0, opp, 1), 0).is_err(),
            "side order goes through moveSpeaker"
        );
        act(&mut d, t(opp, 4, prop, 0), 0);
        assert!(d.apply(t(prop, 0, opp, 6), 0).is_err());
        assert_eq!(d.sides, [prop, opp]);

        act(
            &mut d,
            Action::SaveTeam {
                id: None,
                name: "C".into(),
                speakers: vec!["X".into(), "Y".into()],
            },
            0,
        );
        let bench = d.teams.last().unwrap().id;
        act(&mut d, t(bench, 0, bench, 1), 0);
        assert_eq!(d.teams.last().unwrap().speakers, ["Y", "X"]);
        act(&mut d, t(bench, 1, prop, 2), 0);
        assert_eq!(d.side_team(PROP).speakers.len(), 3);
        assert_eq!(d.turns.len(), 7);
        assert!(d.is_consistent());

        act(&mut d, Action::Start, 0);
        assert!(d.apply(t(opp, 0, bench, 0), 1_000).is_err());
        act(
            &mut d,
            Action::SaveTeam {
                id: None,
                name: "D".into(),
                speakers: vec!["P".into(), "Q".into()],
            },
            1_000,
        );
        let other = d.teams.last().unwrap().id;
        act(&mut d, t(other, 0, bench, 1), 1_000);
        assert_eq!(d.teams[d.team_index(bench).unwrap()].speakers, ["Y", "P"]);
    }

    #[test]
    fn consistency_catches_broken_files() {
        let mut d = Debate::default();
        assert!(d.is_consistent());
        d.sides = [1, 1];
        assert!(!d.is_consistent());
        let mut d = Debate::default();
        d.sides[1] = 42;
        assert!(!d.is_consistent());
        let mut d = Debate::default();
        d.teams[0].speakers.truncate(2);
        assert!(!d.is_consistent());
    }

    #[test]
    fn language_sets_and_translates_default_team_names() {
        let mut d = Debate::new(Lang::En);
        assert_eq!(d.side_team(PROP).name, "Team A");
        let names: Vec<String> = (1..=3).map(|i| format!("P{i}")).collect();
        let draw = Action::DrawSquads {
            count: 3,
            per_team: 1,
            names,
            seed: 1,
        };
        act(&mut d, draw, 0);
        assert_eq!(d.teams[2].name, "Team C");
        d.teams[1].name = "Lions".into();
        d.teams.push(Team {
            id: 50,
            name: "Team 27".into(),
            speakers: vec![String::new()],
        });
        d.teams.push(Team {
            id: 51,
            name: "Team Rocket".into(),
            speakers: vec![String::new()],
        });
        let lang = |language| Action::Configure {
            motion: String::new(),
            settings: Settings {
                language,
                ..Settings::default()
            },
        };
        act(&mut d, lang(Lang::Pl), 0);
        let names: Vec<&str> = d.teams.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Drużyna A",
                "Lions",
                "Drużyna C",
                "Drużyna 27",
                "Team Rocket"
            ]
        );
        assert_eq!(d.settings.language, Lang::Pl);
        let json = serde_json::to_value(&d.settings).unwrap();
        assert_eq!(json["language"], "pl");
        act(&mut d, lang(Lang::En), 0);
        assert_eq!(d.teams[0].name, "Team A");
    }

    #[test]
    fn settings_without_language_load_as_polish() {
        let mut json = serde_json::to_value(Settings::default()).unwrap();
        json.as_object_mut().unwrap().remove("language");
        let s: Settings = serde_json::from_value(json).unwrap();
        assert_eq!(s.language, Lang::Pl);
    }

    #[test]
    fn errors_come_in_both_languages() {
        let mut d = Debate::default();
        let err = d.apply(Action::Goto { index: 99 }, 0).unwrap_err();
        assert_eq!(err, Msg::new("Nie ma takiego wystąpienia", "No such turn"));
        let err = d.apply(Action::DeleteJudge { id: 999 }, 0).unwrap_err();
        assert_eq!(err.en, "No such judge");
        let long = "x".repeat(MAX_MOTION + 1);
        let cfg = Action::Configure {
            motion: long,
            settings: Settings::default(),
        };
        let err = d.apply(cfg, 0).unwrap_err();
        assert_eq!(err.pl, "Teza: maksymalnie 300 znaków");
        assert_eq!(err.en, "Motion: at most 300 characters");
    }

    #[test]
    fn actions_deserialize_from_client_json() {
        let a: Action = serde_json::from_str(r#"{"type":"addTime","secs":-10}"#).unwrap();
        assert!(matches!(a, Action::AddTime { secs: -10 }));
        let a: Action =
            serde_json::from_str(r#"{"type":"insert","kind":"adVocem","side":1,"speaker":"X"}"#)
                .unwrap();
        assert!(matches!(
            a,
            Action::Insert {
                kind: TurnKind::AdVocem,
                ..
            }
        ));
        let a: Action = serde_json::from_str(
            r#"{"type":"setVotes","phase":"after","tally":{"yes":1,"no":2,"abstain":0}}"#,
        )
        .unwrap();
        assert!(matches!(
            a,
            Action::SetVotes {
                phase: VotePhase::After,
                ..
            }
        ));
    }

    #[test]
    fn jury_scores_are_validated_and_follow_speakers() {
        let mut d = Debate::default();
        act(
            &mut d,
            serde_json::from_str(r#"{"type":"saveJudge","id":null,"name":" Ewa "}"#).unwrap(),
            0,
        );
        let judge = d.jury.judges[0].id;
        assert_eq!(d.jury.judges[0].name, "Ewa");
        let score = |slot, category, value| Action::ScoreSpeaker {
            judge,
            side: PROP,
            slot,
            category,
            value: Some(value),
        };
        act(&mut d, score(3, 1, 5), 0);
        assert!(d.apply(score(4, 0, 1), 0).is_err());
        assert!(d.apply(score(0, 2, 1), 0).is_err());
        assert!(d.apply(score(0, 0, 6), 0).is_err());
        let team = |value| Action::ScoreTeam {
            judge,
            side: OPP,
            category: 4,
            value,
        };
        act(&mut d, team(Some(10)), 0);
        assert!(d.apply(team(Some(11)), 0).is_err());
        assert!(d.apply(Action::DeleteJudge { id: 999 }, 0).is_err());

        act(
            &mut d,
            Action::MoveSpeaker {
                side: PROP,
                from: 3,
                to: 0,
            },
            0,
        );
        assert_eq!(d.jury.judges[0].card.speakers[0][0], [None, Some(5)]);
        assert!(d.is_consistent());

        act(&mut d, Action::ResetDebate, 0);
        assert_eq!(d.jury.judges[0].card, Card::default());
        assert_eq!(d.jury.judges[0].name, "Ewa");
    }
}
