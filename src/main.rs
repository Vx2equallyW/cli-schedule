use std::io;

use reqwest;
use serde::Deserialize;
use chrono::{NaiveDate, Utc, Days};

#[derive(Deserialize)]
struct RawLesson {
    lesson_number: String,
    place: String,
    subgroup: String,
    teacher_name: String,
    subject: String,
    r#type: String,
    date_lesson: String
}

#[derive(Clone)]
struct Lesson {
    date: NaiveDate,
    number: u8,
    variant: String,
    subject: String,
    subgroup: u8,
    place: String,
    teacher: String
}

impl From<RawLesson> for Lesson {
    fn from(raw_lesson: RawLesson) -> Self {
        Lesson {
            date: NaiveDate::parse_from_str(raw_lesson.date_lesson.as_str(), "%Y-%m-%d").unwrap(),
            number: raw_lesson.lesson_number.parse().unwrap(),
            variant: raw_lesson.r#type.clone(),
            subject: raw_lesson.subject.clone(),
            subgroup: raw_lesson.subgroup.parse().unwrap(),
            place: raw_lesson.place.clone(),
            teacher: raw_lesson.teacher_name.clone()
        }
    }
}

pub trait FromRawLesson<T> 
{
    fn from_raw_lesson(self) -> T;
} 

impl FromRawLesson<Vec<Lesson>> for Vec<RawLesson>
{
    fn from_raw_lesson(self) -> Vec<Lesson> {
        let mut lessons: Vec<Lesson> = vec![];
        for raw_lesson in self {
            lessons.push(raw_lesson.into());
        }
        lessons
    }
}

fn get_json_responce(url: &str) -> reqwest::blocking::Response {
    match reqwest::blocking::get(url) {
        Ok(req) => req,
        Err(e) => panic!("{e}")
    }
}

fn get_raw_lessons(resp: reqwest::blocking::Response) -> Vec<RawLesson> {
    match resp.json() {
        Ok(raw_ls) => raw_ls,
        Err(e) => panic!("{e}")
    }
}

impl Lesson {

    fn display(&self) -> String {
        format!("Дата: {}\n\
            Время: {}\n\
            {} {}\n\
            Кабинет: {}\n\
            Преподаватель: {}",
            self.date,
            match self.number {
                1_u8 => "9:00 - 10:35",
                2_u8 => "10:50 - 12:25",
                3_u8 => "13:20 - 14:55",
                4_u8 => "15:10 - 16:45",
                5_u8 => "17:00 - 18:35",
                6_u8 => "18:45 - 20:20",
                7_u8 => "20:25 - 22:00",
                _ => "Неправильно указано время"
            },
            self.variant, self.subject,
            self.place,
            self.teacher
        )
    }
}

fn get_lessons(url: &str) -> Vec<Lesson> {
    get_raw_lessons(get_json_responce(url)).from_raw_lesson()
}

fn main() {
    let url = "https://portal.kuzstu.ru/api/student_schedule?group_id=6759";

    let lessons = get_lessons(url);

    let current_date: NaiveDate = Utc::now().naive_utc().into();
    let prev_date: NaiveDate = current_date.clone().checked_sub_days(Days::new(1)).unwrap();
    let next_date: NaiveDate = current_date.clone().checked_add_days(Days::new(1)).unwrap();

    let mut prev_lessons: Vec<Lesson> = vec![];
    let mut current_lessons: Vec<Lesson> = vec![];
    let mut next_lessons: Vec<Lesson> = vec![];

    for lesson in lessons {
        if lesson.date == prev_date && (lesson.subgroup == 0_u8 || lesson.subgroup == 1_u8) {
            prev_lessons.push(lesson.clone());
        }
        if lesson.date == current_date && (lesson.subgroup == 0_u8 || lesson.subgroup == 1_u8) {
            current_lessons.push(lesson.clone());
        }
        if lesson.date == next_date && (lesson.subgroup == 0_u8 || lesson.subgroup == 1_u8) {
            next_lessons.push(lesson.clone());
        }
    }

    println!("Пары предыдущего дня ({})", prev_date);
    for lesson in prev_lessons {
        println!("{}", lesson.display());
        println!();
    }

    println!("\n===========================================================\n");

    println!("Пары сегодняшнего дня ({})", current_date);
    for lesson in current_lessons {
        println!("{}", lesson.display());
        println!();
    }

    println!("\n===========================================================\n");

    println!("Пары следующего дня ({})", next_date);
    for lesson in next_lessons {
        println!("{}", lesson.display());
        println!();
    }

    let mut _input = String::default();
    let _ =io::stdin().read_line(&mut _input);

}
