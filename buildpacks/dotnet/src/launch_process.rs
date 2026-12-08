use crate::dotnet::project::ProjectType;
use crate::dotnet::solution::Solution;
use crate::{Project, utils};
use libcnb::data::launch::{Process, ProcessBuilder, ProcessType};
use libcnb::data::process_type;
use std::io;
use std::path::{Path, PathBuf};
use tracing::instrument;

/// Detects processes in a solution's projects
pub(crate) fn detect_solution_processes(app_dir: &Path, solution: &Solution) -> Vec<Process> {
    // Check if the solution contains exactly one web application.
    let has_single_web_app = solution
        .projects
        .iter()
        .filter(|p| p.project_type == ProjectType::WebApplication)
        .count()
        == 1;

    solution
        .projects
        .iter()
        .filter(|project| {
            matches!(
                project.project_type,
                ProjectType::ConsoleApplication
                    | ProjectType::WebApplication
                    | ProjectType::WorkerService
            )
        })
        .filter_map(|project| {
            let mut process = project_launch_process(app_dir, project).ok()?;

            // If it's a web app and the only one, override its type and make it default.
            if has_single_web_app && project.project_type == ProjectType::WebApplication {
                process.r#type = process_type!("web");
                process.default = true;
            }

            Some(process)
        })
        .collect()
}

#[instrument(skip(app_dir), err)]
fn project_launch_process(app_dir: &Path, project: &Project) -> io::Result<Process> {
    let executable_path = project_executable_path(project);

    if !executable_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Executable not found: {}", executable_path.display()),
        ));
    }

    let relative_executable_path = executable_path
        .strip_prefix(app_dir)
        .expect("Executable path should be inside the app directory")
        .to_path_buf();

    let command = build_command(&relative_executable_path, project.project_type);

    let process_type = project_process_type(project);

    Ok(ProcessBuilder::new(process_type, ["bash", "-c", &command]).build())
}

/// Constructs the shell command for launching the process
fn build_command(relative_executable_path: &Path, project_type: ProjectType) -> String {
    let parent_dir = relative_executable_path
        .parent()
        .expect("Executable path should always have a parent directory")
        .to_str()
        .expect("Path should be valid UTF-8");

    let file_name = relative_executable_path
        .file_name()
        .expect("Executable path should always have a file name")
        .to_str()
        .expect("Path should be valid UTF-8");

    let mut command = format!(
        "cd {}; ./{}",
        shell_words::quote(parent_dir),
        shell_words::quote(file_name)
    );

    if project_type == ProjectType::WebApplication {
        command.push_str(" --urls http://*:$PORT");
    }

    command
}

/// Returns a sanitized process type name, ensuring it is always valid
fn project_process_type(project: &Project) -> ProcessType {
    utils::to_rfc1123_label(&project.assembly_name)
        .expect("Assembly name to include at least one character compatible with the RFC 1123 DNS label spec")
        .parse::<ProcessType>()
        .expect("Sanitized process type name should always be valid")
}

/// Returns the (expected) absolute path to the project's compiled executable
fn project_executable_path(project: &Project) -> PathBuf {
    project
        .path
        .parent()
        .expect("Project file should always have a parent directory")
        .join("bin")
        .join("publish")
        .join(&project.assembly_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use libcnb::data::launch::{Process, WorkingDirectory};
    use libcnb::data::process_type;
    use std::fs;
    use std::path::PathBuf;

    fn create_test_project(path: &str, assembly_name: &str, project_type: ProjectType) -> Project {
        Project {
            path: PathBuf::from(path),
            target_framework: "net9.0".to_string(),
            project_type,
            assembly_name: assembly_name.to_string(),
        }
    }

    fn create_executable_for_project(project: &Project) {
        let executable_path = project_executable_path(project);
        fs::create_dir_all(executable_path.parent().unwrap()).unwrap();
        fs::write(&executable_path, "").unwrap();
    }

    #[test]
    fn test_detect_solution_processes_missing_project_executable() {
        let temp_dir = tempfile::tempdir().unwrap();
        let app_dir = temp_dir.path();

        let solution = Solution {
            path: app_dir.join("foo.sln"),
            projects: vec![create_test_project(
                &format!("{}/bar/bar.csproj", app_dir.display()),
                "bar",
                ProjectType::WebApplication,
            )],
        };

        assert_eq!(detect_solution_processes(app_dir, &solution), vec![]);
    }

    #[test]
    fn test_detect_solution_processes_single_web_app() {
        let temp_dir = tempfile::tempdir().unwrap();
        let app_dir = temp_dir.path();
        let project = create_test_project(
            &format!("{}/bar/bar.csproj", app_dir.display()),
            "bar",
            ProjectType::WebApplication,
        );
        create_executable_for_project(&project);

        let solution = Solution {
            path: app_dir.join("foo.sln"),
            projects: vec![project],
        };

        let expected_processes = vec![Process {
            execution_environments: vec![],
            r#type: process_type!("web"),
            command: vec![
                "bash".to_string(),
                "-c".to_string(),
                "cd bar/bin/publish; ./bar --urls http://*:$PORT".to_string(),
            ],
            args: vec![],
            default: true,
            working_directory: WorkingDirectory::App,
        }];

        assert_eq!(
            detect_solution_processes(app_dir, &solution),
            expected_processes
        );
    }

    #[test]
    fn test_detect_solution_processes_multiple_web_apps() {
        let temp_dir = tempfile::tempdir().unwrap();
        let app_dir = temp_dir.path();
        let project1 = create_test_project(
            &format!("{}/bar/bar.csproj", app_dir.display()),
            "bar",
            ProjectType::WebApplication,
        );
        let project2 = create_test_project(
            &format!("{}/baz/baz.csproj", app_dir.display()),
            "baz",
            ProjectType::WebApplication,
        );
        create_executable_for_project(&project1);
        create_executable_for_project(&project2);

        let solution = Solution {
            path: app_dir.join("foo.sln"),
            projects: vec![project1, project2],
        };
        assert_eq!(
            detect_solution_processes(app_dir, &solution)
                .iter()
                .map(|process| process.r#type.clone())
                .collect::<Vec<ProcessType>>(),
            vec![process_type!("bar"), process_type!("baz")]
        );
    }

    #[test]
    fn test_detect_solution_processes_single_web_app_and_console_app() {
        let temp_dir = tempfile::tempdir().unwrap();
        let app_dir = temp_dir.path();
        let project1 = create_test_project(
            &format!("{}/qux/qux.csproj", app_dir.display()),
            "qux",
            ProjectType::Unknown,
        );
        let project2 = create_test_project(
            &format!("{}/bar/bar.csproj", app_dir.display()),
            "bar",
            ProjectType::WebApplication,
        );
        let project3 = create_test_project(
            &format!("{}/baz/baz.csproj", app_dir.display()),
            "baz",
            ProjectType::ConsoleApplication,
        );
        create_executable_for_project(&project2);
        create_executable_for_project(&project3);

        let solution = Solution {
            path: app_dir.join("foo.sln"),
            projects: vec![project1, project2, project3],
        };
        assert_eq!(
            detect_solution_processes(app_dir, &solution)
                .iter()
                .map(|process| process.r#type.clone())
                .collect::<Vec<ProcessType>>(),
            vec![process_type!("web"), process_type!("baz")]
        );
    }

    #[test]
    fn test_detect_solution_processes_with_spaces() {
        let temp_dir = tempfile::tempdir().unwrap();
        let app_dir = temp_dir.path();
        let project = create_test_project(
            &format!(
                "{}/My Project With Spaces/project.csproj",
                app_dir.display()
            ),
            "My App",
            ProjectType::ConsoleApplication,
        );
        create_executable_for_project(&project);

        let solution = Solution {
            path: app_dir.join("My Solution With Spaces.sln"),
            projects: vec![project],
        };

        let expected_processes = vec![Process {
            execution_environments: vec![],
            r#type: process_type!("my-app"),
            command: vec![
                "bash".to_string(),
                "-c".to_string(),
                "cd 'My Project With Spaces/bin/publish'; ./'My App'".to_string(),
            ],
            args: vec![],
            default: false,
            working_directory: WorkingDirectory::App,
        }];

        assert_eq!(
            detect_solution_processes(app_dir, &solution),
            expected_processes
        );
    }

    #[test]
    fn test_project_executable_path() {
        let project = create_test_project(
            "/tmp/project/project.csproj",
            "TestApp",
            ProjectType::ConsoleApplication,
        );

        assert_eq!(
            project_executable_path(&project),
            PathBuf::from("/tmp/project/bin/publish/TestApp")
        );
    }

    #[test]
    fn test_build_command_with_spaces() {
        let executable_path = PathBuf::from("some/project with spaces/bin/publish/My App");

        assert_eq!(
            build_command(&executable_path, ProjectType::ConsoleApplication),
            "cd 'some/project with spaces/bin/publish'; ./'My App'"
        );

        assert_eq!(
            build_command(&executable_path, ProjectType::WebApplication),
            "cd 'some/project with spaces/bin/publish'; ./'My App' --urls http://*:$PORT"
        );
    }

    #[test]
    fn test_build_command_with_special_chars() {
        let executable_path =
            PathBuf::from("some/project with #special$chars/bin/publish/My-App+v1.2_Release!");

        assert_eq!(
            build_command(&executable_path, ProjectType::ConsoleApplication),
            "cd 'some/project with #special$chars/bin/publish'; ./My-App+v1.2_Release!"
        );
    }

    #[test]
    fn test_detect_solution_processes_nested_solution() {
        let temp_dir = tempfile::tempdir().unwrap();
        let app_dir = temp_dir.path();
        let project = create_test_project(
            &format!("{}/src/MyApp/MyApp.csproj", app_dir.display()), // Project is also in src/ subdirectory
            "MyApp",
            ProjectType::WebApplication,
        );
        create_executable_for_project(&project);

        let solution = Solution {
            path: app_dir.join("src/MyApp.sln"), // Solution is in src/ subdirectory
            projects: vec![project],
        };

        let expected_processes = vec![Process {
            execution_environments: vec![],
            r#type: process_type!("web"),
            command: vec![
                "bash".to_string(),
                "-c".to_string(),
                "cd src/MyApp/bin/publish; ./MyApp --urls http://*:$PORT".to_string(),
            ],
            args: vec![],
            default: true,
            working_directory: WorkingDirectory::App,
        }];

        assert_eq!(
            detect_solution_processes(app_dir, &solution),
            expected_processes
        );
    }
}
