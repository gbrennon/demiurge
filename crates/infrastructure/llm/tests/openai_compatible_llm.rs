mod tests {
    use llm::OpenAiCompatibleLlm;
    use ports_outbound::{ReviewModelError, ReviewModelPort};
    use serde_json::Value;
    use std::cell::RefCell;
    use std::thread::{self, JoinHandle};
    use tiny_http::{Response, Server};
    use value_objects::ReviewModelRequest;

    struct IntegrationFixture;

    impl IntegrationFixture {
        fn response_server(&self, body: &'static str) -> (String, JoinHandle<String>) {
            let server = Server::http("127.0.0.1:0").expect("bind test server");
            let address = server.server_addr();
            let handle = thread::spawn(move || {
                let request = RefCell::new(server.recv().expect("accept test request"));
                let mut request_body = String::new();
                request
                    .borrow_mut()
                    .as_reader()
                    .read_to_string(&mut request_body)
                    .expect("read test request");
                request
                    .into_inner()
                    .respond(Response::from_string(body))
                    .expect("write test response");
                request_body
            });
            (format!("http://{address}"), handle)
        }
    }

    #[test]
    fn parses_openai_compatible_completion() {
        let (endpoint, server) = IntegrationFixture.response_server(
            r#"{"choices":[{"message":{"content":"review"},"finish_reason":"stop"}]}"#,
        );
        let adapter = OpenAiCompatibleLlm::new(endpoint, "test-model");

        let response = adapter
            .request_completion(ReviewModelRequest::new("prompt".to_owned(), None))
            .expect("completion should parse");
        let request_body = server.join().expect("test server should finish");
        let request_json =
            serde_json::from_str::<Value>(&request_body).expect("valid request JSON");

        assert_eq!(response.content(), Some("review"));
        assert_eq!(response.finish_reason(), "stop");
        assert_eq!(request_json["model"], "test-model");
    }

    #[test]
    fn rejects_completion_without_choices() {
        let (endpoint, server) = IntegrationFixture.response_server(r#"{}"#);
        let adapter = OpenAiCompatibleLlm::new(endpoint, "test-model");

        let error = adapter
            .request_completion(ReviewModelRequest::new("prompt".to_owned(), None))
            .expect_err("missing choices should fail");
        server.join().expect("test server should finish");

        assert_eq!(
            error,
            ReviewModelError::Provider("LLM response contained no choices".to_owned())
        );
    }

    #[test]
    fn includes_continuation_as_assistant_message() {
        let (endpoint, server) = IntegrationFixture.response_server(
            r#"{"choices":[{"message":{"content":"review"},"finish_reason":"stop"}]}"#,
        );
        let adapter = OpenAiCompatibleLlm::new(endpoint, "test-model");

        adapter
            .request_completion(ReviewModelRequest::new(
                "prompt".to_owned(),
                Some("partial".to_owned()),
            ))
            .expect("completion should parse");
        let request_body = server.join().expect("test server should finish");
        let request_json =
            serde_json::from_str::<Value>(&request_body).expect("valid request JSON");
        let messages = request_json["messages"]
            .as_array()
            .expect("messages should be an array");

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[1]["role"], "assistant");
        assert_eq!(messages[1]["content"], "partial");
    }
}
