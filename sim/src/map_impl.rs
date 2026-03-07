use crate::map_parser::{MapDump, MapNodeVec, MapPolyline};
use macroquad::prelude::*;
use movement::movement_impl::Color;
use robolab_bot_base::planet::{Direction, Node};

pub const PATH_WIDTH: f32 = 12.5;
pub const GRID_SPACE: f32 = 250.;
pub const NODE_SIZE: f32 = 50.;

#[derive(Default, Debug, Clone)]
pub(super) struct Map {
    pub start: Option<(MapNodeVec, Direction)>,
    pub gridsize: Node,
    pub nodes: Vec<(MapNodeVec, Color)>,
    pub edges: Vec<MapPolyline>,
    last_size_factor: Option<f32>,
}

impl Map {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn parse(&mut self, filepath: &str) {
        let map_dump = MapDump::new(filepath);

        let start = map_dump.get_start();
        let start_direction = match start.1 {
            x if x == Direction::North as i64 => Ok(Direction::North),
            x if x == Direction::East as i64 => Ok(Direction::East),
            x if x == Direction::South as i64 => Ok(Direction::South),
            x if x == Direction::West as i64 => Ok(Direction::West),
            _ => Err(()),
        }
        .unwrap();

        self.start = Some((start.0, start_direction));
        self.nodes = map_dump.get_centered_nodes();
        self.edges = map_dump.get_edges();
        self.gridsize = map_dump.get_gridsize();
    }

    pub fn get_render_factor(&mut self) -> f32 {
        if let Some(last_size_factor) = self.last_size_factor {
            return last_size_factor;
        }

        if self.gridsize.0 == 0 || self.gridsize.1 == 0 {
            panic!("Gridsize can't be zero");
        }

        let size_factor_x = screen_width() / ((self.gridsize.0 + 1) as f32 * GRID_SPACE);
        let size_factor_y = screen_height() / ((self.gridsize.1 + 1) as f32 * GRID_SPACE);

        let size_factor = size_factor_x.min(size_factor_y);

        self.last_size_factor = Some(size_factor);
        size_factor
    }

    fn draw_polyline(points: MapPolyline, thickness: f32, color: macroquad::color::Color) {
        let mut last_point: Option<MapNodeVec> = None;
        for p in points {
            draw_circle(p.0, p.1, thickness / 2., color);

            if let Some(lp) = last_point {
                draw_line(lp.0, lp.1, p.0, p.1, thickness, color);
            }

            last_point = Some(p);
        }
    }

    pub fn render(&mut self) {
        let size_factor = self.get_render_factor();
        draw_rectangle(
            0.,
            0.,
            size_factor * GRID_SPACE * (self.gridsize.0 + 1) as f32,
            size_factor * GRID_SPACE * (self.gridsize.1 + 1) as f32,
            LIGHTGRAY,
        );
        // let size_factor = self.get_render_factor() * 2.;

        for edge in self.edges.iter() {
            let points = edge
                .iter()
                .map(|v| (size_factor * v.0, size_factor * v.1))
                .collect();
            Self::draw_polyline(points, size_factor * PATH_WIDTH, BLACK);
        }

        for node in self.nodes.iter() {
            let color = if node.1 == Color::Red { RED } else { BLUE };

            let offset = size_factor * NODE_SIZE;
            let center_x = size_factor * node.0.0;
            let center_y = size_factor * node.0.1;

            let rect_params = DrawRectangleParams {
                offset: Vec2::new(0.5, 0.5),
                rotation: 0.,
                color,
            };

            draw_rectangle_ex(
                center_x,
                center_y,
                offset,
                offset,
                rect_params,
            );
        }
    }

    pub fn invalidate(&mut self) {
        self.last_size_factor = None;
    }
}
