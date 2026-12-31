//! A flagged towel clip, stored. [M54 P14] Then Improve's counted strike. [M54 P18]
//!
//! The shapes Dart sees and the calls (the M38 plan's rule 7). [`crate::towel`] holds what they do
//! and why. The sentence is [`feedback::towel_rules::flag_sentence`]. Record does not judge a
//! block, so [`TowelStored`] has no window line and no block result. [`count_towel_strike`] is
//! Improve's prompted walk: it joins a strike already stored to the club's block and judges the
//! tenth.

/// What the clip was judged as (D1). The wire names on the strike are `contacted`, `cleared` and
/// `unclear`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TowelFlag {
    /// The club hit the towel. Inches, when present, are behind the ball.
    Contacted,
    /// The club cleared the towel. Inches, when present, are ahead of the ball.
    Cleared,
    /// The clip could not be judged. It holds no inches.
    Unclear,
}

/// Who set the flag and the inches (D1). Reader and golfer are the same words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TowelSource {
    /// The reader judged the clip.
    Reader,
    /// The golfer set the flag, or stored the clip as unclear until they do.
    Golfer,
}

/// One already-cut clip and the flag to store with it.
///
/// The clip is the recorder's file, H.264 in `tmp/towel/<uuid>.mp4` (P13). It is copied as those
/// bytes. A strike file is already the onset's trim, and this call does not trim it again.
#[derive(Debug, Clone, PartialEq)]
pub struct TowelClipIn {
    /// The data root, `<Documents>/processed/` on the phone.
    pub root: String,
    /// The golfer whose drill this is, a golfer on this phone.
    pub player_id: String,
    /// `ClubId`'s own spelling (`7i`). A club the drill does not offer, the driver or the putter,
    /// is refused (D14).
    pub club: String,
    pub flag: TowelFlag,
    /// Inches from the ball, `+` ahead (D2). Stored only when [`TowelStrike`](contracts::towel::TowelStrike)
    /// accepts them for `flag`: ahead on a clear, behind on a contact, and absent on unclear.
    /// Anything else refuses the call, and nothing is written.
    pub low_point_in: Option<f64>,
    pub source: TowelSource,
    /// The recorder's file, directly under `tmp/towel/`, ending in `.mp4`.
    pub clip_path: String,
    /// When the swing was filmed, RFC 3339 with an offset.
    pub captured_at: String,
    /// When it was stored, RFC 3339 with an offset.
    pub now: String,
}

/// What was stored. The sentence is the flag's, and the inches are the ones the strike kept.
#[derive(Debug, Clone, PartialEq)]
pub struct TowelStored {
    pub strike_id: String,
    /// [`feedback::towel_rules::flag_sentence`] of the stored strike.
    pub sentence: String,
    pub flag: TowelFlag,
    /// The inches the strike kept, absent when the flag stands without a number.
    pub low_point_in: Option<f64>,
}

/// A change to a strike already stored: the flag and the inches, and not a second clip.
///
/// [`rewrite_towel_strike`] replaces that one line. It does not take a clip path, because
/// [`store_towel_clip`] refuses an id the file already holds and would not be called.
#[derive(Debug, Clone, PartialEq)]
pub struct TowelRewrite {
    /// The data root, `<Documents>/processed/` on the phone.
    pub root: String,
    /// The golfer whose drill this is, a golfer on this phone.
    pub player_id: String,
    /// The strike [`TowelStored::strike_id`] named when it was stored.
    pub strike_id: String,
    pub flag: TowelFlag,
    /// Inches from the ball, `+` ahead (D2). The same rule as [`TowelClipIn::low_point_in`]:
    /// ahead on a clear, behind on a contact, and absent on unclear. Anything else refuses the
    /// call, and the line stays as it was.
    pub low_point_in: Option<f64>,
}

/// Store one clip and its flag, and leave the club's ladder where it was (D13).
///
/// The strike is appended and the bytes are written to `clips/<strike_id>.mp4`. A strike id the
/// file already holds is refused before the clip is written, so the clip already there stays.
/// Inches the flag does not allow refuse the call, and then nothing is written.
///
/// `Err` is a refusal or a failure: a time with no offset, a club the drill does not offer, a
/// golfer not on this phone, a phone with no install id, a clip that is not the recorder's file,
/// inches the flag does not allow, or a store that cannot be written.
pub fn store_towel_clip(clip: TowelClipIn) -> Result<TowelStored, String> {
    crate::towel::store(clip)
}

/// Replace the flag and the inches on a strike already stored (D1, D18).
///
/// The line of `edit.strike_id` is rewritten and the sentence is that flag's. The clip file is
/// not written again, and the club's ladder is not moved: a later walk reads the new flag.
/// The golfer is who set it, which is what a change is. An id the file does not hold, or inches
/// the flag does not allow, refuses the call and leaves the line as it was.
pub fn rewrite_towel_strike(edit: TowelRewrite) -> Result<TowelStored, String> {
    crate::towel::rewrite(edit)
}

/// The stored clip, `clips/<strike_id>.mp4`, for playback.
///
/// This is the file [`store_towel_clip`] copied, not the recorder's scratch file, which that call
/// deletes. An id with no clip, or one that is not a file name, is a refusal: there is nothing
/// to play, and no other path is named.
pub fn towel_clip_path(
    root: String,
    player_id: String,
    strike_id: String,
) -> Result<String, String> {
    crate::towel::clip_path(&root, &player_id, &strike_id)
}

/// A strike already stored, counted toward Improve's block. [M54 P18]
///
/// [`store_towel_clip`] leaves the ladder, so the prompted walk stores, the golfer flags the clip
/// on the review, and this call counts the strike as it then stands (D13, D18). Continuous and
/// Record do not call it.
#[derive(Debug, Clone, PartialEq)]
pub struct TowelCountIn {
    /// The data root, `<Documents>/processed/` on the phone.
    pub root: String,
    /// The golfer whose drill this is, a golfer on this phone.
    pub player_id: String,
    /// The strike [`TowelStored::strike_id`] named when it was stored.
    pub strike_id: String,
    /// When it was counted, RFC 3339 with an offset. A judged block's history entry is stamped
    /// with this.
    pub now: String,
}

/// What counting one strike left. The window line is the ladder's, and the block result is a
/// judged ladder block's. A baseline has neither: this drill has no baseline tip (P7).
#[derive(Debug, Clone, PartialEq)]
pub struct TowelCounted {
    pub strike_id: String,
    /// [`feedback::towel_rules::window_line`] of this strike at the club's window, when the club
    /// is on the ladder. Absent in the baseline, which is hit with no window.
    pub window_line: Option<String>,
    /// [`feedback::towel_rules::block_result`] when this strike filled a ladder block of ten.
    /// Absent otherwise, including a judged baseline, which sets the level and has no P7 sentence.
    pub block_result: Option<String>,
}

/// Count a strike already stored toward the club's baseline or block (D12, D13).
///
/// The strike joins the club's block. A club with no entry starts its baseline. At the tenth,
/// a baseline sets the start level by `analysis::towel::start_level` and `level_or_widest`, and a
/// ladder block moves by `judge_block`. The driver and the putter are refused by category. An id
/// the file does not hold, or one already counted, refuses the call and writes nothing.
///
/// `Err` is a refusal or a failure: a time with no offset, a golfer not on this phone, a strike
/// that is not stored, a club the drill does not offer, a strike already counted, or a store that
/// cannot be written.
pub fn count_towel_strike(count: TowelCountIn) -> Result<TowelCounted, String> {
    crate::towel::count(count)
}
