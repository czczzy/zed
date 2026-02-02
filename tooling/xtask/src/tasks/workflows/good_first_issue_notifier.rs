use gh_workflow::*;

use crate::tasks::workflows::{
    runners,
    steps::{self, NamedJob, named},
    vars::{self, StepOutput},
};

pub fn good_first_issue_notifier() -> Workflow {
    let handle_good_first_issue = handle_good_first_issue_job();

    named::workflow()
        .on(Event::default().issues(Issues::default().types([IssuesType::Labeled])))
        .add_job(handle_good_first_issue.name, handle_good_first_issue.job)
}

fn handle_good_first_issue_job() -> NamedJob {
    fn prepare_message() -> (Step<Run>, StepOutput) {
        let message_job = named::bash(indoc::indoc! {r#"
            MESSAGE="[${ISSUE_TITLE} (#${ISSUE_NUMBER})](<${ISSUE_URL}>)"

            {
              echo "message<<EOF"
              echo "$MESSAGE"
              echo "EOF"
            } >> "$GITHUB_OUTPUT"
        "#})
        .id("prepare-message")
        .add_env(("ISSUE_TITLE", "${{ github.event.issue.title }}"))
        .add_env(("ISSUE_NUMBER", "${{ github.event.issue.number }}"))
        .add_env(("ISSUE_URL", "${{ github.event.issue.html_url }}"))
        .add_env(("ISSUE_AUTHOR", "${{ github.event.issue.user.login }}"));

        let message_output = StepOutput::new(&message_job, "message");
        (message_job, message_output)
    }

    fn discord_webhook_action(prepared_message: StepOutput) -> Step<Use> {
        named::uses(
            "tsickert",
            "discord-webhook",
            "c840d45a03a323fbc3f7507ac7769dbd91bfb164", // v5.3.0
        )
        .add_with(("webhook-url", vars::DISCORD_WEBHOOK_GOOD_FIRST_ISSUE))
        .add_with(("content", prepared_message.to_string()))
    }

    let (prepare_message, prepared_message) = prepare_message();

    named::job(
        Job::default()
            .cond(Expression::new(
                "github.event.label.name == '.contrib/good first issue' && github.repository_owner == 'zed-industries'",
            ))
            .runs_on(runners::LINUX_SMALL)
            .timeout_minutes(1u32)
            .add_step(steps::checkout_repo())
            .add_step(prepare_message)
            .add_step(discord_webhook_action(prepared_message)),
    )
}
