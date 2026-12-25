use crate::{
    Device, Seats,
    race::{NAMES, Phase, Race, Weapon},
    view::{PAINT, rgb},
};
use bevy::{prelude::*, text::LineHeight};
use lava_ui_builder::UIBuilder;

const NAVY: u32 = 0x101827;
const GOLD: u32 = 0xffc526;
const ICE: u32 = 0xf5f9ff;
const MUTED: u32 = 0xa7b9d1;

#[derive(Component)]
pub enum Panel {
    Lobby,
    Hud,
    Message,
    Lights,
}

#[derive(Component)]
pub enum Field {
    Roster(usize),
    Score(usize),
    Equipment(usize),
    Message,
    Course,
}

#[derive(Component)]
pub struct Light(usize);

struct Fonts {
    display: Handle<Font>,
    body: Handle<Font>,
}

impl Fonts {
    fn text(&self, value: &str, size: f32, color: u32, bold: bool) -> impl Bundle {
        let handle = if bold { &self.display } else { &self.body };
        (
            Text::new(value.to_owned()),
            TextFont::from_font_size(size).with_font(handle.clone()),
            TextColor(rgb(color)),
            LineHeight::RelativeToFont(1.05),
        )
    }
}

pub fn setup(race: Res<Race>, commands: Commands, assets: Res<AssetServer>) {
    let font = Fonts {
        display: assets.load("fonts/FiraSansCondensed-HeavyItalic.otf"),
        body: assets.load("fonts/FiraSansCondensed-SemiBold.otf"),
    };
    let mut ui = UIBuilder::new(commands, None);
    ui.set_node(Node {
        width: percent(100),
        height: percent(100),
        position_type: PositionType::Absolute,
        ..default()
    });
    ui.with_child(|p| {
        p.insert_bundle(Panel::Lobby)
            .set_node(Node {
                width: px(452),
                height: percent(100),
                padding: UiRect::axes(px(40), px(36)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .bg_color(rgb(NAVY));
        p.with_child(|brand| {
            brand.flex_column();
            brand.with_child(|line| {
                line.align_items_center().column_gap_px(6.);
                for width in [7., 13., 23.] {
                    line.with_child(|bar| {
                        bar.size_px(width, 12.).bg_color(rgb(GOLD));
                    });
                }
                line.with_child(|t| {
                    t.insert_bundle(font.text(
                        if race.track.high {
                            "  HIGHLINE    /    CIRCUIT  02"
                        } else {
                            "  BREAKWATER    /    CIRCUIT  01"
                        },
                        17.,
                        MUTED,
                        false,
                    ));
                });
            });
            brand.with_child(|t| {
                t.insert_bundle(font.text("MASHED", 92., ICE, true));
            });
            brand.with_child(|t| {
                t.insert_bundle(font.text("AND RUSTED", 68., GOLD, true));
            });
            brand.with_child(|t| {
                t.insert_bundle(font.text(
                    "Last car on the road scores. First to five wins.",
                    19.,
                    ICE,
                    false,
                ));
            });
        });
        p.with_child(|grid| {
            grid.flex_column().row_gap_px(5.);
            grid.with_child(|r| {
                r.justify_space_between().align_items_center();
                r.with_child(|t| {
                    t.insert_bundle(font.text("STARTING GRID", 18., MUTED, false));
                });
                r.with_child(|t| {
                    t.insert_bundle(font.text("BACKSPACE   /   RESET", 14., MUTED, false));
                });
            });
            for (i, name) in NAMES.iter().enumerate() {
                grid.with_child(|row| {
                    row.set_node(Node {
                        height: px(39),
                        align_items: AlignItems::Center,
                        padding: UiRect::horizontal(px(13)),
                        column_gap: px(13),
                        ..default()
                    })
                    .bg_color(rgb(0x1e2b40));
                    row.with_child(|c| {
                        c.size_px(6., 21.).bg_color(rgb(PAINT[i]));
                    });
                    row.with_child(|c| {
                        c.width_px(105.).insert_bundle(font.text(
                            &name.to_uppercase(),
                            21.,
                            ICE,
                            true,
                        ));
                    });
                    row.with_child(|c| {
                        c.insert_bundle(font.text(
                            ["Balanced", "Launch", "Heavy", "Grip"][i],
                            17.,
                            MUTED,
                            false,
                        ));
                    });
                    row.with_child(|c| {
                        c.set_node(Node {
                            margin: UiRect::left(Val::Auto),
                            ..default()
                        })
                        .insert_bundle((Field::Roster(i), font.text("", 18., PAINT[i], false)));
                    });
                });
            }
        });
        p.with_child(|help| {
            help.flex_column().row_gap_px(6.);
            help.with_child(|t| {
                t.insert_bundle(font.text(
                    "Join or switch car    W  /  UP  /  Pad A",
                    21.,
                    ICE,
                    false,
                ));
            });
            help.with_child(|t| {
                t.insert_bundle(font.text(
                    "Drive    WASD   /   Arrows   /   Stick + RT & LT",
                    17.,
                    MUTED,
                    false,
                ));
            });
            help.with_child(|t| {
                t.insert_bundle(font.text(
                    "Fire       Space   /   Right Shift   /   Pad A",
                    17.,
                    MUTED,
                    false,
                ));
            });
        });
        p.with_child(|b| {
            b.height_px(64.)
                .bg_color(rgb(GOLD))
                .align_items_center()
                .justify_center()
                .observe(
                    |_: On<PointerClick>, mut seats: ResMut<Seats>, mut race: ResMut<Race>| {
                        if race.phase == Phase::Lobby {
                            seats.start(&mut race);
                        }
                    },
                );
            b.with_child(|t| {
                t.insert_bundle(font.text("RACE     /     ENTER  OR  START", 25., NAVY, true));
            });
        });
    });
    ui.with_child(|hud| {
        hud.insert_bundle(Panel::Hud).set_node(Node {
            position_type: PositionType::Absolute,
            top: px(14),
            width: percent(100),
            column_gap: px(10),
            justify_content: JustifyContent::Center,
            ..default()
        });
        for i in 0..4 {
            hud.with_child(|s| {
                s.set_node(Node {
                    width: px(222),
                    padding: UiRect::axes(px(13), px(8)),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::top(px(4)),
                    ..default()
                })
                .bg_color(rgb(NAVY))
                .insert_bundle(BorderColor::all(rgb(PAINT[i])));
                s.with_child(|t| {
                    t.insert_bundle((Field::Score(i), font.text("", 21., PAINT[i], true)));
                });
                s.with_child(|t| {
                    t.insert_bundle((Field::Equipment(i), font.text("", 16., ICE, false)));
                });
            });
        }
    });
    ui.with_child(|s| {
        s.insert_bundle(Panel::Hud)
            .set_node(Node {
                position_type: PositionType::Absolute,
                bottom: px(14),
                left: px(18),
                padding: UiRect::axes(px(14), px(8)),
                ..default()
            })
            .bg_color(rgb(NAVY));
        s.with_child(|t| {
            t.insert_bundle((Field::Course, font.text("", 17., ICE, false)));
        });
    });
    ui.with_child(|panel| {
        panel.insert_bundle(Panel::Message).set_node(Node {
            position_type: PositionType::Absolute,
            top: percent(21),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        });
        panel.with_child(|b| {
            b.flex_column()
                .align_items_center()
                .padding_all_px(16.)
                .bg_color(rgb(NAVY));
            b.with_child(|row| {
                row.insert_bundle(Panel::Lights).column_gap_px(12.);
                for i in 0..3 {
                    row.with_child(|c| {
                        c.size_px(38., 38.)
                            .border_radius_all_px(19.)
                            .bg_color(rgb(0x344256))
                            .insert_bundle(Light(i));
                    });
                }
            });
            b.with_child(|t| {
                t.insert_bundle((Field::Message, font.text("", 32., GOLD, true)));
            });
        });
    });
    ui.build();
}

fn equipment(d: &crate::race::Driver) -> String {
    if d.out && d.cooldown > 0. {
        return format!("HELI    /    RELOAD  {:.1}", d.cooldown);
    }
    if d.out || d.weapon == Some(Weapon::Seeker) {
        let label = if d.out { "HELI" } else { "SEEKER" };
        let pct = (d.lock.time / d.lock_duration() * 100.) as u32;
        return if pct >= 100 {
            format!("{label}    /    FIRE!")
        } else {
            format!("{label}    /    LOCK   {pct}%")
        };
    }
    if d.boost > 0. {
        return "LAUNCH BOOST".into();
    }
    if let Some(w) = d.weapon {
        format!("{}   x{}     /     {} HP", w.name(), d.ammo, d.hp)
    } else {
        format!(
            "{:.0} KM/H     /     {} HP",
            d.velocity.length() * 3.6,
            d.hp
        )
    }
}

pub fn update(
    race: Res<Race>,
    seats: Res<Seats>,
    window: Single<&Window>,
    mut scale: ResMut<UiScale>,
    mut panels: Query<(&Panel, &mut Node)>,
    mut labels: Query<(&Field, &mut Text)>,
    mut lights: Query<(&Light, &mut BackgroundColor)>,
) {
    let factor = (window.width() / 1280.).min(window.height() / 720.);
    if scale.0 != factor && factor > 0. {
        scale.0 = factor;
    }
    let lobby = race.phase == Phase::Lobby;
    let message = match race.phase {
        Phase::Countdown => "LAUNCH ON GREEN".to_owned(),
        Phase::Racing if race.elapsed < 0.7 => "GO!".to_owned(),
        Phase::Result(Some(i)) => format!("{}   +1", NAMES[i].to_uppercase()),
        Phase::Result(None) => "WIPEOUT    /    NO POINT".to_owned(),
        Phase::Winner(i) => format!(
            "{} WINS!     /     ENTER TO REMATCH",
            NAMES[i].to_uppercase()
        ),
        _ => String::new(),
    };
    for (panel, mut node) in &mut panels {
        let show = match panel {
            Panel::Lobby => lobby,
            Panel::Hud => !lobby,
            Panel::Message => !message.is_empty(),
            Panel::Lights => race.phase == Phase::Countdown || race.phase == Phase::Racing,
        };
        let display = if show { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    for (light, mut bg) in &mut lights {
        bg.0 = rgb(if race.phase == Phase::Racing {
            0x1add83
        } else if race.elapsed >= light.0 as f32 {
            0xff3838
        } else {
            0x394251
        });
    }
    for (field, mut text) in &mut labels {
        let value = match *field {
            Field::Message => message.clone(),
            Field::Roster(i) => match seats.0[i] {
                Some(Device::Wasd) => "WASD".to_owned(),
                Some(Device::Arrows) => "ARROWS".to_owned(),
                Some(Device::Pad(_)) => format!("PAD {}", i + 1),
                None if i == 0 && seats.0.iter().all(Option::is_none) => "SOLO".to_owned(),
                None => "CPU".to_owned(),
            },
            Field::Score(i) => format!(
                "{}   {}    {}/5",
                if seats.0[i].is_some() {
                    format!("P{}", i + 1)
                } else {
                    "CPU".into()
                },
                NAMES[i].to_uppercase(),
                race.scores[i]
            ),
            Field::Equipment(i) => equipment(&race.drivers[i]),
            Field::Course => {
                let d = &race.drivers[race.leader().unwrap_or(0)];
                format!(
                    "{}    /    ROUND {:02}    /    {:?}    /    ESC  MENU",
                    if race.track.high {
                        "HIGHLINE"
                    } else {
                        "BREAKWATER"
                    },
                    race.round,
                    race.track.surface(d.progress)
                )
                .to_uppercase()
            }
        };
        if text.0 != value {
            text.0 = value;
        }
    }
}
