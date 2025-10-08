use std::borrow::Cow;
use std::fmt::format;
use std::ops::Add;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use getset::{Getters, Setters};
use reqwest::{Client, Request};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::{Receiver, Sender};
use tokio::time::sleep;
use crate::utils::{format_comments_path, format_post_path};
use validator::{Validate, ValidationError};
use rand::Rng;

pub struct ScrapperConfig {
    base_url: String,
    max_retry_attempts: u32,
    req_interval: Duration
}

impl ScrapperConfig {
    pub fn new(base_url: String, max_retry_attempts: u32, req_interval: Duration) -> Self {
        Self { base_url, max_retry_attempts, req_interval }
    }
}

pub struct Scrapper {
    cfg: Arc<ScrapperConfig>
}

impl Scrapper {
    pub fn new(cfg: Arc<ScrapperConfig>) -> Self {
        Self { cfg }
    }

    pub async fn scrap_posts(&self, from_ind: u32, to_ind: u32, ind_hop: u32, tx: Sender<(PostDto, Vec<CommentDto>)>) {
        for ind in (from_ind..=to_ind).step_by(ind_hop as usize) {
            let client = Client::new();

            let mut retry_attempt = 1;
            while retry_attempt <= self.cfg.max_retry_attempts {
                let res = self.get_post_with_comments(&client, ind, from_ind).await;
                match res {
                    Ok((post, comments)) => {
                        println!("[scrapper:{from_ind}] Post {ind} scrap success on {retry_attempt} attempt");

                        match tx.send((post, comments)).await {
                            Ok(()) => println!("[scrapper:{from_ind}] Sent to channel successfully"),
                            Err(err) => println!("[scrapper:{from_ind}] Failed to send to channel, err = {err}")
                        }
                        break;
                    }
                    Err(error_msg) => eprintln!("[scrapper:{from_ind}] Post {ind} scrap error on {retry_attempt} attempt: {error_msg}")
                }
                retry_attempt += 1;
            }
        }
    }

    async fn get_post_with_comments(&self, client: &Client, post_id: u32, scrapper_id: u32) -> Result<(PostDto, Vec<CommentDto>), String> {
        let post_resp = self.run_with_sleep(|| {self.get_post_req(&client, post_id)}).await;

        match post_resp.validate() {
            Err(errors) => {
                return Err(format!("[scrapper:{scrapper_id}] Validation failed for post with id = {}, errors = {:?}", post_id, errors));
            }
            Ok(_) => ()
        }

        let comments_resp = self.run_with_sleep(|| {self.get_comments_req(&client, post_id)}).await;

        match comments_resp.validate() {
            Err(errors) => {
                return Err(format!("[scrapper:{scrapper_id}] Validation failed for comments with post_id = {}, errors = {:?}", post_id, errors));
            }
            Ok(_) => ()
        }

        let are_comments_valid = comments_resp.iter()
            .all(|comment| comment.post_id == post_id);
        if !are_comments_valid {
            return Err(format!("[scrapper:{scrapper_id}] Post id validation failed for comments with post_id = {}", post_id));
        }

        Ok((post_resp, comments_resp))
    }

    async fn get_post_req(&self, client: &Client, post_id: u32) -> PostDto {
        client.get(format!("{}{}", self.cfg.base_url, format_post_path(post_id)))
            .send()
            .await.unwrap()
            .json()
            .await.unwrap()
    }

    async fn get_comments_req(&self, client: &Client, post_id: u32) -> Vec<CommentDto> {
        client.get(format!("{}{}", self.cfg.base_url, format_comments_path(post_id)))
            .send()
            .await.unwrap()
            .json()
            .await.unwrap()
    }

    async fn run_with_sleep<F, Fut, R>(&self, runner: F) -> R
        where
            Fut: Future<Output = R>,
            F: Fn() -> Fut {
        sleep(self.cfg.req_interval.add(self.calc_jitter_lag())).await;
        runner().await
    }

    fn calc_jitter_lag(&self) -> Duration {
        let rand = rand::random_range(0..500);
        Duration::from_millis(rand)
    }
}

#[derive(Getters, Validate, Serialize, Deserialize, Debug, Clone)]
pub struct PostDto {

    #[getset(get = "pub")]
    #[serde[rename= "userId"]]
    #[validate(range(min = 1))]
    user_id: u32,

    #[getset(get = "pub")]
    #[validate(range(min = 1))]
    id: u32,

    #[getset(get = "pub")]
    #[validate(length(min = 1))]
    title: String,

    #[getset(get = "pub")]
    #[validate(length(min = 1))]
    body: String
}

#[derive(Getters, Validate, Serialize, Deserialize, Debug, Clone)]
pub struct CommentDto {

    #[getset(get = "pub")]
    #[serde[rename= "postId"]]
    #[validate(range(min = 1))]
    post_id: u32,

    #[getset(get = "pub")]
    #[validate(range(min = 1))]
    id: u32,

    #[getset(get = "pub")]
    #[validate(length(min = 1))]
    name: String,

    #[getset(get = "pub")]
    #[validate(length(min = 1))]
    email: String,

    #[getset(get = "pub")]
    #[validate(length(min = 1))]
    body: String
}
