//! Pure helpers for chats that keep running after their panel closes: the transcript a
//! reattaching panel replays, and the events that become VS Code notifications.

use crate::protocol::notice;
use serde_json::{Value, json};
use std::collections::VecDeque;

/// Messages a panel showed since its agent started, so a panel that reattaches can replay them.
#[derive(Default)]
pub struct Transcript {
    messages: VecDeque<String>,
    bytes: usize,
    dropped: bool,
}

impl Transcript {
    /// Cap on the stored bytes; the oldest messages go first.
    pub const MAX_BYTES: usize = 8 * 1024 * 1024;

    /// Stores one message, dropping the oldest ones while the cap is exceeded. The newest
    /// message is always kept, even when it alone is larger than the cap.
    pub fn push(&mut self, message: String) {
        self.bytes += message.len();
        self.messages.push_back(message);
        while self.bytes > Self::MAX_BYTES && self.messages.len() > 1 {
            if let Some(oldest) = self.messages.pop_front() {
                self.bytes -= oldest.len();
                self.dropped = true;
            }
        }
    }

    /// The stored messages in order; when older ones were dropped, first a notice message
    /// (crate::protocol::notice("Older messages of this chat were dropped. Reopen it after the turn for its full history.").to_string()).
    pub fn replay(&self) -> Vec<String> {
        let mut replayed = Vec::with_capacity(self.messages.len() + 1);
        if self.dropped {
            replayed.push(
                notice("Older messages of this chat were dropped. Reopen it after the turn for its full history.")
                    .to_string(),
            );
        }
        replayed.extend(self.messages.iter().cloned());
        replayed
    }

    /// Forgets every message and the dropped flag.
    pub fn clear(&mut self) {
        self.messages.clear();
        self.bytes = 0;
        self.dropped = false;
    }
}

/// What a background chat's message asks of the user, if anything.
#[derive(Debug, PartialEq)]
pub enum BackgroundEvent {
    Finished { reason: String },
    NeedsAnswer { title: String },
}

/// `{"type":"done","reason":r}` → Finished; `{"type":"permission","title":t,...}` → NeedsAnswer; else None.
pub fn background_event(message: &Value) -> Option<BackgroundEvent> {
    match message["type"].as_str()? {
        "done" => Some(BackgroundEvent::Finished {
            reason: message["reason"].as_str()?.to_owned(),
        }),
        "permission" => Some(BackgroundEvent::NeedsAnswer {
            title: message["title"].as_str()?.to_owned(),
        }),
        _ => None,
    }
}

/// Notification text when a background turn ends.
pub fn finished_notice(reason: &str) -> String {
    match reason {
        "end_turn" => "Praxis finished a chat in the background.".to_owned(),
        "cancelled" => "A background Praxis chat was stopped.".to_owned(),
        _ => match reason.strip_prefix("error: ") {
            Some(rest) => format!("A background Praxis chat stopped with an error: {rest}"),
            None => format!("A background Praxis chat ended: {reason}"),
        },
    }
}

/// "A background Praxis chat is waiting for your answer: Allow <title>?"
pub fn answer_notice(title: &str) -> String {
    format!("A background Praxis chat is waiting for your answer: Allow {title}?")
}

/// A session's state as the sidebar shows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SessionDot {
    Running,
    Question,
    Error,
}

/// Question wins (the user must act), then Running, then Error; None when idle and fine.
pub fn session_dot(turn_open: bool, waiting: bool, errored: bool) -> Option<SessionDot> {
    if waiting {
        Some(SessionDot::Question)
    } else if turn_open {
        Some(SessionDot::Running)
    } else if errored {
        Some(SessionDot::Error)
    } else {
        None
    }
}

/// The theme colour id for the dot's codicon.
pub fn dot_color(dot: SessionDot) -> &'static str {
    match dot {
        SessionDot::Running => "charts.green",
        SessionDot::Question => "charts.blue",
        SessionDot::Error => "charts.red",
    }
}

/// Tooltip/description text for the dot.
pub fn dot_label(dot: SessionDot) -> &'static str {
    match dot {
        SessionDot::Running => "Running",
        SessionDot::Question => "Waiting for your answer",
        SessionDot::Error => "Last turn failed",
    }
}

/// The message that replays a prompt sent from the panel: {"type": "turn", "text": prompt}.
pub fn turn_message(prompt: &str) -> Value {
    json!({"type": "turn", "text": prompt})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcript_replays_messages_in_order() {
        let mut transcript = Transcript::default();
        assert!(transcript.replay().is_empty());
        transcript.push("a".to_owned());
        transcript.push("b".to_owned());
        assert_eq!(transcript.replay(), vec!["a", "b"]);
    }

    #[test]
    fn transcript_drops_the_oldest_past_the_cap_and_says_so() {
        let mut transcript = Transcript::default();
        let big = "x".repeat(Transcript::MAX_BYTES / 2 + 1);
        transcript.push(format!("first {big}"));
        transcript.push(format!("second {big}"));
        let replayed = transcript.replay();
        assert_eq!(replayed.len(), 2);
        assert_eq!(
            replayed[0],
            notice("Older messages of this chat were dropped. Reopen it after the turn for its full history.").to_string()
        );
        assert!(replayed[1].starts_with("second "));
    }

    #[test]
    fn a_message_bigger_than_the_cap_is_kept_alone() {
        let mut transcript = Transcript::default();
        transcript.push("small".to_owned());
        let huge = "y".repeat(Transcript::MAX_BYTES + 10);
        transcript.push(huge.clone());
        let replayed = transcript.replay();
        assert_eq!(replayed.len(), 2);
        assert_eq!(replayed[1], huge);
    }

    #[test]
    fn clear_forgets_messages_and_the_drop_notice() {
        let mut transcript = Transcript::default();
        let big = "x".repeat(Transcript::MAX_BYTES / 2 + 1);
        transcript.push(big.clone());
        transcript.push(big);
        transcript.clear();
        assert!(transcript.replay().is_empty());
        transcript.push("again".to_owned());
        assert_eq!(transcript.replay(), vec!["again"]);
    }

    #[test]
    fn done_and_permission_messages_become_events() {
        assert_eq!(
            background_event(&json!({"type": "done", "reason": "end_turn"})),
            Some(BackgroundEvent::Finished {
                reason: "end_turn".to_owned()
            })
        );
        assert_eq!(
            background_event(&json!({"type": "permission", "title": "Bash", "options": []})),
            Some(BackgroundEvent::NeedsAnswer {
                title: "Bash".to_owned()
            })
        );
        assert_eq!(
            background_event(&json!({"type": "text", "text": "hi"})),
            None
        );
    }

    #[test]
    fn finished_notices_name_each_outcome() {
        assert_eq!(
            finished_notice("end_turn"),
            "Praxis finished a chat in the background."
        );
        assert_eq!(
            finished_notice("cancelled"),
            "A background Praxis chat was stopped."
        );
        assert_eq!(
            finished_notice("error: boom"),
            "A background Praxis chat stopped with an error: boom"
        );
        assert_eq!(
            finished_notice("max_tokens"),
            "A background Praxis chat ended: max_tokens"
        );
    }

    #[test]
    fn answer_notice_names_the_tool() {
        assert_eq!(
            answer_notice("Bash"),
            "A background Praxis chat is waiting for your answer: Allow Bash?"
        );
    }

    #[test]
    fn session_dots_follow_the_priority() {
        assert_eq!(session_dot(false, false, false), None);
        assert_eq!(session_dot(true, false, false), Some(SessionDot::Running));
        assert_eq!(session_dot(true, true, true), Some(SessionDot::Question));
        assert_eq!(session_dot(false, true, false), Some(SessionDot::Question));
        assert_eq!(session_dot(false, false, true), Some(SessionDot::Error));
        assert_eq!(session_dot(true, false, true), Some(SessionDot::Running));
    }

    #[test]
    fn dots_have_colours_and_labels() {
        assert_eq!(dot_color(SessionDot::Running), "charts.green");
        assert_eq!(dot_color(SessionDot::Question), "charts.blue");
        assert_eq!(dot_color(SessionDot::Error), "charts.red");
        assert_eq!(dot_label(SessionDot::Running), "Running");
        assert_eq!(dot_label(SessionDot::Question), "Waiting for your answer");
        assert_eq!(dot_label(SessionDot::Error), "Last turn failed");
    }

    #[test]
    fn turn_message_carries_the_prompt() {
        assert_eq!(
            turn_message("fix it"),
            json!({"type": "turn", "text": "fix it"})
        );
    }
}
