use super::*;

#[test]
fn confirm_recipe_arg() {
  Test::new()
    .arg("--yes")
    .justfile(
      "
        [confirm]
        @foo:
          echo FOO
      ",
    )
    .stdout("FOO\n")
    .success();
}

#[test]
fn recipe_with_confirm_recipe_dependency_arg() {
  Test::new()
    .arg("--yes")
    .justfile(
      "
        @bar: foo
          echo BAR

        [confirm]
        @foo:
          echo FOO
      ",
    )
    .stdout("FOO\nBAR\n")
    .success();
}

#[test]
fn confirm_recipe() {
  Test::new()
    .justfile(
      "
        [confirm]
        @foo:
          echo FOO
      ",
    )
    .stderr("Run recipe `foo`? ")
    .stdout("FOO\n")
    .stdin("y")
    .success();
}

#[test]
fn recipe_with_confirm_recipe_dependency() {
  Test::new()
    .justfile(
      "
        @bar: foo
          echo BAR

        [confirm]
        @foo:
          echo FOO
      ",
    )
    .stderr("Run recipe `foo`? ")
    .stdout("FOO\nBAR\n")
    .stdin("y")
    .success();
}

#[test]
fn do_not_confirm_recipe() {
  Test::new()
    .justfile(
      "
        [confirm]
        @foo:
          echo FOO
      ",
    )
    .stderr("Run recipe `foo`? error: Recipe `foo` was not confirmed\n")
    .failure();
}

#[test]
fn do_not_confirm_recipe_with_confirm_recipe_dependency() {
  Test::new()
    .justfile(
      "
        bar: foo
          echo BAR

        [confirm]
        @foo:
          echo FOO
      ",
    )
    .stderr("Run recipe `foo`? error: Recipe `foo` was not confirmed\n")
    .failure();
}

#[test]
fn confirm_recipe_with_prompt() {
  Test::new()
    .justfile(
      "
        [confirm('Sure?')]
        @foo:
            echo FOO
      ",
    )
    .stderr("Sure? ")
    .stdout("FOO\n")
    .stdin("y")
    .success();
}

#[test]
fn confirm_recipe_with_prompt_too_many_args() {
  Test::new()
    .justfile(
      "
        [confirm('A', 'B')]
        foo:
      ",
    )
    .stderr(
      "
        error: Attribute `confirm` got 2 arguments but takes at most 1 argument
         ——▶ justfile:1:2
          │
        1 │ [confirm('A', 'B')]
          │  ^^^^^^^
      ",
    )
    .failure();
}

#[test]
fn confirm_attribute_is_formatted_correctly() {
  Test::new()
    .justfile(
      "
        [confirm('prompt')]
        foo:
      ",
    )
    .arg("--dump")
    .stdout(
      "
        [confirm('prompt')]
        foo:
      ",
    )
    .success();
}

#[test]
fn confirm_with_expression() {
  Test::new()
    .justfile(
      "
        target := 'production'

        [confirm('Deploy to ' + target + '?')]
        deploy:
            echo deployed
      ",
    )
    .stdin("y")
    .stderr("Deploy to production? echo deployed\n")
    .stdout("deployed\n")
    .success();
}

#[test]
fn confirm_with_recipe_parameter() {
  Test::new()
    .justfile(
      "
        [confirm('Deploy to ' + target + '?')]
        deploy target:
            echo 'deployed to {{target}}'
      ",
    )
    .args(["deploy", "staging"])
    .stdin("y")
    .stderr("Deploy to staging? echo 'deployed to staging'\n")
    .stdout("deployed to staging\n")
    .success();
}

#[test]
fn confirm_expression_dump() {
  Test::new()
    .justfile(
      "
        target := 'production'

        [confirm('Deploy to ' + target + '?')]
        deploy:
            echo deployed
      ",
    )
    .arg("--dump")
    .stdout(
      "
        target := 'production'

        [confirm('Deploy to ' + target + '?')]
        deploy:
            echo deployed
      ",
    )
    .success();
}

#[test]
fn confirm_default_yes_empty_input() {
  Test::new()
    .justfile(
      r#"
        [confirm(default="yes")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("Run recipe `requires_confirmation`? [Y/n] echo confirmed\n")
    .stdout("confirmed\n")
    .stdin("")
    .success();
}

#[test]
fn confirm_default_no_empty_input() {
  Test::new()
    .justfile(
      r#"
        [confirm(default="no")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("Run recipe `requires_confirmation`? [y/N] error: Recipe `requires_confirmation` was not confirmed\n")
    .stdin("")
    .failure();
}

#[test]
fn confirm_default_yes_explicit_no() {
  Test::new()
    .justfile(
      r#"
        [confirm(default="yes")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("Run recipe `requires_confirmation`? [Y/n] error: Recipe `requires_confirmation` was not confirmed\n")
    .stdin("n")
    .failure();
}

#[test]
fn confirm_default_no_explicit_yes() {
  Test::new()
    .justfile(
      r#"
        [confirm(default="no")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("Run recipe `requires_confirmation`? [y/N] echo confirmed\n")
    .stdout("confirmed\n")
    .stdin("yes")
    .success();
}

#[test]
fn confirm_with_prompt_and_default_yes() {
  Test::new()
    .justfile(
      r#"
        [confirm("Are you sure?", default="yes")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("Are you sure? [Y/n] echo confirmed\n")
    .stdout("confirmed\n")
    .stdin("")
    .success();
}

#[test]
fn confirm_invalid_default_value() {
  Test::new()
    .justfile(
      r#"
        [confirm(default="maybe")]
        requires_confirmation:
            echo confirmed
      "#,
    )
    .stderr(
      r#"
        error: `default` value for `confirm` attribute must be "yes" or "no", but got "maybe"
         ——▶ justfile:1:18
          │
        1 │ [confirm(default="maybe")]
          │                  ^^^^^^^
      "#,
    )
    .failure();
}

#[test]
fn confirm_default_yes_dump_format() {
  Test::new()
    .justfile(
      r#"
        [confirm(default="yes")]
        foo:
      "#,
    )
    .arg("--dump")
    .stdout("[confirm(default=\"yes\")]\nfoo:\n")
    .success();
}

#[test]
fn confirm_prompt_and_default_dump_format() {
  Test::new()
    .justfile(
      r#"
        [confirm("Are you sure?", default="no")]
        foo:
      "#,
    )
    .arg("--dump")
    .stdout("[confirm(\"Are you sure?\", default=\"no\")]\nfoo:\n")
    .success();
}

#[test]
fn confirm_default_yes_with_yes_flag() {
  Test::new()
    .arg("--yes")
    .justfile(
      r#"
        [confirm(default="yes")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("echo confirmed\n")
    .stdout("confirmed\n")
    .success();
}

#[test]
fn confirm_default_no_with_yes_flag() {
  Test::new()
    .arg("--yes")
    .justfile(
      r#"
        [confirm(default="no")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("echo confirmed\n")
    .stdout("confirmed\n")
    .success();
}

#[test]
fn confirm_with_prompt_and_default_with_yes_flag() {
  Test::new()
    .arg("--yes")
    .justfile(
      r#"
        [confirm("Are you sure?", default="yes")]
        requires_confirmation:
            echo confirmed
        "#,
    )
    .stderr("echo confirmed\n")
    .stdout("confirmed\n")
    .success();
}
