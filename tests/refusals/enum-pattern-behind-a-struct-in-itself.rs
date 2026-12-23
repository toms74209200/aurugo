struct Task {
    next: Option<&'static Task>,
    step: Step,
}

enum Step {
    Wait,
    Run(u8),
}

fn is_waiting(task: &Task) -> bool {
    match task {
        Task { next: Some(Task { next: Some(Task { step, .. }), .. }), .. } => true,
        Task {
            next: Some(Task {
                next: Some(Task { step: Step::Run(1), .. }),
                ..
            }),
            ..
        } => true,
        _ => false,
    }
}
