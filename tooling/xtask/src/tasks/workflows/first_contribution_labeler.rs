use gh_workflow::*;

use crate::tasks::workflows::{
    runners,
    steps::{CommonJobConditions, NamedJob, named},
    vars::{self, StepOutput},
};

pub fn first_contribution_labeler() -> Workflow {
    let label_first_contribution = label_first_contribution();

    named::workflow()
        .on(Event::default()
            .pull_request_target(PullRequestTarget::default().types([PullRequestType::Opened])))
        .permissions(Permissions::default().contents(Level::Read))
        .add_job(label_first_contribution.name, label_first_contribution.job)
}

fn label_first_contribution() -> NamedJob {
    fn get_app_token() -> Step<Use> {
        named::uses(
            "actions",
            "create-github-app-token",
            "bef1eaf1c0ac2b148ee2a0a74c65fbe6db0631f1", // v2.1.4
        )
        .id("get-app-token")
        .add_with(("app-id", vars::ZED_COMMUNITY_BOT_APP_ID))
        .add_with(("private-key", vars::ZED_COMMUNITY_BOT_PRIVATE_KEY))
        .add_with(("owner", "zed-industries"))
    }

    fn check_and_label(token: &StepOutput) -> Step<Use> {
        named::uses(
            "actions",
            "github-script",
            "60a0d83039c74a4aee543508d2ffcb1c3799cdea", // v7.0.1
        )
        .add_with(("github-token", token.to_string()))
        .add_with((
            "script",
            indoc::indoc! {r#"
                const LABEL_NAME = 'first contribution';

                const pr = context.payload.pull_request;
                const author = pr.user.login;

                // Skip bots (they shouldn't have FIRST_TIME* association anyway, but just in case)
                if (author.endsWith('[bot]')) {
                  console.log(`Skipping bot: ${author}`);
                  return;
                }

                // Check if this is a first-time contributor.
                // We use inverted logic here due to a suspected GitHub bug where first-time contributors
                // get 'NONE' instead of 'FIRST_TIME_CONTRIBUTOR' or 'FIRST_TIMER'.
                // https://github.com/orgs/community/discussions/78038
                // This will break if GitHub ever adds new associations.
                const association = pr.author_association;
                const knownAssociations = ['CONTRIBUTOR', 'COLLABORATOR', 'MEMBER', 'OWNER', 'MANNEQUIN'];

                if (knownAssociations.includes(association)) {
                  console.log(`Author ${author} has association '${association}', not a first-time contributor`);
                  return;
                }

                // Skip staff members
                try {
                  const response = await github.rest.teams.getMembershipForUserInOrg({
                    org: 'zed-industries',
                    team_slug: 'staff',
                    username: author
                  });
                  if (response.data.state === 'active') {
                    console.log(`Skipping staff member: ${author}`);
                    return;
                  }
                } catch (error) {
                  if (error.status !== 404) {
                    throw error;
                  }
                  // 404 means user is not a staff member, continue
                }

                await github.rest.issues.addLabels({
                  owner: context.repo.owner,
                  repo: context.repo.repo,
                  issue_number: pr.number,
                  labels: [LABEL_NAME]
                });

                console.log(`Applied '${LABEL_NAME}' label to PR #${pr.number} by ${author}`);
            "#},
        ))
    }

    let get_app_token_step = get_app_token();
    let token = StepOutput::new(&get_app_token_step, "token");

    named::job(
        Job::default()
            .with_repository_owner_guard()
            .runs_on(runners::LINUX_SMALL)
            .timeout_minutes(1u32)
            .add_step(get_app_token_step)
            .add_step(check_and_label(&token)),
    )
}
