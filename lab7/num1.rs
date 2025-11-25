use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u32,
    pub month: u8,
    pub day: u8,
}

impl Date {
    pub fn new(year: u32, month: u8, day: u8) -> Result<Self, String> {
        if month < 1 || month > 12 || day < 1 || day > 31 {
            return Err("Некорректная дата".to_string());
        }
        Ok(Self { year, month, day })
    }

    pub fn days_since(&self, other: &Date) -> i32 {
        (self.year as i32 - other.year as i32) * 365 +
            (self.month as i32 - other.month as i32) * 31 +
            (self.day as i32 - other.day as i32)
    }

    pub fn is_before(&self, other: &Date) -> bool {
        self < other
    }
}

#[derive(Debug, Clone)]
pub struct Task {
    pub title: String,
    pub priority: u8,
    pub deadline: Date,
    pub category: String,
}

impl Task {
    pub fn new(title: &str, priority: u8, deadline: Date, category: &str) -> Self {
        Self {
            title: title.to_string(),
            priority,
            deadline,
            category: category.to_string(),
        }
    }

    pub fn is_expired(&self, today: &Date) -> bool {
        self.deadline.is_before(today)
    }
}

#[derive(Debug, Default)]
pub struct Planner {
    pub tasks: Vec<Task>,
}

impl Planner {
    pub fn add(&mut self, task: Task) {
        self.tasks.push(task);
    }

    pub fn expired(&self, today: &Date) -> Vec<&Task> {
        self.tasks.iter().filter(|task| task.is_expired(today)).collect()
    }

    pub fn top_priority(&self) -> Option<&Task> {
        self.tasks.iter().max_by_key(|task| task.priority)
    }

     pub fn top_priority_not_exired(&self, today: &Date) -> Option<&Task> {
        self.tasks.iter().filter(|task| !task.is_expired(today)).max_by_key(|task| task.priority)
    }


    pub fn tasks_by_category(&self, category: &str) -> Result<Vec<&Task>, String> {
        let tasks: Vec<&Task> = self.tasks.iter().filter(|task| task.category == category).collect();
        if tasks.is_empty() {
            Err(format!("Нет задач в категории {}", category))
        } else {
            Ok(tasks)
        }
    }

    pub fn next_task(&self, today: &Date) -> Option<&Task> {
        self.tasks.iter().filter(|task| !task.is_expired(today)).min_by_key(|task| task.deadline.days_since(today))
    }

    pub fn categories(&self) -> HashSet<String> {
        self.tasks.iter().map(|task| task.category.clone()).collect()
    }

    pub fn group_by_category(&self) -> HashMap<String, Vec<&Task>> {
        let mut grouped: HashMap<String, Vec<&Task>> = HashMap::new();
        for task in &self.tasks {
            grouped.entry(task.category.clone()).or_insert_with(Vec::new).push(task);
        }
        grouped
    }
}

impl IntoIterator for Planner {
    type Item = Task;
    type IntoIter = std::vec::IntoIter<Task>;

    fn into_iter(self) -> Self::IntoIter {
        self.tasks.into_iter()
    }
}

impl<'a> IntoIterator for &'a Planner {
    type Item = &'a Task;
    type IntoIter = std::slice::Iter<'a, Task>;

    fn into_iter(self) -> Self::IntoIter {
        self.tasks.iter()
    }
}

fn main() {
    let today = Date::new(2025, 11, 23).unwrap();
    let d1 = Date::new(2025, 12, 10).unwrap();
    let d2 = Date::new(2025, 11, 15).unwrap();
    let d3 = Date::new(2026, 1, 5).unwrap();
    let d4 = Date::new(2025, 10, 20).unwrap();

    let task1 = Task::new("Купить продукты", 3, d1, "Личное");
    let task2 = Task::new("Закончить отчет", 5, d2, "Работа");
    let task3 = Task::new("Подготовиться к экзамену", 7, d3, "Учеба");
    let task4 = Task::new("Проверить почту", 2, d4, "Личное");

    let mut planner = Planner::default();
    planner.add(task1);
    planner.add(task2);
    planner.add(task3);
    planner.add(task4);

    println!("Все задачи:");
    for task in &planner {
        println!("{:?}", task);
    }

    let expired_tasks = planner.expired(&today);
    println!("\nПросроченные задачи:");
    for task in expired_tasks {
        println!("{:?}", task);
    }

    let next_task = planner.next_task(&today);
    println!("\nБлижайшая задача:");
    match next_task {
        Some(task) => println!("{:?}", task),
        None => println!("Нет ближайших задач"),
    }

   let grouped_tasks = planner.group_by_category();
    println!("\nКатегории и количество задач:");
    for (category, tasks) in grouped_tasks {
        println!("{}: {}", category, tasks.len());
    }


    match planner.tasks_by_category("Отдых") {
        Ok(tasks) => println!("Задачи в категории Отдых: {:?}", tasks),
        Err(err) => println!("{}", err),
    }

    println!("\nИспользование into_iter():");
    for task in planner {
        println!("{:?}", task);
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    fn date(y: u32, m: u8, d: u8) -> Date {
        Date::new(y, m, d).unwrap()
    }

    #[test]
    fn test_date_creation_and_comparison() {
        let d1 = Date::new(2025, 10, 10).unwrap();
        let d2 = Date::new(2025, 10, 11).unwrap();
        assert!(d1.is_before(&d2));
        assert_eq!(d2.days_since(&d1), 1);
    }

    #[test]
    fn test_invalid_date() {
        assert!(Date::new(2025, 13, 5).is_err());
        assert!(Date::new(2025, 2, 32).is_err());
    }

    #[test]
    fn test_task_expired() {
        let t = Task::new("Test", 5, date(2024, 5, 5), "work");
        assert!(t.is_expired(&date(2025, 1, 1)));
    }

    #[test]
    fn test_planner_add_and_iter() {
        let mut planner = Planner::default();
        planner.add(Task::new("A", 2, date(2025, 5, 5), "school"));
        planner.add(Task::new("B", 5, date(2025, 6, 6), "work"));
        assert_eq!(planner.tasks.len(), 2);
        let titles: Vec<_> = (&planner).into_iter().map(|t| &t.title).collect();
        assert_eq!(titles, vec!["A", "B"]);
    }

    #[test]
    fn test_expired_and_next_task() {
        let mut planner = Planner::default();
        planner.add(Task::new("Past", 1, date(2024, 1, 1), "misc"));
        planner.add(Task::new("Future", 1, date(2026, 1, 1), "misc"));
        let today = date(2025, 1, 1);
        let expired = planner.expired(&today);
        assert_eq!(expired.len(), 1);
        assert_eq!(planner.next_task(&today).unwrap().title, "Future");
    }

    #[test]
    fn test_tasks_by_category() {
        let mut planner = Planner::default();
        planner.add(Task::new("A", 3, date(2025, 2, 2), "work"));
        planner.add(Task::new("B", 1, date(2025, 3, 3), "home"));
        let res = planner.tasks_by_category("work").unwrap();
        assert_eq!(res.len(), 1);
        assert!(planner.tasks_by_category("missing").is_err());
    }

    #[test]
    fn test_group_by_category_and_categories() {
        let mut planner = Planner::default();
        planner.add(Task::new("A", 2, date(2025, 2, 2), "work"));
        planner.add(Task::new("B", 3, date(2025, 3, 3), "school"));
        let cats = planner.categories();
        assert_eq!(cats.len(), 2);
        let grouped = planner.group_by_category();
        assert_eq!(grouped["work"][0].title, "A");
    }

    #[test]
    fn test_top_priority() {
        let mut planner = Planner::default();
        planner.add(Task::new("Low", 1, date(2025, 2, 2), "misc"));
        planner.add(Task::new("High", 10, date(2025, 3, 3), "misc"));
        assert_eq!(planner.top_priority().unwrap().title, "High");
    }
}
