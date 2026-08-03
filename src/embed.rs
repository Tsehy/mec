use serde::Serialize;

#[derive(Serialize)]
pub struct Body {
    fields: Vec<Field>,
    title: String,
    color: u32, // hex color code converted to decimal
}

impl Body {
    pub fn new(title: String, color: u32) -> Self {
        Body {
            fields: Vec::new(),
            title,
            color,
        }
    }

    pub fn add_field(&mut self, name: String, value: String, inline: bool) {
        self.fields.push(Field {
            name,
            value,
            inline,
        });
    }
}

#[derive(Serialize)]
pub struct Field {
    name: String,
    value: String,
    inline: bool,
}
