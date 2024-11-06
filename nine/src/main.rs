use std::collections::HashMap;
use std::io;

fn main() {
    let mut student_grades: HashMap<String, HashMap<String, u8>> = HashMap::new();

    let mut num_students = String::new();
    println!("Enter the number of students:");
    io::stdin().read_line(&mut num_students).expect("Failed to read input");
    let num_students: usize = num_students.trim().parse().expect("Invalid input");

    for _ in 0..num_students {
        let mut student_name = String::new();
        println!("Enter student's name:");
        io::stdin().read_line(&mut student_name).expect("Failed to read input");
        let student_name = student_name.trim().to_string();

        let mut subjects = HashMap::new();
        let mut num_subjects = String::new();
        println!("Enter the number of subjects for {}:", student_name);
        io::stdin().read_line(&mut num_subjects).expect("Failed to read input");
        let num_subjects: usize = num_subjects.trim().parse().expect("Invalid input");

        for _ in 0..num_subjects {
            let mut subject_name = String::new();
            println!("Enter subject name:");
            io::stdin().read_line(&mut subject_name).expect("Failed to read input");
            let subject_name = subject_name.trim().to_string();

            let mut marks = String::new();
            println!("Enter marks for {}:", subject_name);
            io::stdin().read_line(&mut marks).expect("Failed to read input");
            let marks: u8 = marks.trim().parse().expect("Invalid marks");

            subjects.insert(subject_name, marks);
        }

        student_grades.insert(student_name, subjects);
    }

    // Accessing and printing grades
    for (student, grades) in &student_grades {
        println!("{}'s grades:", student);
        for (subject, grade) in grades {
            println!("  {}: {}", subject, grade);
        }
    }
}
