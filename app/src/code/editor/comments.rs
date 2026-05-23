use chrono::{DateTime, Local};
use warpui::{Entity, ModelContext};

use crate::code::editor::line::EditorLineLocation;
use crate::code_review::comments::{
    AttachedReviewComment, AttachedReviewCommentTarget, CommentId, CommentOrigin, LineDiffContent,
    ReviewCommentSelection,
};

#[derive(Debug, Clone)]
pub enum PendingCommentEvent {
    NewPendingComment {
        line: EditorLineLocation,
        selection: Option<ReviewCommentSelection>,
    },
    ReopenPendingComment {
        id: CommentId,
        line: EditorLineLocation,
        selection: Option<ReviewCommentSelection>,
        comment_text: String,
        origin: CommentOrigin,
    },
}

pub enum PendingComment {
    Closed,
    Open { line: EditorLineLocation },
}

pub struct EditorCommentsModel {
    pub pending_comment: PendingComment,
}

impl EditorCommentsModel {
    pub fn new(_ctx: &mut ModelContext<Self>) -> Self {
        Self {
            pending_comment: PendingComment::Closed,
        }
    }
}

impl Entity for EditorCommentsModel {
    type Event = PendingCommentEvent;
}

/// Used solely at the CodeEditorView level, when we don't know
/// the file path, and later converted to a full `AttachedReviewComment`.
#[derive(Clone, Debug)]
pub struct EditorReviewComment {
    pub id: CommentId,
    pub line: EditorLineLocation,
    pub diff_content: LineDiffContent,
    pub selection: Option<ReviewCommentSelection>,
    pub comment_content: String,
    pub last_update_time: DateTime<Local>,
}

impl EditorReviewComment {
    pub(crate) fn new(
        line: EditorLineLocation,
        diff_content: LineDiffContent,
        comment_content: String,
    ) -> Self {
        Self {
            id: CommentId::new(),
            line,
            diff_content,
            selection: None,
            comment_content,
            last_update_time: Local::now(),
        }
    }

    pub(crate) fn new_with_selection(
        line: EditorLineLocation,
        diff_content: LineDiffContent,
        selection: ReviewCommentSelection,
        comment_content: String,
    ) -> Self {
        Self {
            id: CommentId::new(),
            line,
            diff_content,
            selection: Some(selection),
            comment_content,
            last_update_time: Local::now(),
        }
    }

    pub(crate) fn new_with_id(
        id: CommentId,
        line: EditorLineLocation,
        diff_content: LineDiffContent,
        selection: Option<ReviewCommentSelection>,
        comment_content: String,
    ) -> Self {
        Self {
            id,
            line,
            diff_content,
            selection,
            comment_content,
            last_update_time: Local::now(),
        }
    }
}

impl TryFrom<AttachedReviewComment> for EditorReviewComment {
    type Error = ();

    fn try_from(comment: AttachedReviewComment) -> Result<Self, Self::Error> {
        match comment.target {
            AttachedReviewCommentTarget::Line {
                content,
                line,
                selection,
                ..
            } => Ok(EditorReviewComment {
                id: comment.id,
                line,
                diff_content: content,
                selection,
                comment_content: comment.content,
                last_update_time: comment.last_update_time,
            }),
            _ => Err(()),
        }
    }
}
