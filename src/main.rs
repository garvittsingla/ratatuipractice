
use std::f32::consts::E;

use color_eyre::eyre::Result;
use ratatui::{
    crossterm::event::{self, Event, KeyEvent},
    layout::{Constraint, Layout},
    style::{Color, Style},
    widgets::{Block, List, ListItem, ListState, Paragraph, Widget},
    DefaultTerminal, Frame,
};

#[derive(Debug,Default)]
struct AppState{
    items:Vec<TodoItem>,
    liststate:ListState,
    is_add_new:bool,
    input_value:String
} 

#[derive(Debug,Default)]
struct TodoItem{
    is_done: bool,
    description: String ,
}
enum FormAction{
    None,
    Submit,
    Escape
}
fn main() -> Result<()> {
    
    let mut state =AppState::default();
    state.is_add_new= false;
    color_eyre::install()?;

    
    let terminal = ratatui::init();

    let result = run(terminal,&mut state);

    ratatui::restore();

    
    result
}

fn run (mut terminal : DefaultTerminal, appstate : &mut AppState)->Result<()> {
    
    loop{
      
        terminal.draw(|f| render(f, appstate))?;
        
       
        if let Event::Key(key)=event::read()? {
           if appstate.is_add_new{
            match handle_add_new(key, appstate){
                FormAction::None=>{},
                FormAction::Submit=>{
                    appstate.is_add_new=false;
                    appstate.items.push(TodoItem { is_done: false, description: appstate.input_value.to_string() });
                    appstate.input_value.clear();
                },
                FormAction::Escape=>{
                    appstate.is_add_new=false;
                    appstate.input_value.clear();
                }
            }
           }else{
             if(handle_key(key, appstate)){
                break;
            }   
           }
    }
}
    Ok(())
}

fn handle_add_new(key:KeyEvent,appstate : &mut AppState)->FormAction{
     match key.code{
        event::KeyCode::Char(c)=>{
            appstate.input_value.push(c);
        }
        event::KeyCode::Backspace=>{
            appstate.input_value.pop();
        }
        event::KeyCode::Enter=>{
            return FormAction::Submit;
        }
        event::KeyCode::Esc=>{
            return FormAction::Escape;
        }
        _=>{}
     }
     FormAction::None
}
fn handle_key(key:KeyEvent,appstate:&mut AppState)->bool{
    match key.code{
                event::KeyCode::Esc => return true,
                event::KeyCode::Char(char)=>{
                    match char {
                    'A'=>{
                        appstate.is_add_new= true;
                    },
                    'D'=>{
                        if let Some(index)= appstate.liststate.selected(){
                            appstate.items.remove(index);
                        }
                    },
                    'j'=>{
                        appstate.liststate.select_next();
                    },
                    'k'=>{
                        appstate.liststate.select_previous();
                    },
                    _=>{
                        
                    }
                    }
                },
                _ => { }
            }
            false
        }

fn render(frame:&mut Frame,appstate : &mut AppState){
    let [border_area] = Layout::vertical([Constraint::Fill(1)]).margin(1).areas(frame.area());
    let [inner_area] = Layout::vertical([Constraint::Fill(1)]).margin(1).areas(border_area);
    let block = Block::bordered()
        .border_type(ratatui::widgets::BorderType::Rounded)
        .style(ratatui::style::Style::default().fg(Color::Yellow))
        .render(border_area, frame.buffer_mut());
    
    if appstate.is_add_new {
        let input_paragraph = Paragraph::new(appstate.input_value.as_str())
            .block(Block::default().title("Add new todo").borders(ratatui::widgets::Borders::ALL));
        frame.render_widget(input_paragraph, inner_area);
    }else{
        Paragraph::new("Press A to enter a new Todo!!").style(ratatui::style::Style::default().fg(Color::LightGreen)).render(frame.area(),frame.buffer_mut());
         let list  = List::new(appstate.items.iter().map(|x| ListItem::from(x.description.clone()))).highlight_style(Style::default().fg(Color::Green))
        .highlight_symbol(">");
        frame.render_stateful_widget(list, inner_area, &mut appstate.liststate);

    }

}