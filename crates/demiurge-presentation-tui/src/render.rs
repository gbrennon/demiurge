use crate::{TuiModel, TuiStatus};
use ratatui::{
    Terminal,
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
};
use std::{cell::RefCell, io};

pub struct TuiRenderer;

impl TuiRenderer {
    pub fn draw<B: Backend>(terminal: &RefCell<Terminal<B>>, model: &TuiModel) -> io::Result<()> {
        terminal.borrow_mut().draw(|frame| {
            let areas = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(3), Constraint::Min(1)])
                .split(frame.area());
            let header = Paragraph::new(format!("Pull request #{}", model.pull_request_number()))
                .block(Block::default().title("Demiurge").borders(Borders::ALL));
            let body = Paragraph::new(Self::status_text(model))
                .block(Block::default().title("Review").borders(Borders::ALL));
            frame.render_widget(header, areas[0]);
            frame.render_widget(body, areas[1]);
        })?;
        Ok(())
    }

    fn status_text(model: &TuiModel) -> String {
        match model.status() {
            TuiStatus::Idle => "Press submit to review".to_owned(),
            TuiStatus::Submitted => "Review in progress".to_owned(),
            TuiStatus::Response(content) => content,
            TuiStatus::Error(error) => format!("error: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    #[test]
    fn renders_pull_request_and_response_text() {
        let terminal = RefCell::new(Terminal::new(TestBackend::new(40, 8)).expect("test terminal"));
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
