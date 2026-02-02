use gh_workflow::*;
use indoc::indoc;

use crate::tasks::workflows::{
    runners,
    steps::{NamedJob, named},
};

const COMMUNITY_CHAMPIONS: &[&str] = &[
    "0x2CA",
    "5brian",
    "5herlocked",
    "abdelq",
    "afgomez",
    "AidanV",
    "akbxr",
    "AlvaroParker",
    "amtoaer",
    "artemevsevev",
    "bajrangCoder",
    "bcomnes",
    "Be-ing",
    "blopker",
    "bnjjj",
    "bobbymannino",
    "CharlesChen0823",
    "chbk",
    "davewa",
    "davidbarsky",
    "ddoemonn",
    "djsauble",
    "errmayank",
    "fantacell",
    "fdncred",
    "findrakecil",
    "FloppyDisco",
    "gko",
    "huacnlee",
    "imumesh18",
    "injust",
    "jacobtread",
    "jansol",
    "jeffreyguenther",
    "jenslys",
    "jongretar",
    "lemorage",
    "lingyaochu",
    "lnay",
    "marcocondrache",
    "marius851000",
    "mikebronner",
    "ognevny",
    "PKief",
    "playdohface",
    "RemcoSmitsDev",
    "romaninsh",
    "rxptr",
    "Simek",
    "someone13574",
    "sourcefrog",
    "suxiaoshao",
    "Takk8IS",
    "tartarughina",
    "thedadams",
    "tidely",
    "timvermeulen",
    "valentinegb",
    "versecafe",
    "vitallium",
    "WhySoBad",
    "ya7010",
    "Zertsov",
];

pub fn community_champion_auto_labeler() -> Workflow {
    let label_community_champion = label_community_champion_job();

    named::workflow()
        .on(Event::default()
            .issues(Issues::default().types([IssuesType::Opened]))
            .pull_request_target(PullRequestTarget::default().types([PullRequestType::Opened])))
        .add_job(label_community_champion.name, label_community_champion.job)
}

fn label_community_champion_job() -> NamedJob {
    const COMMUNITY_CHAMPION_SCRIPT: &str = indoc! {
        r#"const communityChampions = process.env.COMMUNITY_CHAMPIONS
          .split('\n')
          .map(handle => handle.trim().toLowerCase())
          .filter(handle => handle.length > 0);

        let author;
        if (context.eventName === 'issues') {
          author = context.payload.issue.user.login;
        } else if (context.eventName === 'pull_request_target') {
          author = context.payload.pull_request.user.login;
        }

        if (!author || !communityChampions.includes(author.toLowerCase())) {
          return;
        }

        const issueNumber = context.payload.issue?.number || context.payload.pull_request?.number;

        try {
          await github.rest.issues.addLabels({
            owner: context.repo.owner,
            repo: context.repo.repo,
            issue_number: issueNumber,
            labels: ['community champion']
          });

          console.log(`Applied 'community champion' label to #${issueNumber} by ${author}`);
        } catch (error) {
          console.error(`Failed to apply label: ${error.message}`);
        }
        "#
    };

    fn check_and_label() -> Step<Use> {
        named::uses(
            "actions",
            "github-script",
            "60a0d83039c74a4aee543508d2ffcb1c3799cdea", // v7.0.1
        )
        .add_env(("COMMUNITY_CHAMPIONS", COMMUNITY_CHAMPIONS.join("\n")))
        .add_with(("script", COMMUNITY_CHAMPION_SCRIPT))
    }

    named::job(
        Job::default()
            .cond(Expression::new(
                "github.repository_owner == 'zed-industries'",
            ))
            .runs_on(runners::LINUX_SMALL)
            .timeout_minutes(1u32)
            .add_step(check_and_label()),
    )
}
