//! Activity payloads of the example tool.
//!
//! Payloads are versioned with a `v` tag so old records stay readable when the format
//! changes: add a `V2` variant, never edit `V1`.

use jt_tool_api::ActivityRecord;
use serde::{Deserialize, Serialize};

/// Kind of the record saved when a quiz is finished.
pub const QUIZ_FINISHED: &str = "quiz_finished";

/// Payload of a [`QUIZ_FINISHED`] record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "v")]
pub enum QuizFinished {
    /// First version.
    #[serde(rename = "1")]
    V1 {
        /// Seed of the quiz (lets the teacher regenerate the questions).
        seed: u64,
        /// The student's answers, `None` when left empty.
        answers: Vec<Option<u32>>,
        /// Number of correct answers, computed by the server.
        correct: u32,
    },
}

/// Number of correct answers in a record, if it is a finished quiz.
pub fn correct_answers(record: &ActivityRecord) -> Option<u32> {
    if record.kind != QUIZ_FINISHED {
        return None;
    }
    match serde_json::from_value::<QuizFinished>(record.payload.clone()).ok()? {
        QuizFinished::V1 { correct, .. } => Some(correct),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ExampleTool;
    use jt_core::UserId;
    use jt_tool_api::{Lang, Tool, ToolId};

    fn record(kind: &str, payload: serde_json::Value, at: i64) -> ActivityRecord {
        ActivityRecord {
            id: at,
            user_id: UserId(1),
            tool_id: ToolId::new("example").expect("valid"),
            kind: kind.into(),
            payload,
            score: None,
            duration_ms: None,
            created_at: at,
        }
    }

    #[test]
    fn payload_format_is_stable() {
        let p = QuizFinished::V1 {
            seed: 7,
            answers: vec![Some(3), None],
            correct: 1,
        };
        let json = serde_json::to_value(&p).expect("serialize");
        assert_eq!(
            json,
            serde_json::json!({ "v": "1", "seed": 7, "answers": [3, null], "correct": 1 })
        );
    }

    #[test]
    fn summary_shows_best_score() {
        let ok = |c: u32, at| {
            record(
                QUIZ_FINISHED,
                serde_json::json!({ "v": "1", "seed": 1, "answers": [], "correct": c }),
                at,
            )
        };
        let records = [
            ok(4, 1),
            ok(9, 2),
            record("other", serde_json::json!({}), 3),
            ok(6, 4),
        ];
        let s = ExampleTool.summarize(&records, Lang::Fr);
        assert_eq!(s.headline.as_deref(), Some("meilleur : 9/10"));
        assert_eq!(s.last_activity, Some(4));
        assert_eq!(s.completion, Some(0.9));
        assert_eq!(ExampleTool.summarize(&[], Lang::En).headline, None);
    }
}
