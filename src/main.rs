
use color_eyre::{eyre::Result, owo_colors::OwoColorize};
use ratatui::{
    crossterm::event::{self, Event},
    layout::{Constraint, Layout},
    style::Color,
    widgets::{Block, List, ListItem, Paragraph, Widget},
    DefaultTerminal, Frame,
};

#[derive(Debug,Default)]
struct AppState{
    items:Vec<TodoItem>
} 

#[derive(Debug,Default)]
struct TodoItem{
    is_done: bool,
    description: String,
}

fn main() -> Result<()> {
    
    let mut state =AppState::default();
    state.items.push(TodoItem { is_done: false, description: String::from("Finish CLI") });
    state.items.push(TodoItem { is_done: false, description: String::from("Finish CLI") });
    state.items.push(TodoItem { is_done: false, description: String::from("Finish CLI") });
    color_eyre::install()?;

    
    let terminal = ratatui::init();

    let result = run(terminal,&mut state);

    ratatui::restore();

    
    result
}

fn run (mut terminal : DefaultTerminal, appstate : &mut AppState)->Result<()> {
    
    loop{
      
        terminal.draw(|f| render(f,&appstate))?;
        
       
        if let Event::Key(key)=event::read()? {
  
            match key.code{
                //
                event::KeyCode::Esc => break,
               
                _ => { }
            }
        }
        
    }
    
    Ok(())
}

fn render(frame:&mut Frame,appstate : &AppState){
    let [border_area] = Layout::vertical([Constraint::Fill(1)]).margin(1).areas(frame.area());
    let [inner_area] = Layout::vertical([Constraint::Fill(1)]).margin(1).areas(border_area);
    let block = Block::bordered()
        .border_type(ratatui::widgets::BorderType::Rounded)
        .style(ratatui::style::Style::default().fg(Color::Yellow))
        .render(border_area, frame.buffer_mut());
    List::new(appstate.items.iter().map(|x| ListItem::from(x.description.clone()))).render(inner_area,frame.buffer_mut());
}
