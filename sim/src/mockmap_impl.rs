use crate::mockmap_parser::{MockMapDump, MockMapNodeVec, MockMapPolyline};
use bus::bus::Direction;
use macroquad::prelude::*;
use movement::sensors::Color;
use robolab_bot_base::planet::Node;

pub const PATH_WIDTH: f32 = 12.5;
pub const GRID_SPACE: f32 = 500.;
pub const NODE_SIZE: f32 = 50.;
pub const OBSTACLE_SIZE: f32 = 80.;

#[derive(Default, Debug, Clone)]
pub(super) struct MockMap {
    pub name: String,
    pub start: Option<(MockMapNodeVec, Direction)>,
    pub gridsize: Node,
    pub nodes: Vec<(MockMapNodeVec, Color)>,
    pub edges: Vec<MockMapPolyline>,
    pub obstacles: Vec<MockMapNodeVec>,
    last_size_factor: Option<f32>,
}

impl MockMap {
    pub fn new() -> Self {
        Self {
            ..Default::default()
        }
    }

    pub fn parse(&mut self, planet_name: &str, planet_path: Option<&str>) {
        self.name = planet_name.to_string();

        let filepath = if let Some(path) = planet_path {
            path.to_string()
        } else {
            format!("./data/planets/json/{}.json", planet_name)
        };

        let map_dump = MockMapDump::new(&filepath);

        let start = map_dump.get_start();
        let start_direction = match start.1 {
            x if x == Direction::North as i64 => Ok(Direction::North),
            x if x == Direction::East as i64 => Ok(Direction::East),
            x if x == Direction::South as i64 => Ok(Direction::South),
            x if x == Direction::West as i64 => Ok(Direction::West),
            _ => Err(()),
        }
        .unwrap();

        let nodes = map_dump.get_nodes();
        let obstacles = map_dump.get_obstacles();
        let mut edge_endpoints: Vec<MockMapNodeVec> = nodes.iter().map(|n| n.0).collect();
        let mut coord_offset = Self::get_topleft_node(&edge_endpoints);
        coord_offset.0 -= GRID_SPACE;
        coord_offset.1 -= GRID_SPACE;

        for o in obstacles.iter() {
            edge_endpoints.push(*o)
        }

        edge_endpoints.push(start.0);

        let edges = map_dump
            .get_edges()
            .iter()
            .map(|edge| {
                let mut edge = edge.clone();

                let first_edge =
                    Self::find_closest(&edge_endpoints, *edge.first().unwrap()).unwrap();
                let last_edge = Self::find_closest(&edge_endpoints, *edge.last().unwrap()).unwrap();

                edge.insert(0, first_edge);
                edge.push(last_edge);

                edge.iter()
                    .map(|(x, y)| (x - coord_offset.0, y - coord_offset.1))
                    .collect()
            })
            .collect();

        self.start = Some((
            (start.0.0 - coord_offset.0, start.0.1 - coord_offset.1),
            start_direction,
        ));
        self.nodes = nodes
            .iter()
            .map(|((x, y), c)| ((x - coord_offset.0, y - coord_offset.1), *c))
            .collect();
        self.edges = edges;
        self.obstacles = obstacles
            .iter()
            .map(|(x, y)| (x - coord_offset.0, y - coord_offset.1))
            .collect();
        self.gridsize = map_dump.get_gridsize();
    }

    #[allow(clippy::ptr_arg)]
    fn get_topleft_node(nodes: &Vec<MockMapNodeVec>) -> MockMapNodeVec {
        if nodes.is_empty() {
            return (0.0, 0.0);
        }

        nodes
            .iter()
            .fold((f32::INFINITY, f32::INFINITY), |(min_x, min_y), &(x, y)| {
                (min_x.min(x), min_y.min(y))
            })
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

    #[allow(clippy::ptr_arg)]
    fn find_closest(
        points: &Vec<MockMapNodeVec>,
        target: MockMapNodeVec,
    ) -> Option<MockMapNodeVec> {
        fn dist_sq(p1: MockMapNodeVec, p2: MockMapNodeVec) -> f32 {
            let dx = p1.0 - p2.0;
            let dy = p1.1 - p2.1;
            dx * dx + dy * dy
        }

        points
            .iter()
            .min_by(|&&a, &&b| {
                let dist_a = dist_sq(a, target);
                let dist_b = dist_sq(b, target);
                dist_a
                    .partial_cmp(&dist_b)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .copied()
    }

    fn draw_polyline(points: MockMapPolyline, thickness: f32, color: macroquad::color::Color) {
        let mut last_point: Option<MockMapNodeVec> = None;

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
            size_factor * GRID_SPACE * self.gridsize.0 as f32,
            size_factor * GRID_SPACE * self.gridsize.1 as f32,
            macroquad::color::Color {
                r: 0.08,
                g: 0.08,
                b: 0.08,
                a: 1.,
            },
        );

        for i in 0..self.gridsize.0 {
            for j in 0..self.gridsize.1 {
                draw_circle(
                    size_factor * GRID_SPACE * i as f32,
                    size_factor * GRID_SPACE * j as f32,
                    size_factor * 5.0,
                    WHITE,
                )
            }
        }

        for edge in self.edges.iter() {
            let points = edge
                .iter()
                .map(|v| (size_factor * v.0, size_factor * v.1))
                .collect();

            Self::draw_polyline(points, size_factor * PATH_WIDTH / 1.5, YELLOW);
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

            draw_rectangle_ex(center_x, center_y, offset, offset, rect_params);
        }

        for obstacle in self.obstacles.iter() {
            let center_x = size_factor * obstacle.0;
            let center_y = size_factor * obstacle.1;

            draw_circle(center_x, center_y, size_factor * (OBSTACLE_SIZE / 2.), RED);

            let rect_params = DrawRectangleParams {
                offset: Vec2::new(0.5, 0.5),
                rotation: 0.,
                color: WHITE,
            };

            draw_rectangle_ex(
                center_x,
                center_y,
                0.7 * size_factor * OBSTACLE_SIZE,
                0.8 * size_factor * PATH_WIDTH,
                rect_params,
            );
        }
    }

    pub fn invalidate(&mut self) {
        self.last_size_factor = None;
    }
}
