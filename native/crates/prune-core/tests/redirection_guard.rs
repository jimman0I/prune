//! The guard of the elevated copy against folder links made without
//! administrator rights. It cannot be turned off again, so it is only ever
//! switched on in a child process started for that.
#![cfg(windows)]
use prune_core::redirection_guard;
use prune_core::uninstall::elevate;

const CHILD: &str = "PRUNE_TEST_GUARD_CHILD";

#[test]
fn a_process_that_turns_the_guard_on_has_it_on() {
    if let Ok(through) = std::env::var(CHILD) {
        assert!(!redirection_guard::enabled(), "off until asked for");
        assert!(redirection_guard::enable(), "Windows refused it");
        assert!(redirection_guard::enabled());
        // For a check by hand: a file behind a link made without admin rights.
        if !through.is_empty() {
            println!("read through the link: {:?}", std::fs::read(&through).map(|b| b.len()));
        }
        return;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "a_process_that_turns_the_guard_on_has_it_on", "--nocapture"])
        .env(CHILD, "")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success() && said.contains("1 passed"), "{said}");
    assert!(!redirection_guard::enabled(), "this process was left as it was");
}

#[test]
fn the_elevated_copy_turns_it_on_only_for_a_request_that_is_the_one_it_was_started_for() {
    let dir = std::env::temp_dir().join(format!("PruneTest-guard-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (request, response) = (dir.join("request.json"), dir.join("response.json"));
    std::fs::write(&request, b"{}").unwrap();

    let mut turned_on = 0;
    assert_eq!(elevate::serve_guarded(&request, &response, &"0".repeat(64), || turned_on += 1), 3);
    assert_eq!(turned_on, 0, "a swapped request is refused first");

    // A request nothing can be made of is enough: nothing is acted on.
    let sha = elevate::request_hash(b"{}");
    assert_eq!(elevate::serve_guarded(&request, &response, &sha, || turned_on += 1), 1);
    assert_eq!(turned_on, 1);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn nothing_is_done_when_the_answer_could_not_be_written_afterwards() {
    let dir = std::env::temp_dir().join(format!("PruneTest-guard-answer-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("answers")).unwrap();
    let key = format!(r"HKCU\Software\PruneTest-{:x}", std::process::id());
    let file = dir.join("add.reg");
    let words =
        format!("Windows Registry Editor Version 5.00\r\n\r\n[{}]\r\n", key.replace("HKCU", "HKEY_CURRENT_USER"));
    std::fs::write(&file, words).unwrap();
    let request = dir.join("request.json");
    let body =
        serde_json::to_vec(&elevate::ElevatedRequest::RestoreRegistry { files: vec![file.display().to_string()] })
            .unwrap();
    std::fs::write(&request, &body).unwrap();

    // Behind a link the guard refuses, the folder cannot be reached at all:
    // taking it away stands in for that.
    let answers = dir.join("answers");
    let code = elevate::serve_guarded(&request, &answers.join("response.json"), &elevate::request_hash(&body), || {
        std::fs::remove_dir(&answers).unwrap()
    });
    let there = std::process::Command::new("reg").args(["query", &key]).output().unwrap().status.success();
    let _ = std::process::Command::new("reg").args(["delete", &key, "/f"]).output();
    std::fs::remove_dir_all(dir).unwrap();
    assert_eq!(code, 2);
    assert!(!there, "the work was done although no answer could follow it");
}
