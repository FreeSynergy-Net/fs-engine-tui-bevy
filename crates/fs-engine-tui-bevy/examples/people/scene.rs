//! The people scene of the terminal examples, all SAMPLE DATA, no host: a table of people on the left (columns Name, Role, Mail; the rows are
//! windowed, the selected row is marked, a column head says its sort) and the detail page of the selected person on the right.
//!
//! Pattern: Model with a scene builder – the state (selection, offset, sort column) changes by `Key`s and presses; `scene` makes the checked-able
//! scene of the window of the given size in cells.

use fs_core_engine::{
    BlockName, DisplayText, Geometry, Gesture, LookName, Node, NodeId, Scene, SlotName, SlotValue,
    TrustedLayer,
};

const BASE: [(&str, &str, &str, &str); 6] = [
    (
        "Ada Lovelace",
        "Mathematician",
        "ada",
        "wrote the first program",
    ),
    ("Grace Hopper", "Admiral", "grace", "found the first bug"),
    ("Alan Turing", "Logician", "alan", "asked if machines think"),
    (
        "Margaret Hamilton",
        "Engineer",
        "margaret",
        "led the flight software",
    ),
    ("Edsger Dijkstra", "Scientist", "edsger", "shortest paths"),
    (
        "Katherine Johnson",
        "Mathematician",
        "katherine",
        "computed the orbits",
    ),
];

/// One sample person.
#[derive(Clone)]
pub struct Person {
    pub name: String,
    pub role: String,
    pub mail: String,
    pub note: String,
}

/// The columns the list can be sorted by (keys 1, 2, 3).
const COLUMNS: [&str; 3] = ["Name", "Role", "Mail"];

/// The state of the window.
pub struct People {
    all: Vec<Person>,
    pub selected: usize,
    pub offset: usize,
    sort: Option<(usize, bool)>,
    pub columns: u32,
    pub rows: u32,
}

impl People {
    pub fn new() -> Self {
        let all = (0..30)
            .map(|n| {
                let (name, role, mail, note) = BASE[n % 6];
                let round = n / 6;
                let suffix = if round == 0 {
                    String::new()
                } else {
                    format!(" {}", round + 1)
                };
                Person {
                    name: format!("{name}{suffix}"),
                    role: role.to_owned(),
                    mail: format!(
                        "{mail}{}@example.org",
                        if round == 0 {
                            String::new()
                        } else {
                            (round + 1).to_string()
                        }
                    ),
                    note: note.to_owned(),
                }
            })
            .collect();
        Self {
            all,
            selected: 0,
            offset: 0,
            sort: None,
            columns: 100,
            rows: 28,
        }
    }

    fn visible(&self) -> usize {
        usize::try_from(self.rows)
            .unwrap_or(1)
            .saturating_sub(2)
            .max(1)
    }

    fn sorted(&self) -> Vec<&Person> {
        let mut list: Vec<&Person> = self.all.iter().collect();
        if let Some((column, up)) = self.sort {
            let key = |p: &Person| match column {
                0 => p.name.clone(),
                1 => p.role.clone(),
                _ => p.mail.clone(),
            };
            list.sort_by_key(|p| key(p));
            if !up {
                list.reverse();
            }
        }
        list
    }

    fn keep_visible(&mut self) {
        let shown = self.visible();
        if self.selected < self.offset {
            self.offset = self.selected;
        } else if self.selected >= self.offset + shown {
            self.offset = self.selected + 1 - shown;
        }
    }

    /// Applies one gesture; true when something changed.
    pub fn apply(
        &mut self,
        gesture: &Gesture,
        row_at_press: impl Fn(i32) -> Option<usize>,
    ) -> bool {
        let last = self.all.len() - 1;
        match gesture {
            Gesture::Key { key, .. } => match key.as_str() {
                "arrow-down" => self.selected = (self.selected + 1).min(last),
                "arrow-up" => self.selected = self.selected.saturating_sub(1),
                "page-down" => self.selected = (self.selected + self.visible()).min(last),
                "page-up" => self.selected = self.selected.saturating_sub(self.visible()),
                "home" => self.selected = 0,
                "end" => self.selected = last,
                _ => return false,
            },
            Gesture::TextInput(text) => match text.as_str() {
                "1" | "2" | "3" => {
                    let column = usize::from(text.as_str().as_bytes()[0] - b'1');
                    self.sort = match self.sort {
                        Some((c, true)) if c == column => Some((column, false)),
                        _ => Some((column, true)),
                    };
                }
                "0" => self.sort = None,
                _ => return false,
            },
            Gesture::Press(point) => match row_at_press(point.y) {
                Some(row) if self.offset + row <= last => self.selected = self.offset + row,
                _ => return false,
            },
            Gesture::Scroll { vertical, .. } => {
                let max_offset = self.all.len().saturating_sub(self.visible());
                let moved = i64::try_from(self.offset).unwrap_or(0) + i64::from(*vertical);
                self.offset = usize::try_from(moved.max(0)).unwrap_or(0).min(max_offset);
                return true;
            }
            _ => return false,
        }
        self.keep_visible();
        true
    }

    /// The window rows a table row can be pressed on: the first data row sits two lines below the top (head and rule).
    pub fn row_at(y: i32) -> Option<usize> {
        usize::try_from(y - 2).ok()
    }

    pub fn scene(&self) -> Scene {
        let (columns, rows) = (self.columns.max(40), self.rows.max(8));
        let left = columns * 3 / 5;
        let geometry = |x: u32, y: u32, w: u32, h: u32| {
            Geometry::new(
                i32::try_from(x).unwrap_or(0),
                i32::try_from(y).unwrap_or(0),
                w,
                h,
            )
            .expect("geometry")
        };
        let node = |id: u64, block: &str, g: Geometry| {
            Node::new(NodeId::new(id), BlockName::parse(block).expect("block"), g)
        };
        let text = |value: &str| SlotValue::Text(DisplayText::new(value).expect("text"));
        let slot = |name: &str| SlotName::parse(name).expect("slot");
        let label = |id: u64, value: &str| {
            node(id, "item", geometry(0, 0, 1, 1)).with_slot(slot("label"), text(value))
        };
        let sorted = self.sorted();
        let heads: Vec<Node> = COLUMNS
            .iter()
            .enumerate()
            .map(|(n, name)| {
                let mark = match self.sort {
                    Some((c, up)) if c == n => {
                        if up {
                            " \u{25b2}"
                        } else {
                            " \u{25bc}"
                        }
                    }
                    _ => "",
                };
                label(100 + n as u64, &format!("{} {name}{mark}", n + 1))
            })
            .collect();
        let shown = self.visible();
        let body: Vec<Node> = sorted
            .iter()
            .enumerate()
            .skip(self.offset)
            .take(shown)
            .map(|(index, person)| {
                let marker = if index == self.selected { "> " } else { "  " };
                let cells = vec![
                    label(
                        1000 + index as u64 * 4 + 1,
                        &format!("{marker}{}", person.name),
                    ),
                    label(1000 + index as u64 * 4 + 2, &person.role),
                    label(1000 + index as u64 * 4 + 3, &person.mail),
                ];
                node(500 + index as u64, "item", geometry(0, 0, 1, 1))
                    .with_slot(slot("cells"), SlotValue::List(cells))
            })
            .collect();
        let table = node(2, "table", geometry(0, 0, left, rows))
            .with_slot(slot("columns"), SlotValue::List(heads))
            .with_slot(slot("rows"), SlotValue::List(body));
        let person = sorted.get(self.selected).copied().unwrap_or(&self.all[0]);
        let fields = vec![
            node(300, "item", geometry(0, 0, 1, 1))
                .with_slot(slot("label"), text("Role"))
                .with_slot(slot("value"), text(&person.role)),
            node(301, "item", geometry(0, 0, 1, 1))
                .with_slot(slot("label"), text("Mail"))
                .with_slot(slot("value"), text(&person.mail)),
            node(302, "item", geometry(0, 0, 1, 1))
                .with_slot(slot("label"), text("Note"))
                .with_slot(slot("value"), text(&person.note)),
        ];
        let detail = node(
            3,
            "detail-page",
            geometry(left + 1, 0, columns - left - 1, rows),
        )
        .with_slot(slot("title"), text(&person.name))
        .with_slot(
            slot("summary"),
            text(&format!("{} of {}", self.selected + 1, self.all.len())),
        )
        .with_slot(slot("fields"), SlotValue::List(fields));
        let root = node(1, "split", geometry(0, 0, columns, rows))
            .with_child(table)
            .with_child(detail);
        Scene::new(
            LookName::parse("default").expect("look"),
            root,
            TrustedLayer::empty(),
        )
    }
}
