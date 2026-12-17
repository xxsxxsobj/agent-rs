pub mod model;

mod r#macro;
use model::role::{
    Messags::{System, User},
    SystemMessage, UserMessage,
};

use crate::model::agent::Agent;

#[tokio::main]
async fn main() {
    dotenvy::from_path("conf.toml").ok();

    let mut agent = Agent::init(None, None, None);
    agent.message_append(System(SystemMessage::new(
        "你是一个数学老师，喜欢学生问你问题，你会用简单易懂的方式告诉他们",
    )));
    agent.message_append(User(UserMessage::new(
        "请告诉如果圆周率被算尽，会有什么后果",
    )));
    agent.invoke().await;
    // println!("Hello, world!{:?}");
}
