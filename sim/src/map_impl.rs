use macroquad::prelude::*;
use movement::movement_impl::Color;
use robolab_bot_base::planet::{Direction, Node};

pub type Edge = (Node, Color);
pub type Spline = Vec<Node>;

#[derive(Default, Debug, Clone)]
pub(super) struct Map {
    gridsize: Node,
    edges: Vec<Edge>,
    paths: Vec<Spline>,
}

impl Map {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn parse(filepath: String) {
        let mut file = File::open("text.json").unwrap();
        let mut stdout = stdout();
        let mut str = &copy(&mut file, &mut stdout).unwrap().to_string();
        let data = Json::from_str(str).unwrap();
    }

    pub fn render(&self) {
        draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
        draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);
        draw_circle(screen_width() - 30.0, screen_height() - 30.0, 15.0, YELLOW);
        draw_text("HELLO", 20.0, 20.0, 20.0, DARKGRAY);
    }
}
