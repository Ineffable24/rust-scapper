pub fn format_post_path(post_id: u32) -> String {
    format!("/posts/{post_id}")
}

pub fn format_comments_path(post_id: u32) -> String {
    format!("/posts/{post_id}/comments")
}
