use crate::map_impl::Map;
use movement::movement_impl::Color;
use robolab_bot_base::planet::{Direction, Node};
use macroquad::prelude::*;

const BOT_WIDTH: f32 = 131.;
const BOT_HEIGHT: f32 = 150.;
const BOT_WHEEL_RADIUS: f32 = 14.;
const BOT_WHEEL_WIDTH: f32 = 29.;
const BOT_WHEEL_AXIS: f32 = 20.;

const BOT_WHEEL_RPM_MAX: f32 = 138.;
const BOT_WHEEL_RPM_MAX_OFFSET: f32 = 18.;

pub type BotPosition = ((f32, f32), f32);


#[derive(Debug, Clone)]
pub(super) struct Mock {
    map: Map,
    bot_position: BotPosition,
}

impl Mock {
    pub fn new(map: Map) -> Self {
        let bot_position = if let Some(bot_start) = map.start {
            let bot_rotation = match bot_start.1 {
                Direction::North => Ok(0.),
                Direction::East => Ok(90.),
                Direction::South => Ok(180.),
                Direction::West => Ok(270.),
                _ => Err(()),
            }.unwrap();

            (
                (bot_start.0.0 as f32, bot_start.0.1 as f32),
                bot_rotation,
            )
        } else {
            ((0., 0.), 0.)
        };

        Self {
            map,
            bot_position,
        }
    }

    pub fn render(&self) {
        self.map.render();

        let size_factor = self.map.get_render_factor();

        let offset_x = size_factor * (BOT_HEIGHT / 2.);
        let offset_y = size_factor * (BOT_WIDTH / 2.);
        let center_x = size_factor * self.bot_position.0.0;
        let center_y = size_factor * self.bot_position.0.1;

        draw_rectangle(
            center_x - offset_x,
            center_y - offset_y,
            2. * offset_x,
            2. * offset_y,
            ORANGE,
        );
    }
}
