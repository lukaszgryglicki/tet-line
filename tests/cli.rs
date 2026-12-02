use std::process::Command;

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_tet-line"));
    command.env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY");
    command
}

#[test]
fn help_and_argument_errors_do_not_need_a_display_or_tet() {
    let directory = tempfile::tempdir().unwrap();
    let help = command()
        .env("PATH", directory.path())
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("Usage: tet-line"));
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("--anim 'ANIM_FROM;ANIM_TO;FRAMES;SECONDS'")
    );
    for option in [
        "--mp4=FILE.mp4",
        "--lossy",
        "--yaw DEGREES",
        "--pitch DEGREES",
        "--auto-rotation",
        "--auto-scale-frames",
        "--tet-prec N",
        "--console",
        "pen(b,h) is b^^^h; plog(b,z) is the height h and proot(z,h) the base b",
        "zer(a,b) (or hyp0) is a\u{2218}b, and zlog(a,c) = c - 1",
        "lzer(x,y,b) = log_b(b^x + b^y)",
        "lzinv(x,y,b) = log_b(b^x - b^y)",
    ] {
        assert!(String::from_utf8_lossy(&help.stdout).contains(option));
    }
    assert!(help.stderr.is_empty());
    for args in [
        vec![],
        vec!["2", "NaN", "0", "0", "1", "0"],
        vec!["2", "0", "0", "0", "1", "0", "1"],
        vec!["x^^", "0", "0", "1", "0"],
        vec!["x^^^", "0", "0", "1", "0"],
        vec!["2^^^^x", "0", "0", "1", "0"],
        vec!["x\u{2218}", "0", "0", "1", "0"],
        vec!["lzer(x,x)", "0", "0", "1", "0"],
        vec!["zlog(x)", "0", "0", "1", "0"],
        vec!["sin(x,x)", "0", "0", "1", "0"],
        vec!["--expr=", "0", "0", "1", "0"],
        vec!["x", "0", "NaN", "1", "0"],
        vec!["x", "0", "1", "--anim", "1;2;1;5"],
        vec!["x", "0", "1", "--anim=1;2;3"],
        vec!["x", "0", "1", "--anim"],
        vec!["x", "0", "1", "--yaw"],
        vec!["x", "0", "1", "--mp4=line.mp4"],
        vec!["x", "0", "1", "--lossy"],
        vec!["x", "0", "1", "--auto-scale-frames"],
        vec!["x", "0", "1", "--tet-prec"],
        vec!["x", "0", "1", "--tet-prec", "0"],
        vec!["x", "0", "1", "--tet-prec=16"],
    ] {
        let output = command()
            .env("PATH", directory.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.starts_with("error:"));
        assert!(!stderr.contains("Calculating"));
    }
}

#[test]
fn missing_tet_fails_before_opening_a_window() {
    let directory = tempfile::tempdir().unwrap();
    for args in [
        vec!["2", "0", "0", "0", "1", "0", "2"],
        vec!["x^^x-x^x+x", "1", "0", "2", "0", "2"],
        vec!["ate(2,x)-ssrt(x,2)", "1", "0", "2", "0", "2"],
        vec!["e^^^x", "1", "0", "2", "0", "2"],
        vec!["plog(2,x)-proot(x,2)+pen(2,x)", "1", "0", "2", "0", "2"],
    ] {
        let output = command()
            .env("PATH", directory.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&output.stderr)
            .contains("ensure the tet executable is on PATH"));
    }
}

#[cfg(unix)]
#[test]
fn all_failed_samples_report_the_solver_error_without_opening_a_window() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let program = directory.path().join("tet");
    std::fs::write(
        &program,
        "#!/bin/sh\necho 'unsupported height' >&2\nexit 1\n",
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    for args in [
        vec!["2", "0", "-3", "0", "-2", "0", "2"],
        vec!["sin(x^^x)+x", "-3", "0", "-2", "0", "2"],
    ] {
        let output = command()
            .env("PATH", directory.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("unsupported height"));
        assert!(stderr.contains("no finite values"));
    }
}

#[cfg(unix)]
#[test]
fn coordinate_expressions_run_tet_before_the_calculation_starts() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let program = directory.path().join("tet");
    std::fs::write(
        &program,
        "#!/bin/sh\necho \"$@\" > \"$0.args\"\n\
         [ \"$4\" = 2 ] || { echo 'unsupported height' >&2; exit 1; }\n\
         echo '1.8371173070873836 0'\n",
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let run = |path: &std::path::Path, args: &[&str]| {
        let output = command().env("PATH", path).args(args).output().unwrap();
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };

    let (code, stderr) = run(directory.path(), &["1/0", "1.5^^2", "0", "3", "0", "2"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("sample 1 at x=1.8371173070873836+0i"));
    assert!(stderr.contains("no finite values"));
    assert_eq!(
        std::fs::read_to_string(directory.path().join("tet.args")).unwrap(),
        "13 1.5 0 2 0\n"
    );

    let (code, stderr) = run(directory.path(), &["1/0", "1.5^^2 + i", "3", "2"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("sample 1 at x=1.8371173070873836+1i"));
    assert_eq!(
        std::fs::read_to_string(directory.path().join("tet.args")).unwrap(),
        "13 1.5 0 2 0\n"
    );

    // A pentation among the coordinates runs the mode of tet; the zerations need no tet.
    let (code, stderr) = run(directory.path(), &["1/0", "2^^^2", "0", "3", "0", "2"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("sample 1 at x=1.8371173070873836+0i"));
    assert_eq!(
        std::fs::read_to_string(directory.path().join("tet.args")).unwrap(),
        "-q --pen 13 2 0 2 0\n"
    );
    let no_tet = tempfile::tempdir().unwrap();
    let (code, stderr) = run(
        no_tet.path(),
        &["1/0", "7\u{2218}2 + zlog(9, 3)", "0", "9", "0", "2"],
    );
    assert_eq!(code, Some(1));
    assert!(stderr.contains("sample 1 at x=5+0i"));
    assert!(stderr.contains("no finite values"));

    // `--tet-prec` is for the samples: a constant keeps the 13 digits, wherever it stands.
    for args in [
        &["--tet-prec", "7", "1/0", "1.5^^2", "0", "3", "0", "2"][..],
        &["1/0", "1.5^^2 + i", "3", "2", "--tet-prec=15"][..],
    ] {
        std::fs::remove_file(directory.path().join("tet.args")).unwrap();
        let (code, stderr) = run(directory.path(), args);
        assert_eq!(code, Some(1));
        assert!(stderr.contains("sample 1 at x=1.8371173070873836+"));
        assert_eq!(
            std::fs::read_to_string(directory.path().join("tet.args")).unwrap(),
            "13 1.5 0 2 0\n"
        );
    }

    let (code, stderr) = run(directory.path(), &["x", "0", "0", "1.5^^3", "0"]);
    assert_eq!(code, Some(2));
    assert!(stderr.starts_with("error: plot_to_re must be"));
    assert!(stderr.contains("got '1.5^^3': tet exited with"));
    assert!(stderr.contains("unsupported height"));

    let empty = tempfile::tempdir().unwrap();
    let (code, stderr) = run(empty.path(), &["x", "1.5^^2", "0", "3", "0"]);
    assert_eq!(code, Some(2));
    assert!(stderr.starts_with("error: plot_from_re must be"));
    assert!(stderr.contains("ensure the tet executable is on PATH"));
    assert!(!stderr.contains("Calculating"));
}

#[test]
fn all_nonfinite_expression_results_fail_without_needing_tet_or_a_display() {
    let directory = tempfile::tempdir().unwrap();
    let output = command()
        .env("PATH", directory.path())
        .args(["1/0", "0", "0", "1", "0", "2"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("expression returned a nonfinite value"));
    assert!(stderr.contains("no finite values"));
    assert!(!stderr.contains("could not run tet"));
}

#[test]
fn zerations_are_local_math_that_needs_no_tet() {
    let directory = tempfile::tempdir().unwrap();
    // b^x = b^x: the logarithm of zero at every sample, and nothing asked tet for it.
    let output = command()
        .env("PATH", directory.path())
        .args(["lzinv(x, zer(i, x) - 1, 2)", "0", "0", "1", "0", "2"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("expression returned a nonfinite value"));
    assert!(stderr.contains("no finite values"));
    assert!(!stderr.contains("tet executable"));
}

#[test]
fn an_animation_calculates_every_frame_before_a_window_and_a_screenshot_only_the_first() {
    let directory = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let output = command()
            .env("PATH", directory.path())
            .args(args)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    // No finite value in any frame: the error comes after all of them, without a window.
    let (code, stderr) = run(&["1/0", "0", "1", "2", "--anim", "2;3;3;1"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("Calculating 3 frames of 2 points (6 values) for f(x) = 1/0"));
    assert!(stderr.contains("6/6 calculated, 6 skipped"));
    assert!(stderr.contains("Skipped frame 1, sample 1 at x=0+0i"));
    assert!(stderr.contains("no finite values"));

    let (code, stderr) = run(&[
        "--screenshot=never-written.png",
        "1/0",
        "0",
        "1",
        "2",
        "--anim=2;3;3;1",
    ]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("--screenshot saves the first line of the animation"));
    assert!(stderr.contains("Calculating 2 points for f(x) = 1/0"));
    assert!(stderr.contains("2/2 calculated, 2 skipped"));
    assert!(stderr.contains("Skipped sample 1 at x=0+0i"));
}

#[cfg(unix)]
#[test]
fn a_video_is_tried_before_anything_is_calculated() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let video = format!("--mp4={}", directory.path().join("line.mp4").display());
    let run = |args: &[&str]| {
        let output = command()
            .env("PATH", directory.path())
            .args(args)
            .arg(&video)
            .output()
            .unwrap();
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    let (code, stderr) = run(&["x", "0", "1", "2", "--anim", "2;3;3;1"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("a video needs the ffmpeg executable on PATH"));
    assert!(!stderr.contains("Calculating"));

    let program = directory.path().join("ffmpeg");
    let write = |body: &str| {
        std::fs::write(&program, format!("#!/bin/sh\nPATH=/bin:/usr/bin\n{body}\n")).unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    };
    write("cat > /dev/null\necho 'Unknown encoder' >&2\nexit 1");
    let (code, stderr) = run(&["x", "0", "1", "2", "--lossy", "--anim", "2;3;3;1"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("Unknown encoder"));
    assert!(stderr.contains("error: ffmpeg failed (exit status: 1)"));
    assert!(!stderr.contains("Calculating"));

    // One that works lets the calculation start; the trial leaves no file.
    write("for out; do :; done\ncat > \"${out#file:}\"");
    let (code, stderr) = run(&["1/0", "0", "1", "2", "--anim", "2;3;3;1"]);
    assert_eq!(code, Some(1));
    assert!(stderr.contains("Calculating 3 frames of 2 points (6 values) for f(x) = 1/0"));
    assert!(stderr.contains("no finite values"));
    assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn every_sample_asks_tet_for_the_digits_of_tet_prec() {
    use std::os::unix::fs::PermissionsExt;

    let directory = tempfile::tempdir().unwrap();
    let program = directory.path().join("tet");
    std::fs::write(
        &program,
        "#!/bin/sh\necho \"$@\" >> \"$0.calls\"\necho 'unsupported height' >&2\nexit 1\n",
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
    let calls = directory.path().join("tet.calls");
    for (option, digits, words) in [
        (&[][..], 13, "13 digits"),
        (&["--tet-prec", "3"][..], 3, "3 digits"),
        (&["--tet-prec=1"][..], 1, "1 digit"),
    ] {
        let _ = std::fs::remove_file(&calls);
        let output = command()
            .env("PATH", directory.path())
            .args(["2^^x", "0", "1", "2"])
            .args(option)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(&format!("  tet: {words}, at most ")));
        assert!(stderr.contains("no finite values"));
        let recorded = std::fs::read_to_string(&calls).unwrap();
        let mut recorded: Vec<_> = recorded.lines().collect();
        recorded.sort_unstable();
        assert_eq!(
            recorded,
            [format!("{digits} 2 0 0 0"), format!("{digits} 2 0 1 0")]
        );
    }
}
