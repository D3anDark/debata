//! Jury scoring. In the vote mode each judge only names the winner; the simple
//! mode scores the five team categories; the advanced mode adds the speakers.
//! In a scoring mode the higher total wins, with the judge's own pick settling
//! a tie or an unfinished card.

use serde::{Deserialize, Serialize};

pub const MAX_JUDGES: usize = 15;
/// Content presentation, role fulfilment.
pub const SPEAKER_CATEGORIES: usize = 2;
pub const SPEAKER_MAX: u8 = 5;
/// Motion interpretation, team coherence, argumentation, rebuttal, questions.
pub const TEAM_CATEGORIES: usize = 5;
pub const TEAM_MAX: u8 = 10;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum JuryMode {
    /// Stored as `basic` before the simple mode existed.
    #[default]
    #[serde(alias = "basic")]
    Vote,
    Simple,
    Advanced,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// Per side, per speaking slot; shorter than the team until filled.
    pub speakers: [Vec<[Option<u8>; SPEAKER_CATEGORIES]>; 2],
    pub team: [[Option<u8>; TEAM_CATEGORIES]; 2],
    pub winner: Option<u8>,
}

impl Card {
    /// Totals per side of the fields `mode` scores, `None` until all are filled.
    pub fn totals(&self, mode: JuryMode, shape: [usize; 2]) -> Option<[u32; 2]> {
        if mode == JuryMode::Vote {
            return None;
        }
        let mut out = [0u32; 2];
        for side in 0..2 {
            if mode == JuryMode::Advanced {
                for slot in self.speakers[side].get(..shape[side])? {
                    for v in slot {
                        out[side] += u32::from((*v)?);
                    }
                }
            }
            for v in self.team[side] {
                out[side] += u32::from(v?);
            }
        }
        Some(out)
    }

    pub fn winner(&self, mode: JuryMode, shape: [usize; 2]) -> Option<u8> {
        if let Some([p, o]) = self.totals(mode, shape)
            && p != o
        {
            return Some(if p > o { 0 } else { 1 });
        }
        self.winner
    }

    fn is_valid(&self, max_speakers: usize) -> bool {
        self.winner.is_none_or(|w| w <= 1)
            && self.speakers.iter().all(|s| {
                s.len() <= max_speakers && s.iter().flatten().flatten().all(|&v| v <= SPEAKER_MAX)
            })
            && self.team.iter().flatten().flatten().all(|&v| v <= TEAM_MAX)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Judge {
    pub id: u64,
    pub name: String,
    pub card: Card,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Jury {
    pub mode: JuryMode,
    pub judges: Vec<Judge>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JudgeResult {
    pub id: u64,
    pub name: String,
    pub winner: Option<u8>,
    /// Scoring modes with a complete card only.
    pub totals: Option<[u32; 2]>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JuryResult {
    pub mode: JuryMode,
    pub judges: Vec<JudgeResult>,
    /// Judges naming each side the winner.
    pub votes: [u32; 2],
    /// Average totals over complete cards, scoring modes only.
    pub points: Option<[f64; 2]>,
}

impl Jury {
    pub fn result(&self, shape: [usize; 2]) -> JuryResult {
        let judges: Vec<_> = self
            .judges
            .iter()
            .map(|j| JudgeResult {
                id: j.id,
                name: j.name.clone(),
                winner: j.card.winner(self.mode, shape),
                totals: j.card.totals(self.mode, shape),
            })
            .collect();
        let mut votes = [0; 2];
        for w in judges.iter().filter_map(|j| j.winner) {
            votes[w as usize] += 1;
        }
        let complete: Vec<_> = judges.iter().filter_map(|j| j.totals).collect();
        let points = (!complete.is_empty()).then(|| {
            let n = complete.len() as f64;
            [0, 1].map(|s| complete.iter().map(|t| f64::from(t[s])).sum::<f64>() / n)
        });
        JuryResult {
            mode: self.mode,
            judges,
            votes,
            points,
        }
    }

    pub fn judge_mut(&mut self, id: u64) -> Result<&mut Judge, String> {
        self.judges
            .iter_mut()
            .find(|j| j.id == id)
            .ok_or_else(|| "Nie ma takiego sędziego".into())
    }

    pub fn clear_scores(&mut self) {
        for j in &mut self.judges {
            j.card = Card::default();
        }
    }

    /// Keeps each half of every card with its team when sides change; a side
    /// whose team is new starts blank.
    pub fn follow_sides(&mut self, old: [u64; 2], new: [u64; 2]) {
        if old == new {
            return;
        }
        let from = new.map(|team| old.iter().position(|&t| t == team));
        for j in &mut self.judges {
            let card = std::mem::take(&mut j.card);
            j.card = Card {
                speakers: from.map(|f| f.map_or_else(Vec::new, |i| card.speakers[i].clone())),
                team: from.map(|f| f.map_or([None; TEAM_CATEGORIES], |i| card.team[i])),
                winner: card
                    .winner
                    .and_then(|w| from.iter().position(|&f| f == Some(w as usize)))
                    .map(|s| s as u8),
            };
        }
    }

    /// Keeps speaker scores with the speaker when the team's order changes.
    pub fn move_slot(&mut self, side: u8, from: usize, to: usize) {
        for j in &mut self.judges {
            let slots = &mut j.card.speakers[side as usize];
            if slots.len() <= from.max(to) {
                slots.resize(from.max(to) + 1, [None; SPEAKER_CATEGORIES]);
            }
            let s = slots.remove(from);
            slots.insert(to, s);
        }
    }

    /// Keeps speaker scores with a speaker who changes teams: `from` and `to`
    /// are (side, slot) when that team is on a side, `None` for the others.
    pub fn transfer_slot(&mut self, from: Option<(u8, usize)>, to: Option<(u8, usize)>) {
        for j in &mut self.judges {
            let slots = &mut j.card.speakers;
            let s = match from {
                Some((side, i)) if i < slots[side as usize].len() => slots[side as usize].remove(i),
                _ => [None; SPEAKER_CATEGORIES],
            };
            if let Some((side, i)) = to {
                let dst = &mut slots[side as usize];
                if dst.len() < i {
                    dst.resize(i, [None; SPEAKER_CATEGORIES]);
                }
                dst.insert(i, s);
            }
        }
    }

    pub fn is_valid(&self, max_name: usize, max_speakers: usize) -> bool {
        self.judges.len() <= MAX_JUDGES
            && self.judges.iter().all(|j| {
                !j.name.is_empty()
                    && j.name.chars().count() <= max_name
                    && j.card.is_valid(max_speakers)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full(p: u8, o: u8) -> Card {
        Card {
            speakers: [vec![[Some(p), Some(p)]; 2], vec![[Some(o), Some(o)]; 2]],
            team: [[Some(10); TEAM_CATEGORIES], [Some(10); TEAM_CATEGORIES]],
            winner: None,
        }
    }

    #[test]
    fn totals_need_a_complete_card() {
        let mut c = full(5, 4);
        assert_eq!(c.totals(JuryMode::Advanced, [2, 2]), Some([70, 66]));
        assert_eq!(c.totals(JuryMode::Advanced, [3, 2]), None);
        assert_eq!(c.totals(JuryMode::Simple, [3, 2]), Some([50, 50]));
        assert_eq!(c.totals(JuryMode::Vote, [2, 2]), None);
        c.team[1][4] = None;
        assert_eq!(c.totals(JuryMode::Advanced, [2, 2]), None);
        assert_eq!(c.totals(JuryMode::Simple, [2, 2]), None);
    }

    #[test]
    fn advanced_winner_follows_points_and_falls_back_to_pick() {
        let mut c = full(3, 4);
        c.winner = Some(0);
        assert_eq!(c.winner(JuryMode::Vote, [2, 2]), Some(0));
        assert_eq!(c.winner(JuryMode::Simple, [2, 2]), Some(0));
        c.team[1][0] = Some(9);
        c.team[0][0] = Some(8);
        assert_eq!(c.winner(JuryMode::Simple, [2, 2]), Some(1));
        assert_eq!(c.winner(JuryMode::Advanced, [2, 2]), Some(1));
        let mut tie = full(4, 4);
        tie.winner = Some(0);
        assert_eq!(tie.winner(JuryMode::Advanced, [2, 2]), Some(0));
    }

    #[test]
    fn result_counts_votes_and_averages_complete_cards() {
        let judge = |id, card| Judge {
            id,
            name: format!("S{id}"),
            card,
        };
        let jury = Jury {
            mode: JuryMode::Advanced,
            judges: vec![
                judge(1, full(5, 4)),
                judge(2, full(3, 5)),
                judge(3, Card::default()),
            ],
        };
        let r = jury.result([2, 2]);
        assert_eq!(r.votes, [1, 1]);
        assert_eq!(r.points, Some([66.0, 68.0]));
        assert_eq!(r.judges[2].winner, None);
    }

    #[test]
    fn old_basic_mode_loads_as_vote() {
        let m: JuryMode = serde_json::from_str("\"basic\"").unwrap();
        assert_eq!(m, JuryMode::Vote);
        assert_eq!(
            serde_json::to_string(&JuryMode::Simple).unwrap(),
            "\"simple\""
        );
    }

    #[test]
    fn swapped_sides_keep_scores_with_their_team() {
        let mut c = full(5, 1);
        c.winner = Some(0);
        let mut jury = Jury {
            mode: JuryMode::Advanced,
            judges: vec![Judge {
                id: 1,
                name: "S".into(),
                card: c,
            }],
        };
        jury.follow_sides([1, 2], [2, 1]);
        let c = &jury.judges[0].card;
        assert_eq!(c.speakers[1][0], [Some(5), Some(5)]);
        assert_eq!(c.winner, Some(1));
        jury.follow_sides([2, 1], [3, 1]);
        let c = &jury.judges[0].card;
        assert!(c.speakers[0].is_empty());
        assert_eq!(c.speakers[1][0], [Some(5), Some(5)]);
        assert_eq!(c.winner, Some(1));
    }
}
