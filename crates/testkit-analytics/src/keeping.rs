use contract::{Scope, Timestamp};
use gateway_analytics::Fact;

use testkit_shared::{cases, equal};

use crate::asking::{
    DAY, NOON, days, forget, label, made, mine, no_rows, sample, scope, some_rows, tables, take,
    topic, whole,
};
use crate::run::{Case, Engine, Outcome};

pub(crate) fn cases() -> Vec<Case> {
    cases![
        the_same_id_twice_counts_once,
        the_newer_fact_of_an_id_counts,
        the_order_of_facts_does_not_matter,
        two_learners_never_mix,
        two_tenants_never_mix,
        forgetting_a_learner_leaves_the_others,
        forgetting_and_taking_again_gives_the_same_tables,
    ]
}

async fn the_same_id_twice_counts_once([twice, once]: [Engine; 2]) -> Outcome {
    let facts = sample();
    take(&twice, &facts).await?;
    take(&twice, &facts).await?;
    take(&twice, &[facts.clone(), facts.clone()].concat()).await?;
    take(&once, &facts).await?;
    let want = tables(&once, mine(), whole(), &[]).await?;
    some_rows(&want, "for three facts")?;
    let got = tables(&twice, mine(), whole(), &[]).await?;
    Ok(equal(&got, &want, "facts taken again")?)
}

async fn the_newer_fact_of_an_id_counts([replaced, fresh]: [Engine; 2]) -> Outcome {
    let older = made(1, |parts| {
        parts.at = Timestamp::from_millis(NOON - 3 * DAY);
        parts.practice = label("picked");
        parts.about = vec![topic("book", 2)];
        parts.labels.insert(label("type"), label("cloze"));
        parts.numbers.insert(label("active-ms"), 9);
    });
    let newer = made(1, |_| {});
    take(&fresh, std::slice::from_ref(&newer)).await?;
    let want = tables(&fresh, mine(), whole(), &[]).await?;
    some_rows(&want, "for one fact")?;

    take(&replaced, std::slice::from_ref(&older)).await?;
    take(&replaced, std::slice::from_ref(&newer)).await?;
    let got = tables(&replaced, mine(), whole(), &[]).await?;
    equal(&got, &want, "a newer fact after an older one")?;
    let old_day = days((2, 26), (2, 26));
    let left = tables(&replaced, mine(), old_day, &[]).await?;
    no_rows(&left, "on the day of a replaced fact")?;

    forget(&replaced, mine()).await?;
    take(&replaced, &[older.clone(), newer.clone()]).await?;
    let got = tables(&replaced, mine(), whole(), &[]).await?;
    equal(&got, &want, "both facts of an id in one call")?;

    take(&replaced, std::slice::from_ref(&older)).await?;
    forget(&fresh, mine()).await?;
    take(&fresh, std::slice::from_ref(&older)).await?;
    let want = tables(&fresh, mine(), whole(), &[]).await?;
    let got = tables(&replaced, mine(), whole(), &[]).await?;
    Ok(equal(
        &got,
        &want,
        "a fact of an earlier moment taken after a later one",
    )?)
}

async fn the_order_of_facts_does_not_matter([forward, backward]: [Engine; 2]) -> Outcome {
    let facts = sample();
    take(&forward, &facts).await?;
    for fact in facts.iter().rev() {
        take(&backward, std::slice::from_ref(fact)).await?;
    }
    let want = tables(&forward, mine(), whole(), &[]).await?;
    some_rows(&want, "for three facts")?;
    let got = tables(&backward, mine(), whole(), &[]).await?;
    Ok(equal(&got, &want, "the same facts in the other order")?)
}

/// Facts of `scope` under the ids of the sample, but of other books and times.
fn of_another(scope: Scope) -> Vec<Fact> {
    let fact = |number| {
        made(number, |parts| {
            parts.scope = scope;
            parts.about = vec![topic("book", 7)];
            parts.numbers.insert(label("active-ms"), 77);
        })
    };
    [1, 2, 3, 4].map(fact).to_vec()
}

async fn never_mix([shared, alone]: [Engine; 2], other: Scope) -> Outcome {
    take(&shared, &sample()).await?;
    take(&shared, &of_another(other)).await?;
    take(&alone, &sample()).await?;
    let want = tables(&alone, mine(), whole(), &[]).await?;
    some_rows(&want, "for three facts")?;
    let got = tables(&shared, mine(), whole(), &[]).await?;
    equal(&got, &want, "mine beside the facts of another")?;
    let nobody = tables(&shared, scope(9, 9), whole(), &[]).await?;
    no_rows(&nobody, "for a learner with no facts")
}

async fn two_learners_never_mix(engines: [Engine; 2]) -> Outcome {
    never_mix(engines, scope(1, 2)).await
}

async fn two_tenants_never_mix(engines: [Engine; 2]) -> Outcome {
    never_mix(engines, scope(2, 1)).await
}

async fn forgetting_a_learner_leaves_the_others([engine, _]: [Engine; 2]) -> Outcome {
    let other = scope(1, 2);
    take(&engine, &sample()).await?;
    take(&engine, &of_another(other)).await?;
    let kept = tables(&engine, mine(), whole(), &[]).await?;
    some_rows(&kept, "for three facts")?;
    forget(&engine, other).await?;
    let gone = tables(&engine, other, whole(), &[]).await?;
    no_rows(&gone, "for a forgotten learner")?;
    let got = tables(&engine, mine(), whole(), &[]).await?;
    Ok(equal(&got, &kept, "mine after another was forgotten")?)
}

async fn forgetting_and_taking_again_gives_the_same_tables([engine, _]: [Engine; 2]) -> Outcome {
    take(&engine, &sample()).await?;
    let before = tables(&engine, mine(), whole(), &[]).await?;
    some_rows(&before, "for three facts")?;
    forget(&engine, mine()).await?;
    let between = tables(&engine, mine(), whole(), &[]).await?;
    no_rows(&between, "after forgetting")?;
    take(&engine, &sample()).await?;
    let again = tables(&engine, mine(), whole(), &[]).await?;
    Ok(equal(&again, &before, "built again")?)
}
