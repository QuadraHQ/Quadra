use adw::prelude::*;

#[derive(Clone)]
pub struct FieldRow {
    pub row: adw::PreferencesRow,
    pub entry: gtk::Entry,
    content: gtk::Box,
}

impl FieldRow {
    pub fn new(text: &str, placeholder: &str) -> Self {
        let entry = gtk::Entry::builder()
            .text(text)
            .placeholder_text(placeholder)
            .css_classes(["monospace"])
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        content.append(&entry);
        let row = adw::PreferencesRow::builder()
            .activatable(false)
            .focusable(false)
            .child(&content)
            .build();
        Self {
            row,
            entry,
            content,
        }
    }

    pub fn add_prefix(&self, widget: &impl IsA<gtk::Widget>) {
        self.content.prepend(widget);
    }

    pub fn add_suffix(&self, widget: &impl IsA<gtk::Widget>) {
        self.content.append(widget);
    }
}
