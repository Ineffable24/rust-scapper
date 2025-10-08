use std::sync::Arc;
use std::time::Duration;
use futures::future::try_join_all;
use tokio::runtime::Runtime;
use tokio::spawn;
use tokio::sync::mpsc::channel;
use crate::constants::PLACEHOLDER_URL;
use crate::post_handler::PostHandler;
use crate::scrapper::{CommentDto, PostDto, ScrapperConfig};
use crate::scrapper_executor::ScrapperExecutor;

mod tester;
mod scrapper;
mod utils;
mod scrapper_executor;
pub mod post_handler;
pub mod constants;

fn main() {
    let runtime = Runtime::new().unwrap();

    runtime.block_on(async {
        let scrapper_executor = ScrapperExecutor::new(30, 7);
        let scrapper_config = Arc::new(ScrapperConfig::new(PLACEHOLDER_URL.to_string(), 3, Duration::from_millis(2_000)));

        let (tx, rx) = channel::<(PostDto, Vec<CommentDto>)>(1_000);
        let executor_tasks = scrapper_executor.execute(&runtime, scrapper_config, tx).await;
        let handler_task = runtime.spawn(async {
            let post_handler = PostHandler::new();
            post_handler.handle(rx).await;
        });

        match try_join_all(executor_tasks).await {
            Ok(_) => println!("All tasks successfully finished"),
            Err(err) => eprintln!("Error occurred in one of the scrappers, all other tasks stopped immediately, err = {err}")
        }

        match handler_task.await {
            Ok(_) => println!("Handler successfully finished"),
            Err(err) => eprintln!("Error occurred in handler, err = {err}")
        }
    });
}
