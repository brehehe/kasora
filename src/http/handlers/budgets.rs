use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::reports::build_budgets_summary;
use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Budget, BudgetItem, Category, User};

#[laravel::input]
pub struct BudgetAllocationInput {
    pub category_id: i64,
    #[validate(min_value(0))]
    pub planned_amount_minor: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateBudgetInput {
    #[validate(required, max_length(120))]
    name: String,
    #[validate(required)]
    period_type: String,
    #[validate(required)]
    start_date: String,
    #[validate(required)]
    end_date: String,
    allocations: Vec<BudgetAllocationInput>,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let budgets = build_budgets_summary(ctx.active_business.id).await?;
    let expense_categories = Category::query()
        .filter(Category::business_id.eq(ctx.active_business.id))
        .filter(Category::kind.eq("expense"))
        .filter(Category::archived_at.is_null())
        .order_by(Category::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "budgets/Index",
        props! {
            budgets => budgets,
            expense_categories => expense_categories,
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateBudgetInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "budgets.write").await?;

    let start_date: Date = form.start_date.parse().map_err(|_| laravel::abort(422))?;
    let end_date: Date = form.end_date.parse().map_err(|_| laravel::abort(422))?;
    if end_date < start_date || form.allocations.is_empty() {
        return Err(laravel::abort(422));
    }

    for alloc in &form.allocations {
        if alloc.planned_amount_minor < 0 {
            return Err(laravel::abort(422));
        }
        let cat_ok = Category::query()
            .filter(Category::id.eq(alloc.category_id))
            .filter(Category::business_id.eq(ctx.active_business.id))
            .filter(Category::kind.eq("expense"))
            .exists()
            .await?;
        if !cat_ok {
            return Err(laravel::abort(422));
        }
    }

    db::transaction(async |_| {
        let budget = create!(Budget {
            business_id: ctx.active_business.id,
            name: form.name,
            period_type: form.period_type,
            start_date,
            end_date,
            status: "active".to_string(),
            created_by: user.id,
        })
        .await?;

        for alloc in form.allocations {
            create!(BudgetItem {
                business_id: ctx.active_business.id,
                budget_id: budget.id,
                category_id: alloc.category_id,
                planned_amount_minor: alloc.planned_amount_minor,
            })
            .await?;
        }

        Ok(())
    })
    .await?;

    Ok(Redirect::back().with("status", "Anggaran berhasil dibuat."))
}

pub async fn destroy(
    user: Authenticated<User>,
    session: Session,
    Params(budget_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "budgets.write").await?;

    let mut budget = Budget::query()
        .filter(Budget::id.eq(budget_id))
        .filter(Budget::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    update!(budget { status: "archived".to_string() }).await?;

    Ok(Redirect::back().with("status", "Anggaran berhasil diarsipkan."))
}
