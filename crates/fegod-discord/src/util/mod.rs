pub mod anthropic;
pub mod github;
pub mod lavalink_events;

/// Hard cap on a `/report` issue title. The AI prompt asks for "under 60
/// characters"; this is the safety net applied to both the AI result and the
/// plain-truncation fallback so the comment, the prompt, and the code agree.
pub const TITLE_MAX_CHARS: usize = 60;

/// Truncate `s` to at most `max` Unicode scalar values (chars), never splitting
/// a multi-byte character.
pub fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}
