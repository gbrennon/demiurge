mod tests {
    use demiurge_presentation_tui::{TuiModel, TuiRenderer};
    use ratatui::{Terminal, backend::TestBackend};
    use std::cell::RefCell;

    struct RenderFixture;

    impl RenderFixture {
        fn run(&self) {
            let terminal =
                RefCell::new(Terminal::new(TestBackend::new(40, 8)).expect("test terminal"));
            let model = TuiModel::new("acme/demo", 7, "Improve review", "diff");

            TuiRenderer::draw(&terminal, &model).expect("render should succeed");

            let buffer = terminal.borrow().backend().buffer().clone();
            let rows = (0..buffer.area.height)
                .map(|row| {
                    (0..buffer.area.width)
                        .map(|column| buffer[(column, row)].symbol())
                        .collect::<String>()
                })
                .collect::<Vec<_>>();

            assert!(rows.iter().any(|row| row.contains("Pull request #7")));
            assert!(
                rows.iter()
                    .any(|row| row.contains("Press submit to review"))
            );
        }
    }

    #[test]
    fn renders_pull_request_and_response_text() {
        RenderFixture.run();
    }
}
