use demiurge::composition::CompositionRoot;
use demiurge_application::{ReviewPort, ReviewRequest};
use std::thread;
use tiny_http::{Response, Server};

struct CompositionFixture;

impl CompositionFixture {
    fn run() {
        let server = Server::http("127.0.0.1:0").expect("bind test server");
        let address = server.server_addr();
        let server_thread = thread::spawn(move || {
            let request = server.recv().expect("receive completion request");
            request
                .respond(Response::from_string(
                    r#"{"choices":[{"message":{"content":"approved"},"finish_reason":"stop"}]}"#,
                ))
                .expect("respond with completion");
        });
        let root = CompositionRoot::new(
            format!("http://{address}"),
            "test-model",
            "https://codeberg.org",
            None,
        );

        let response = root
            .review_service()
            .execute(ReviewRequest::new(
                "acme/demo".to_owned(),
                7,
                "Improve review".to_owned(),
                "diff".to_owned(),
            ))
            .expect("composition should return review response");
        server_thread.join().expect("server should finish");

        assert_eq!(response.content(), "approved");
    }
}

#[test]
fn composition_routes_review_requests_to_openai_compatible_llm() {
    CompositionFixture::run();
}
