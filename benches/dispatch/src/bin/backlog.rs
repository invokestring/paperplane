use paperplane_client::Bot;
use paperplane_dispatch::{
    Concurrency, Context, RouteOutcome, Router, UpdateExecutor, filters::any,
};
use paperplane_test::MockTransport;
use paperplane_types::Update;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let count: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let bot =
        Bot::with_transport("42:batch-offline".parse().unwrap(), MockTransport::new([])).build();
    rt.block_on(async {
        for chats in [1,4,256] {
            let events:Vec<_>=(0..chats).map(|id| {
                let update:Update=serde_json::from_value(serde_json::json!({"update_id":id,"message":{"message_id":id,"date":1,"chat":{"id":id+1,"type":"private"},"text":"hello"}})).unwrap();
                Context::new(bot.clone(),update)
            }).collect();
            let router=Router::new().message(any(),||async{Ok(())});
            let executor=UpdateExecutor::new(router,Concurrency::per_chat(64)).unwrap();
            for n in [128,count] {
                let t=Instant::now();
                let tasks:Vec<_>=events.iter().cycle().take(n).map(|event|executor.submit(black_box(event.clone()))).collect();
                for task in tasks {assert_eq!(task.await.unwrap(),RouteOutcome::Handled);}
                let elapsed=t.elapsed().as_nanos();
                assert_eq!((executor.pending(),executor.active(),executor.active_keys()),(0,0,0));
                println!("{chats},{n},{elapsed}");
            }
        }
    });
}
