use std::rc::Rc;
use std::sync::Arc;
use futures::future::{join_all, try_join_all};
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{channel, Receiver, Sender};
use tokio::task::JoinHandle;
use crate::post_handler;
use crate::scrapper::{CommentDto, PostDto, Scrapper, ScrapperConfig};

pub struct ScrapperExecutor {
    pub post_count: u32,
    pub scrapper_count: u32,
}

impl ScrapperExecutor {

    pub fn new(post_count: u32, scrapper_count: u32) -> Self {
        Self { post_count, scrapper_count }
    }
    
    pub async fn execute(self, runtime: &Runtime, cfg: Arc<ScrapperConfig>, tx: Sender<(PostDto, Vec<CommentDto>)>) -> Vec<JoinHandle<()>> {
        let mut tasks = vec![];

        for i in 1..=self.scrapper_count {
            let new_tx = tx.clone();
            let new_cfg = cfg.clone();
            tasks.push(runtime.spawn(async move {
                let scrapper : Scrapper = Scrapper::new(new_cfg);
                scrapper.scrap_posts(i, self.post_count, self.scrapper_count, new_tx).await
            }));
        }
        tasks
    }
}
