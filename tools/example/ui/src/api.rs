//! Server functions of the example tool.
//!
//! Each one starts with `require_tool_access`: hiding the tool in the menu is not enough,
//! the server refuses students whose class does not have the tool enabled.

// `#[server]` generates an argument struct per function; its fields cannot carry docs.
#![allow(missing_docs)]

use jt_tool_api::AppError;
use leptos::prelude::*;
use leptos::server_fn::codec::Json;

/// Starts a quiz: returns the seed the browser uses to generate the questions.
#[server]
pub async fn new_quiz() -> Result<u64, AppError> {
    jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    Ok(rand::random())
}

/// Saves a finished quiz and returns the number of correct answers.
///
/// The score is recomputed here from the seed: the browser's own count is never trusted.
#[server(input = Json)]
pub async fn submit_quiz(seed: u64, answers: Vec<Option<u32>>) -> Result<u32, AppError> {
    use crate::records::{QUIZ_FINISHED, QuizFinished};
    use jt_example_engine::{QUESTION_COUNT, generate_quiz, score};

    jt_tool_api::server::require_tool_access(crate::TOOL_ID).await?;
    if answers.len() != QUESTION_COUNT {
        return Err(AppError::Invalid("wrong_answer_count".into()));
    }
    let correct = score(&generate_quiz(seed), &answers) as u32;
    let payload = serde_json::to_value(QuizFinished::V1 {
        seed,
        answers,
        correct,
    })
    .map_err(|e| AppError::Internal(e.to_string()))?;
    jt_tool_api::server::record_activity(
        crate::TOOL_ID,
        jt_tool_api::NewActivity {
            kind: QUIZ_FINISHED.into(),
            payload,
            score: Some(f64::from(correct) / QUESTION_COUNT as f64),
            duration_ms: None,
        },
    )
    .await?;
    Ok(correct)
}
