use gh_workflow::*;
use indexmap::IndexMap;

use crate::tasks::workflows::{
    runners,
    steps::{CommonJobConditions, NamedJob, named},
    vars::{self, DISCORD_WEBHOOK_CONGRATS, JobOutput, StepOutput},
};

pub fn congrats() -> Workflow {
    let (check_author, check_author_output) = check_author_job();
    let congrats = congrats_job(&check_author, check_author_output);
    named::workflow()
        .on(Event::default().push(Push::default().add_branch("main")))
        .add_job(check_author.name.clone(), check_author.job)
        .add_job(congrats.name, congrats.job)
}

fn check_author_job() -> (NamedJob, JobOutput) {
    fn get_pr_info_and_check_if_author_is_external() -> Step<Use> {
        named::uses(
            "actions",
            "github-script",
            "60a0d83039c74a4aee543508d2ffcb1c3799cdea", // v7.0.1
        )
        .id("check")
        .add_with(("github-token", vars::CONGRATSBOT_GITHUB_TOKEN))
        .add_with((
            "script",
            indoc::indoc! {r#"
                const { data: prs } = await github.rest.repos.listPullRequestsAssociatedWithCommit({
                  owner: context.repo.owner,
                  repo: context.repo.repo,
                  commit_sha: context.sha
                });

                if (prs.length === 0) {
                  core.setOutput('should_congratulate', 'false');
                  return;
                }

                const mergedPR = prs.find(pr => pr.merged_at !== null) || prs[0];
                const prAuthor = mergedPR.user.login;

                try {
                  await github.rest.teams.getMembershipForUserInOrg({
                    org: 'zed-industries',
                    team_slug: 'staff',
                    username: prAuthor
                  });
                  core.setOutput('should_congratulate', 'false');
                } catch (error) {
                  if (error.status === 404) {
                    core.setOutput('should_congratulate', 'true');
                  } else {
                    console.error(`Error checking team membership: ${error.message}`);
                    core.setOutput('should_congratulate', 'false');
                  }
                }
            "#},
        ))
    }

    let check_step = get_pr_info_and_check_if_author_is_external();
    let should_congratulate_output = StepOutput::new(&check_step, "should_congratulate");

    let job = named::job(
        Job::default()
            .with_repository_owner_guard()
            .timeout_minutes(1u32)
            .runs_on(runners::LINUX_SMALL)
            .outputs([(
                "should_congratulate".to_owned(),
                should_congratulate_output.to_string(),
            )])
            .add_step(check_step),
    );

    let should_congratulate_output = should_congratulate_output.as_job_output(&job);

    (job, should_congratulate_output)
}

fn congrats_job(check_author: &NamedJob, check_author_output: JobOutput) -> NamedJob<UsesJob> {
    named::job(
        Job::default()
            .needs(vec![check_author.name.clone()])
            .cond(Expression::new(format!(
                "{} == 'true'",
                check_author_output.expr()
            )))
            .uses(
                "withastro",
                "automation",
                ".github/workflows/congratsbot.yml",
                "main",
            )
            .with(Input::default().add("EMOJIS", "🎉,🎊,🧑‍🚀,🥳,🙌,🚀,🦀,🔥,🚢"))
            .secrets(IndexMap::from([(
                "DISCORD_WEBHOOK".to_owned(),
                DISCORD_WEBHOOK_CONGRATS.to_owned(),
            )])),
    )
}
