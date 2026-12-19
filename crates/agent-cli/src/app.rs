use color_eyre::eyre::{Context, Ok, bail};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::Style,
    symbols::border,
    text::{Line, Span, Text},
    widgets::{Block, Paragraph, Widget},
};
use ratatui_textarea::TextArea;

#[derive(Debug, Default)]
pub struct App<'a> {
    textarea: TextArea<'a>,
    counter: u8,
    exit: bool,
}
//这里还没写，但类型上先假装它存在
// todo!()

impl App<'_> {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        // let textarea = TextArea::default();
        while !self.exit {
            terminal.draw(|frams| self.draw(frams))?;
            self.handle_events().wrap_err("处理事件错误")?;
        }

        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(self, area);
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                self.textarea.input(key);
                self.handle_key_event(key)
                    .wrap_err_with(|| format!("处理按键事件失败:\n{key:#?}"))
            }
            _ => Ok(()),
        }
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.increment_counter()?,
            KeyCode::Right => self.decrement_counter()?,
            KeyCode::Enter => self.send()?,
            _ => {}
        }
        Ok(())
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn increment_counter(&mut self) -> color_eyre::Result<()> {
        self.counter += 1;
        if self.counter > 5 {
            bail!("counter 溢出")
        }
        Ok(())
    }
    fn decrement_counter(&mut self) -> color_eyre::Result<()> {
        //最小停在 0
        self.counter = self.counter.saturating_sub(1);

        Ok(())
    }

    fn send(&mut self) -> color_eyre::Result<()> {
        Ok(())
    }
}

impl Widget for &App<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::styled("BOB-AGENT", Style::new().bold());
        let instructions = Line::from(vec![
            Span::raw(" Decrement "),
            Span::styled("<Left>", Style::new().blue().bold()),
            Span::raw(" Increment "),
            Span::styled("<Right>", Style::new().blue().bold()),
            Span::raw(" Quit "),
            Span::styled("<Q> ", Style::new().blue().bold()),
        ]);

        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::LIGHT_DOUBLE_DASHED);

        let inner = block.inner(area);

        block.render(area, buf);

        let chunks = Layout::vertical([Constraint::Min(2), Constraint::Length(2)]).split(inner);

        let counter_text = Text::from(vec![
            Line::raw("Value: "),
            Line::styled(self.counter.to_string(), Style::new().yellow()),
        ]);

        Paragraph::new(counter_text)
            .centered()
            .render(chunks[0], buf);

        self.textarea.render(chunks[1], buf);
    }
}
