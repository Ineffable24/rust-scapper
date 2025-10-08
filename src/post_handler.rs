use std::collections::{BTreeMap, HashMap};
use getset::{Getters, Setters};
use tokio::sync::mpsc::Receiver;
use crate::scrapper::{CommentDto, PostDto};

#[derive(Getters, Setters, Debug)]
struct Stats {

    #[getset(get = "pub", set = "pub")]
    all_comments_avg_len: u32,

    #[getset(get = "pub")]
    post_comments_avg_len: BTreeMap<u32, u32>,

    #[getset(get = "pub")]
    post_count: u32,

    #[getset(get = "pub")]
    comment_count: u32,

    #[getset(get = "pub", set = "pub")]
    most_frequent_comments_word: (String, u32),
}

impl Stats {
    fn new() -> Self {
        Self {
            all_comments_avg_len: 0,
            post_comments_avg_len: BTreeMap::new(),
            post_count: 0,
            comment_count: 0,
            most_frequent_comments_word: (String::new(), 0)
        }
    }

    fn put_post_comments_avg_len(&mut self, post_id: u32, avg_len: u32) {
        self.post_comments_avg_len.insert(post_id, avg_len);
    }

    fn inc_post_count(&mut self) {
        self.post_count += 1;
    }

    fn inc_comment_count(&mut self) {
        self.comment_count += 1;
    }
}

pub struct PostHandler {}

impl PostHandler {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn handle(&self, receiver: Receiver<(PostDto, Vec<CommentDto>)>) {
        let stats = self.collect_stats(receiver).await;
        self.show_stats(stats);
    }

    async fn collect_stats(&self, mut receiver: Receiver<(PostDto, Vec<CommentDto>)>) -> Stats {
        let mut stats = Stats::new();

        let mut total_comments_len = 0;
        let mut word_occurrences = HashMap::new();

        while let Some(data) = receiver.recv().await {
            let (post, comments) = data;
            println!("Received data from channel with post {}", post.id());

            let mut total_post_comments_len = 0;
            comments.iter()
                .for_each(|comment| {
                    total_comments_len += comment.body().len() as u32;
                    total_post_comments_len += comment.body().len() as u32;
                    stats.inc_comment_count();
                });
            stats.put_post_comments_avg_len(*post.id(), total_post_comments_len / comments.len() as u32);
            stats.inc_post_count();
            self.update_word_occurrences(&mut word_occurrences, comments);
        }
        println!("Finished receiving all data from channel. Finishing collecting stats");
        stats.all_comments_avg_len = stats.comment_count() / total_comments_len;
        stats.most_frequent_comments_word = word_occurrences.iter()
            .max_by(|entry, entry2| {entry.0.cmp(entry2.0)})
            .map(|(k, v)| {(k.clone(), *v)})
            .unwrap();

        stats
    }

    fn update_word_occurrences(&self, word_occurrences: &mut HashMap<String, u32>, comments: Vec<CommentDto>) {
        comments.iter()
            .for_each(|comment| {
                comment.name().split_whitespace()
                    .for_each(|part| {
                        self.update_word_occurrences_inner(word_occurrences, part.to_string())});
                comment.body().split_whitespace()
                    .for_each(|part| {
                        self.update_word_occurrences_inner(word_occurrences, part.to_string())});
            })

    }

    fn update_word_occurrences_inner(&self, word_occurrences: &mut HashMap<String, u32>, word: String) {
        let occurrences = word_occurrences.get(&word).unwrap_or(&0);
        word_occurrences.insert(word, occurrences + 1);
    }

    fn show_stats(&self, stats: Stats) {
        println!("Result of collected stats \n===\n{stats:#?}\n===\n")
    }
}

