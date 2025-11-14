// TODO 1: Define Priority enum with variants: Low, Medium, High, Urgent
// Look up enum definition in Rust documentation
#[derive(Debug, Clone, PartialEq)]
pub enum Priority {
    Low,
    // TODO: Add Medium, High, Urgent variants
}

// TODO 2: Define Status enum with variants: Todo, InProgress, Review, Done
// Look up enum definition in Rust documentation
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Todo,
    // TODO: Add InProgress, Review, Done variants
}

// TODO 3: Define Task struct with the following fields:
// - title: String
// - description: String
// - priority: Priority
// - status: Status
// - assignee: Option<String>
// Look up struct definition and Option<T> in Rust documentation
#[derive(Debug, Clone)]
pub struct Task {
    pub title: String,
    // TODO: Add remaining fields
}

impl Task {
    // TODO 4: Implement new() function to create a new Task
    // Parameters: title, description, priority
    // Default status should be Todo, assignee should be None
    // Look up struct initialization in Rust documentation
    pub fn new(_title: &str, _description: &str, _priority: Priority) -> Self {
        Self {
            title: String::new(),
            // TODO: Initialize other fields
        }
    }

    // TODO 5: Implement with_assignee() function
    // Same as new() but also takes an assignee name
    // Look up Option::Some() in Rust documentation
    pub fn with_assignee(
        _title: &str,
        _description: &str,
        _priority: Priority,
        _assignee: &str,
    ) -> Self {
        Self {
            title: String::new(),
            // TODO: Initialize all fields including assignee
        }
    }

    pub fn get_title(&self) -> &str {
        &self.title
    }

    pub fn get_description(&self) -> &str {
        // TODO: Return reference to description
        ""
    }

    pub fn get_priority(&self) -> &Priority {
        // TODO: Return reference to priority
        &Priority::Low
    }

    pub fn get_status(&self) -> &Status {
        // TODO: Return reference to status
        &Status::Todo
    }

    pub fn get_assignee(&self) -> &Option<String> {
        // TODO: Return reference to assignee
        &None
    }

    // TODO 6: Implement mark_in_progress() method
    // Change the status field to Status::InProgress
    // This needs &mut self because we're modifying the task
    pub fn mark_in_progress(&mut self) {
        // TODO: Set status to InProgress
    }

    // TODO 7: Implement mark_done() method
    // Change the status field to Status::Done
    pub fn mark_done(&mut self) {
        // TODO: Set status to Done
    }

    // TODO 8: Implement is_completed() method
    // Return true if status is Done, false otherwise
    // Look up pattern matching with enums in Rust documentation
    pub fn is_completed(&self) -> bool {
        false
    }

    // TODO 9: Implement priority_level() method
    // Return a number representing priority: Low=1, Medium=2, High=3, Urgent=4
    // Use pattern matching on the priority enum
    pub fn priority_level(&self) -> u8 {
        0
    }
}
