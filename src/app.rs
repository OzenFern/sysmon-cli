use ratatui::{DefaultTerminal, Frame};
use std::io;
use std::time::{Duration, Instant};
use ratatui::crossterm::event;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::{Block, BorderType};
use crate::TICK_RATE;

pub struct App {
    running: bool,
}

impl App {
    pub fn new() -> Self {
        Self { running: true }
    }
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        let mut last_tick = Instant::now();

        while self.running {
            terminal.draw(|frame| self.render(frame))?;

            let timeout = TICK_RATE.saturating_sub(last_tick.elapsed());

            if event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    self.handle_events(key);
                }
            }

            if last_tick.elapsed() >= TICK_RATE {
                self.on_tick();
                last_tick = Instant::now();
            }
        }

        Ok(())
    }
    pub fn render(&mut self, frame: &mut Frame) {
        let [header, top, history, process, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(10),
            Constraint::Length(10),
            Constraint::Fill(1),
            Constraint::Length(10),
        ]).areas(frame.area());

        let [cpu, memory] = Layout::horizontal([
            Constraint::Percentage(50),
            Constraint::Percentage(50),
        ]).areas(top);

        frame.render_widget(Block::bordered().title("SysMon CLI"), header);
        frame.render_widget(Block::bordered().title("CPU"), cpu);
        frame.render_widget(Block::bordered().title("Memory"), memory);
        frame.render_widget(Block::bordered().title("History"), history);
        frame.render_widget(Block::bordered().title("Process"), process);
        frame.render_widget(Block::bordered().title("Footer"), footer);
    }
    pub fn handle_events(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        match key.code {
            KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => self.running = false,
            _ => {},

        }
    }
    pub fn on_tick(&mut self) {
        todo!()
    }
}